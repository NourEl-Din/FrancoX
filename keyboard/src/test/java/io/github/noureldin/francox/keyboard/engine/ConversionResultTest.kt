package io.github.noureldin.francox.keyboard.engine

import org.junit.Assert.assertEquals
import org.junit.Test

class ConversionResultTest {

    @Test
    fun parsesCandidates() {
        assertEquals(
            ConversionResult.Candidates(listOf("أنت", "انت")),
            ConversionResult.fromNative(arrayOf("ok", "أنت", "انت")),
        )
    }

    @Test
    fun okWithoutCandidatesIsNoConversion() {
        assertEquals(ConversionResult.NoConversion, ConversionResult.fromNative(arrayOf("ok")))
        assertEquals(ConversionResult.NoConversion, ConversionResult.fromNative(arrayOf("ok", null, "")))
    }

    @Test
    fun parsesNoConversionAndErrors() {
        assertEquals(ConversionResult.NoConversion, ConversionResult.fromNative(arrayOf("no_conversion")))
        assertEquals(
            ConversionResult.Failed("oversized_input"),
            ConversionResult.fromNative(arrayOf("error:oversized_input")),
        )
    }

    @Test
    fun nullOrEmptyIsNativeFailure() {
        assertEquals(ConversionResult.Failed("native"), ConversionResult.fromNative(null))
        assertEquals(ConversionResult.Failed("native"), ConversionResult.fromNative(emptyArray()))
        assertEquals(ConversionResult.Failed("native"), ConversionResult.fromNative(arrayOf(null)))
    }
}
