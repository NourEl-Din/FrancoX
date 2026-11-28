package io.github.noureldin.francox.keyboard

import android.content.ActivityNotFoundException
import android.content.Intent
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.text.InputType
import android.view.KeyEvent
import android.view.View
import android.view.WindowInsets
import android.view.inputmethod.EditorInfo
import android.widget.LinearLayout
import io.github.noureldin.francox.keyboard.engine.ConversionResult
import io.github.noureldin.francox.keyboard.engine.ConversionWorker

/**
 * The FrancoX IME.
 *
 * Safety model (specs.md §5.2, §9):
 * - Typed text lives in the editor's composing region, mirrored in
 *   [session]. Suggestions are computed off the main thread and never
 *   change text by themselves.
 * - Tapping a candidate replaces only the composing region (`commitText`),
 *   and only if the composing text still matches the request.
 * - Any sign the editor and the session disagree (cursor moved, composing
 *   lost) finishes the composition as typed, so text is never lost.
 * - In blocked fields, or when the engine is unavailable, keys commit text
 *   directly and nothing is processed.
 *
 * No typed text, candidate or context is ever logged.
 */
class FrancoXInputMethodService :
    InputMethodService(),
    KeyboardView.Listener,
    CandidateStripView.Listener {

    private val session = CompositionSession()
    private lateinit var worker: ConversionWorker
    private var keyboard: KeyboardView? = null
    private var strip: CandidateStripView? = null

    private var policy = SensitiveFieldPolicy.evaluate(null)
    private var suggestionsOn = true
    private var phrasesOn = true

    /** The editor refused composing text; type literally until the next field. */
    private var composingUnsupported = false

    private var shownRequest: SuggestionRequest? = null
    private var shownCandidates: List<String> = emptyList()

    override fun onCreate() {
        super.onCreate()
        worker = ConversionWorker(
            onReady = { refreshIndicator() },
            onResult = ::onConversionResult,
        )
        worker.start()
    }

    override fun onDestroy() {
        worker.shutdown()
        super.onDestroy()
    }

    override fun onCreateInputView(): View {
        val candidateStrip = CandidateStripView(this, this)
        val keys = KeyboardView(this, this)
        strip = candidateStrip
        keyboard = keys
        refreshIndicator()
        return LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(KeyboardPalette.of(context).background)
            addView(candidateStrip)
            addView(keys)
            // The IME window is drawn edge-to-edge: keep the bottom row clear
            // of the navigation bar (system back / keyboard-switch buttons).
            setOnApplyWindowInsetsListener { view, insets ->
                val bottom = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    insets.getInsets(WindowInsets.Type.navigationBars()).bottom
                } else {
                    @Suppress("DEPRECATION")
                    insets.systemWindowInsetBottom
                }
                view.setPadding(0, 0, 0, bottom)
                insets
            }
        }
    }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        finishComposition()
        // The editor may already hold a composing span we don't own (restored
        // text, a restart, another IME). Finish it so we never overwrite it.
        currentInputConnection?.finishComposingText()
        policy = SensitiveFieldPolicy.evaluate(info?.inputType, info?.imeOptions ?: 0)
        composingUnsupported = false
        suggestionsOn = FrancoXPrefs.suggestionsEnabled(this)
        phrasesOn = FrancoXPrefs.phrasesEnabled(this)
        keyboard?.apply {
            showSwitchKey = shouldOfferSwitchingToNextInputMethod()
            setSymbols(policy.numericLayout)
        }
        refreshIndicator()
    }

    override fun onFinishInputView(finishingInput: Boolean) {
        finishComposition()
        super.onFinishInputView(finishingInput)
    }

    override fun onFinishInput() {
        finishComposition()
        super.onFinishInput()
    }

    override fun onUpdateSelection(
        oldSelStart: Int,
        oldSelEnd: Int,
        newSelStart: Int,
        newSelEnd: Int,
        candidatesStart: Int,
        candidatesEnd: Int,
    ) {
        super.onUpdateSelection(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd)
        if (session.isEmpty) {
            // A composing span we don't own: finish it (keeps its text) so a
            // later setComposingText can never replace it.
            if (candidatesStart >= 0) currentInputConnection?.finishComposingText()
            return
        }
        val composingLost = candidatesStart < 0 || candidatesEnd < 0
        val cursorAway = newSelStart != newSelEnd || newSelEnd != candidatesEnd
        if (composingLost || cursorAway) finishComposition()
    }

    // ---- Keys -------------------------------------------------------------

    private fun composing(): Boolean =
        policy.conversionAllowed && suggestionsOn && worker.available && !composingUnsupported

    override fun onText(text: String) {
        val ic = currentInputConnection ?: return
        if (!composing()) {
            finishComposition()
            ic.commitText(text, 1)
            return
        }
        if (!session.canAppend(text)) finishComposition()
        session.append(text)
        if (!ic.setComposingText(session.text, 1)) {
            fallBackToLiteral()
            ic.commitText(text, 1)
            return
        }
        requestSuggestions()
    }

    /**
     * The editor refused composing text. Keep whatever it holds as typed and
     * type literally in this field from now on.
     */
    private fun fallBackToLiteral() {
        currentInputConnection?.finishComposingText()
        session.reset()
        composingUnsupported = true
        clearCandidates()
        worker.cancelPending()
        refreshIndicator()
    }

    override fun onDelete() {
        val ic = currentInputConnection ?: return
        if (session.isEmpty) {
            sendDownUpKeyEvents(KeyEvent.KEYCODE_DEL)
            return
        }
        session.deleteLast()
        if (session.isEmpty) {
            ic.setComposingText("", 1)
            ic.finishComposingText()
            clearCandidates()
            worker.cancelPending()
        } else if (ic.setComposingText(session.text, 1)) {
            requestSuggestions()
        } else {
            fallBackToLiteral()
        }
    }

    override fun onEnter() {
        finishComposition()
        val ic = currentInputConnection ?: return
        val info = currentInputEditorInfo
        val options = info?.imeOptions ?: 0
        val action = options and EditorInfo.IME_MASK_ACTION
        val multiLine = (info?.inputType ?: 0) and InputType.TYPE_TEXT_FLAG_MULTI_LINE != 0
        val noEnterAction = options and EditorInfo.IME_FLAG_NO_ENTER_ACTION != 0
        val hasAction = action != EditorInfo.IME_ACTION_NONE && action != EditorInfo.IME_ACTION_UNSPECIFIED
        if (hasAction && !multiLine && !noEnterAction) {
            ic.performEditorAction(action)
        } else {
            sendKeyChar('\n')
        }
    }

    override fun onSwitchIme() {
        finishComposition()
        switchToNextInputMethod(false)
    }

    // ---- Suggestions --------------------------------------------------------

    private fun requestSuggestions() {
        clearCandidates()
        val request = session.currentRequest(phrasesOn)
        if (request == null) {
            worker.cancelPending()
        } else {
            worker.submit(request)
        }
    }

    private fun onConversionResult(request: SuggestionRequest, result: ConversionResult) {
        // Ignore late responses from an earlier input state (FX-AC-007).
        if (request.revision != session.revision || !composing()) return
        if (result is ConversionResult.Candidates) {
            shownRequest = request
            shownCandidates = result.texts.take(MAX_SHOWN)
            strip?.setCandidates(shownCandidates)
        } else {
            clearCandidates()
        }
    }

    override fun onCandidate(index: Int) {
        val request = shownRequest ?: return
        val candidate = shownCandidates.getOrNull(index) ?: return
        val ic = currentInputConnection ?: return
        val replacement = session.replacementFor(request, candidate)
        if (replacement == null) {
            // Source text changed since this candidate was generated.
            clearCandidates()
            return
        }
        if (!editorMatchesSession(request)) {
            // The editor's text differs from ours (an input filter, the app
            // rewrote it, or a split composition): keep it as typed.
            finishComposition()
            return
        }
        ic.commitText(replacement, 1)
        session.reset()
        clearCandidates()
        worker.cancelPending()
    }

    override fun onToggleSuggestions() {
        if (!policy.conversionAllowed || !worker.available || composingUnsupported) return
        suggestionsOn = !suggestionsOn
        FrancoXPrefs.setSuggestionsEnabled(this, suggestionsOn)
        if (!suggestionsOn) finishComposition()
        refreshIndicator()
    }

    override fun onOpenSettings() {
        finishComposition()
        val intent = Intent()
            .setClassName(packageName, FrancoXPrefs.SETTINGS_ACTIVITY)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        try {
            startActivity(intent)
        } catch (e: ActivityNotFoundException) {
            // Settings screen not packaged; nothing to open.
        }
    }

    // ---- Helpers ----------------------------------------------------------

    /**
     * Confirms with the editor itself (specs.md §9.1) that the text before the
     * cursor is exactly our composing text. If the request starts at the
     * beginning of the composing text, the character before it must not be a
     * letter or digit, or we would replace only part of a word.
     */
    private fun editorMatchesSession(request: SuggestionRequest): Boolean {
        val ic = currentInputConnection ?: return false
        val composing = session.text
        val before = ic.getTextBeforeCursor(composing.length + 1, 0)?.toString() ?: return false
        if (!before.endsWith(composing)) return false
        if (request.prefix.isEmpty() && before.length > composing.length) {
            if (before[0].isLetterOrDigit()) return false
        }
        return true
    }

    /** Ends composition, keeping the typed text exactly as it is. */
    private fun finishComposition() {
        if (!session.isEmpty) {
            currentInputConnection?.finishComposingText()
            session.reset()
        }
        clearCandidates()
        worker.cancelPending()
    }

    private fun clearCandidates() {
        shownRequest = null
        shownCandidates = emptyList()
        strip?.setCandidates(emptyList())
    }

    private fun refreshIndicator() {
        val state = when {
            !policy.conversionAllowed || composingUnsupported -> CandidateStripView.State.BLOCKED
            !worker.available -> CandidateStripView.State.UNAVAILABLE
            !suggestionsOn -> CandidateStripView.State.OFF
            else -> CandidateStripView.State.ON
        }
        strip?.setState(state)
    }

    private companion object {
        const val MAX_SHOWN = 3
    }
}
