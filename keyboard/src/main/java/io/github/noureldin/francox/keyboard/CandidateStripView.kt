package io.github.noureldin.francox.keyboard

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Typeface
import android.text.TextUtils
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView

/**
 * Suggestion strip above the keys: a conversion-state indicator, up to
 * three Arabic candidates, and a settings button. Shows candidate text only,
 * never scores (specs.md §6.7, §8.2).
 */
@SuppressLint("ViewConstructor")
class CandidateStripView(context: Context, private val listener: Listener) : LinearLayout(context) {

    interface Listener {
        fun onCandidate(index: Int)
        fun onToggleSuggestions()
        fun onOpenSettings()
    }

    enum class State { ON, OFF, BLOCKED, UNAVAILABLE }

    private val palette = KeyboardPalette.of(context)
    private val indicator: TextView
    private val slots: List<TextView>

    init {
        orientation = HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        setBackgroundColor(palette.background)
        val height = context.dp(48)

        indicator = TextView(context).apply {
            gravity = Gravity.CENTER
            textSize = 20f
            setOnClickListener { listener.onToggleSuggestions() }
        }
        addView(indicator, LayoutParams(context.dp(52), height))

        slots = List(SLOTS) { index ->
            TextView(context).apply {
                gravity = Gravity.CENTER
                textSize = 18f
                maxLines = 1
                ellipsize = TextUtils.TruncateAt.END
                textDirection = View.TEXT_DIRECTION_FIRST_STRONG
                setTextColor(palette.text)
                if (index == 0) setTypeface(typeface, Typeface.BOLD)
                setPadding(context.dp(4), 0, context.dp(4), 0)
                setOnClickListener { listener.onCandidate(index) }
                visibility = INVISIBLE
            }.also { addView(it, LayoutParams(0, height, 1f)) }
        }

        TextView(context).apply {
            text = "⚙"
            gravity = Gravity.CENTER
            textSize = 20f
            setTextColor(palette.textMuted)
            contentDescription = context.getString(R.string.open_settings)
            setOnClickListener { listener.onOpenSettings() }
        }.also { addView(it, LayoutParams(context.dp(52), height)) }

        setState(State.UNAVAILABLE)
    }

    fun setState(state: State) {
        val (label, color, description) = when (state) {
            State.ON -> Triple("ع", palette.accent, R.string.suggestions_on)
            State.OFF -> Triple("ع", palette.textMuted, R.string.suggestions_off)
            State.BLOCKED -> Triple("🔒", palette.textMuted, R.string.suggestions_blocked)
            State.UNAVAILABLE -> Triple("—", palette.textMuted, R.string.suggestions_unavailable)
        }
        indicator.text = label
        indicator.setTextColor(color)
        indicator.alpha = if (state == State.OFF) 0.45f else 1f
        indicator.isEnabled = state == State.ON || state == State.OFF
        indicator.contentDescription = context.getString(description)
    }

    fun setCandidates(texts: List<String>) {
        slots.forEachIndexed { i, slot ->
            val text = texts.getOrNull(i)
            slot.text = text.orEmpty()
            slot.contentDescription = text?.let { context.getString(R.string.candidate_description, it) }
            slot.visibility = if (text == null) INVISIBLE else VISIBLE
        }
    }

    private companion object {
        const val SLOTS = 3
    }
}
