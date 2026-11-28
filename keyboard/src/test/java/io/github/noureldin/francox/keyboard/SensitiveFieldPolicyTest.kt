package io.github.noureldin.francox.keyboard

import android.text.InputType.TYPE_CLASS_DATETIME
import android.text.InputType.TYPE_CLASS_NUMBER
import android.text.InputType.TYPE_CLASS_PHONE
import android.text.InputType.TYPE_CLASS_TEXT
import android.text.InputType.TYPE_NULL
import android.text.InputType.TYPE_NUMBER_VARIATION_PASSWORD
import android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE
import android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
import android.text.InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS
import android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD
import android.text.InputType.TYPE_TEXT_VARIATION_SHORT_MESSAGE
import android.text.InputType.TYPE_TEXT_VARIATION_URI
import android.text.InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
import android.text.InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS
import android.text.InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD
import android.view.inputmethod.EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SensitiveFieldPolicyTest {

    private fun eval(type: Int?) = SensitiveFieldPolicy.evaluate(type)

    @Test
    fun ordinaryTextAllowsConversion() {
        assertTrue(eval(TYPE_CLASS_TEXT).conversionAllowed)
        assertTrue(eval(TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_SHORT_MESSAGE or TYPE_TEXT_FLAG_MULTI_LINE).conversionAllowed)
    }

    @Test
    fun passwordsAndPinsAreSensitive() {
        for (type in listOf(
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_PASSWORD,
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_WEB_PASSWORD,
            TYPE_CLASS_NUMBER or TYPE_NUMBER_VARIATION_PASSWORD,
        )) {
            val p = eval(type)
            assertFalse("type $type", p.conversionAllowed)
            assertFalse("type $type", p.personalizationAllowed)
        }
    }

    @Test
    fun undeterminableFieldsAreBlocked() {
        assertFalse(eval(null).personalizationAllowed)
        assertFalse(eval(TYPE_NULL).personalizationAllowed)
        assertFalse(eval(TYPE_NULL).conversionAllowed)
    }

    @Test
    fun incognitoKeepsSuggestionsButBlocksLearning() {
        val p = SensitiveFieldPolicy.evaluate(TYPE_CLASS_TEXT, IME_FLAG_NO_PERSONALIZED_LEARNING)
        assertTrue(p.conversionAllowed)
        assertFalse(p.personalizationAllowed)
        assertTrue(eval(TYPE_CLASS_TEXT).personalizationAllowed)
    }

    @Test
    fun emailUriPhoneNumberDateDefaultToNoConversion() {
        for (type in listOf(
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_URI,
            TYPE_CLASS_PHONE,
            TYPE_CLASS_NUMBER,
            TYPE_CLASS_DATETIME,
        )) {
            assertFalse("type $type", eval(type).conversionAllowed)
        }
        assertTrue(eval(TYPE_CLASS_PHONE).numericLayout)
        assertTrue(eval(TYPE_CLASS_PHONE).personalizationAllowed)
    }

    @Test
    fun appRequestForNoSuggestionsIsRespected() {
        assertFalse(eval(TYPE_CLASS_TEXT or TYPE_TEXT_FLAG_NO_SUGGESTIONS).conversionAllowed)
    }
}
