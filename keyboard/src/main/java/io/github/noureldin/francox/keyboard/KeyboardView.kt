package io.github.noureldin.francox.keyboard

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.Configuration
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.StateListDrawable
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.roundToInt

internal fun Context.dp(value: Int): Int = (value * resources.displayMetrics.density).roundToInt()

internal data class KeyboardPalette(
    val background: Int,
    val key: Int,
    val keyPressed: Int,
    val specialKey: Int,
    val text: Int,
    val textMuted: Int,
    val accent: Int,
) {
    companion object {
        fun of(context: Context): KeyboardPalette {
            val night = context.resources.configuration.uiMode and
                Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
            return if (night) {
                KeyboardPalette(0xFF1B1D21.toInt(), 0xFF3A3D44.toInt(), 0xFF575B65.toInt(),
                    0xFF2A2D33.toInt(), 0xFFF1F1F1.toInt(), 0xFF9AA0A6.toInt(), 0xFF4FC3A1.toInt())
            } else {
                KeyboardPalette(0xFFE4E6EA.toInt(), 0xFFFFFFFF.toInt(), 0xFFC9CCD2.toInt(),
                    0xFFC3C7CE.toInt(), 0xFF1B1D21.toInt(), 0xFF5F6368.toInt(), 0xFF00796B.toInt())
            }
        }
    }
}

/**
 * Latin/Franco QWERTY keyboard, built from plain Views. The top row is
 * digits, because Franco uses 2, 3, 5, 6, 7, 8 and 9 as letters.
 */
@SuppressLint("ViewConstructor")
class KeyboardView(context: Context, private val listener: Listener) : LinearLayout(context) {

    interface Listener {
        fun onText(text: String)
        fun onDelete()
        fun onEnter()
        fun onSwitchIme()
    }

    private sealed interface Action {
        data class Text(val value: String) : Action
        data object Shift : Action
        data object Delete : Action
        data object Enter : Action
        data object Space : Action
        data object Symbols : Action
        data object Letters : Action
        data object SwitchIme : Action
    }

    private data class Key(
        val label: String,
        val action: Action,
        val weight: Float = 1f,
        val description: String? = null,
        val special: Boolean = false,
    )

    private val palette = KeyboardPalette.of(context)
    private var symbols = false
    private var shifted = false

    var showSwitchKey: Boolean = false
        set(value) {
            if (field != value) {
                field = value
                rebuild()
            }
        }

    init {
        orientation = VERTICAL
        setBackgroundColor(palette.background)
        val pad = context.dp(4)
        setPadding(pad, pad, pad, pad + context.dp(4))
        rebuild()
    }

    fun setSymbols(enabled: Boolean) {
        symbols = enabled
        shifted = false
        rebuild()
    }

    fun resetShift() {
        if (shifted) {
            shifted = false
            rebuild()
        }
    }

    private fun str(id: Int) = context.getString(id)

    private fun textKeys(chars: String): List<Key> = chars.map { c ->
        val s = if (shifted) c.uppercaseChar().toString() else c.toString()
        Key(s, Action.Text(s))
    }

    private fun rows(): List<List<Key>> {
        val digits = textKeys("1234567890")
        val delete = Key("⌫", Action.Delete, 1.5f, str(R.string.key_delete), special = true)
        val bottom = buildList {
            if (symbols) {
                add(Key("ABC", Action.Letters, 1.5f, str(R.string.key_letters), special = true))
            } else {
                add(Key("?123", Action.Symbols, 1.5f, str(R.string.key_symbols), special = true))
            }
            if (showSwitchKey) add(Key("🌐", Action.SwitchIme, 1f, str(R.string.key_switch_ime), special = true))
            add(Key(",", Action.Text(",")))
            add(Key("FrancoX", Action.Space, if (showSwitchKey) 4f else 5f, str(R.string.key_space)))
            add(Key(".", Action.Text(".")))
            add(Key("⏎", Action.Enter, 1.5f, str(R.string.key_enter), special = true))
        }
        return if (symbols) {
            listOf(
                digits,
                listOf("@", "#", "$", "%", "&", "-", "+", "(", ")", "/").map { Key(it, Action.Text(it)) },
                listOf("*", "\"", "'", ":", ";", "!", "?", "_", "=").map { Key(it, Action.Text(it)) },
                listOf("~", "<", ">", "[", "]", "{", "}").map { Key(it, Action.Text(it)) } + delete,
                bottom,
            )
        } else {
            listOf(
                digits,
                textKeys("qwertyuiop"),
                textKeys("asdfghjkl"),
                listOf(
                    Key(if (shifted) "⬆" else "⇧", Action.Shift, 1.5f, str(R.string.key_shift), special = true),
                ) + textKeys("zxcvbnm") + delete,
                bottom,
            )
        }
    }

    private fun rebuild() {
        removeAllViews()
        rows().forEachIndexed { index, keys ->
            val row = LinearLayout(context).apply {
                orientation = HORIZONTAL
                gravity = Gravity.CENTER
                // Center the 9-key home row like a physical keyboard.
                if (!symbols && index == 2) setPadding(context.dp(16), 0, context.dp(16), 0)
            }
            keys.forEach { row.addView(keyView(it)) }
            addView(row, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
        }
    }

    private fun background(special: Boolean): StateListDrawable {
        fun shape(color: Int) = GradientDrawable().apply {
            cornerRadius = context.dp(6).toFloat()
            setColor(color)
        }
        return StateListDrawable().apply {
            addState(intArrayOf(android.R.attr.state_pressed), shape(palette.keyPressed))
            addState(intArrayOf(), shape(if (special) palette.specialKey else palette.key))
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun keyView(key: Key): View = TextView(context).apply {
        text = key.label
        gravity = Gravity.CENTER
        textSize = if (key.label.length > 2) 14f else 20f
        setTextColor(palette.text)
        background = background(key.special)
        contentDescription = key.description ?: key.label
        isClickable = true
        isFocusable = true
        val margin = context.dp(3)
        layoutParams = LayoutParams(0, context.dp(48), key.weight).apply {
            setMargins(margin, margin, margin, margin)
        }
        // Click is also what accessibility services trigger.
        setOnClickListener {
            performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
            handle(key.action)
        }
        if (key.action == Action.Delete) {
            // Delete repeats while held.
            val repeat = object : Runnable {
                override fun run() {
                    listener.onDelete()
                    postDelayed(this, REPEAT_INTERVAL_MS)
                }
            }
            setOnTouchListener { v, event ->
                when (event.actionMasked) {
                    MotionEvent.ACTION_DOWN -> {
                        v.isPressed = true
                        v.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                        listener.onDelete()
                        v.postDelayed(repeat, REPEAT_DELAY_MS)
                    }
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        v.isPressed = false
                        v.removeCallbacks(repeat)
                    }
                }
                true
            }
        }
    }

    private fun handle(action: Action) {
        when (action) {
            is Action.Text -> {
                listener.onText(action.value)
                resetShift()
            }
            Action.Space -> listener.onText(" ")
            Action.Delete -> listener.onDelete()
            Action.Enter -> listener.onEnter()
            Action.Shift -> {
                shifted = !shifted
                rebuild()
            }
            Action.Symbols -> setSymbols(true)
            Action.Letters -> setSymbols(false)
            Action.SwitchIme -> listener.onSwitchIme()
        }
    }

    private companion object {
        const val REPEAT_DELAY_MS = 400L
        const val REPEAT_INTERVAL_MS = 50L
    }
}
