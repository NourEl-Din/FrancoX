package io.github.noureldin.francox.keyboard

import android.text.InputType
import android.view.inputmethod.EditorInfo

/**
 * How FrancoX may behave in a given editor field (specs.md §9.3).
 *
 * @property conversionAllowed whether Franco suggestions may run at all
 * @property personalizationAllowed whether anything may ever be learned from
 *   this field. False for password/PIN, undeterminable and incognito fields.
 *   The future personal dictionary must check this.
 * @property numericLayout whether to open on the symbols/number layer
 */
data class FieldPolicy(
    val conversionAllowed: Boolean,
    val personalizationAllowed: Boolean,
    val numericLayout: Boolean,
)

object SensitiveFieldPolicy {
    private val BLOCKED = FieldPolicy(conversionAllowed = false, personalizationAllowed = false, numericLayout = false)

    fun evaluate(inputType: Int?, imeOptions: Int = 0): FieldPolicy {
        val policy = evaluateType(inputType)
        // Incognito (e.g. private browser tabs): suggestions are local and
        // stateless, so they stay available, but nothing may be learned.
        val incognito = imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING != 0
        return if (incognito) policy.copy(personalizationAllowed = false) else policy
    }

    private fun evaluateType(inputType: Int?): FieldPolicy {
        if (inputType == null || inputType == InputType.TYPE_NULL) return BLOCKED
        val variation = inputType and InputType.TYPE_MASK_VARIATION
        return when (inputType and InputType.TYPE_MASK_CLASS) {
            InputType.TYPE_CLASS_TEXT -> when (variation) {
                InputType.TYPE_TEXT_VARIATION_PASSWORD,
                InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
                InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD,
                -> BLOCKED

                InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
                InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
                InputType.TYPE_TEXT_VARIATION_URI,
                -> FieldPolicy(conversionAllowed = false, personalizationAllowed = true, numericLayout = false)

                else -> FieldPolicy(
                    conversionAllowed = inputType and InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS == 0,
                    personalizationAllowed = true,
                    numericLayout = false,
                )
            }

            InputType.TYPE_CLASS_NUMBER ->
                if (variation == InputType.TYPE_NUMBER_VARIATION_PASSWORD) {
                    BLOCKED.copy(numericLayout = true)
                } else {
                    FieldPolicy(conversionAllowed = false, personalizationAllowed = true, numericLayout = true)
                }

            InputType.TYPE_CLASS_PHONE, InputType.TYPE_CLASS_DATETIME ->
                FieldPolicy(conversionAllowed = false, personalizationAllowed = true, numericLayout = true)

            else -> BLOCKED
        }
    }
}
