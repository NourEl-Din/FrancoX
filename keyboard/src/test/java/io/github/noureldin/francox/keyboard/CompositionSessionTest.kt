package io.github.noureldin.francox.keyboard

import io.github.noureldin.francox.keyboard.engine.ConversionScope
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class CompositionSessionTest {

    private fun session(text: String) = CompositionSession().apply { text.forEach { append(it.toString()) } }

    @Test
    fun wordRequestCoversOnlyTheActiveWord() {
        val s = session("ana 3ayz")
        val r = s.currentRequest(phrasesEnabled = true)!!
        assertEquals(ConversionScope.WORD, r.scope)
        assertEquals("ana ", r.prefix)
        assertEquals("3ayz", r.source)
        assertEquals("ana عايز", s.replacementFor(r, "عايز"))
    }

    @Test
    fun phraseRequestAfterSpaceWithTwoWords() {
        val s = session("ana 3ayz ")
        val r = s.currentRequest(phrasesEnabled = true)!!
        assertEquals(ConversionScope.PHRASE, r.scope)
        assertEquals("", r.prefix)
        assertEquals("ana 3ayz ", r.source)
    }

    @Test
    fun noPhraseWhenDisabledOrSingleWord() {
        assertNull(session("ana 3ayz ").currentRequest(phrasesEnabled = false))
        assertNull(session("ana ").currentRequest(phrasesEnabled = true))
    }

    @Test
    fun noRequestForOneCharacterFragments() {
        assertNull(session("a").currentRequest(true))
        assertNull(session("ana w").currentRequest(true))
        assertNull(CompositionSession().currentRequest(true))
    }

    @Test
    fun staleCandidateIsRejectedAfterAnyChange() {
        val s = session("3ayz")
        val r = s.currentRequest(true)!!
        s.append("a")
        assertNull("typed after request", s.replacementFor(r, "عايز"))

        val s2 = session("3ayz")
        val r2 = s2.currentRequest(true)!!
        s2.deleteLast()
        s2.append("z")
        assertEquals("3ayz", s2.text)
        assertNull("same text but newer revision", s2.replacementFor(r2, "عايز"))
    }

    @Test
    fun resetInvalidatesAndClears() {
        val s = session("ana")
        val r = s.currentRequest(true)!!
        val rev = s.revision
        s.reset()
        assertTrue(s.isEmpty)
        assertNotEquals(rev, s.revision)
        assertNull(s.replacementFor(r, "أنا"))
    }

    @Test
    fun deleteLastRemovesWholeCodePoint() {
        val s = session("ana")
        s.append("😂")
        assertTrue(s.deleteLast())
        assertEquals("ana", s.text)
        assertTrue(s.deleteLast())
        assertEquals("an", s.text)
        val empty = CompositionSession()
        assertFalse(empty.deleteLast())
    }

    @Test
    fun appendRespectsLimit() {
        val s = CompositionSession(maxChars = 3)
        s.append("abc")
        assertFalse(s.canAppend("d"))
    }

    @Test
    fun requestIdsAreUnique() {
        val s = session("ana")
        val a = s.currentRequest(true)!!
        val b = s.currentRequest(true)!!
        assertNotEquals(a.id, b.id)
    }
}
