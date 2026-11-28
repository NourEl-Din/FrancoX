package io.github.noureldin.francox.keyboard

import io.github.noureldin.francox.keyboard.engine.ConversionScope

/** A conversion request bound to one revision of the composing text. */
data class SuggestionRequest(
    val id: Long,
    val revision: Long,
    val scope: ConversionScope,
    /** Composing text before the converted part (word scope); empty for phrases. */
    val prefix: String,
    /** The exact text sent to the engine. */
    val source: String,
)

/**
 * The text FrancoX currently owns as the editor's composing region. Only this
 * text may ever be replaced. Every change bumps [revision]. A candidate is
 * applied only if its request's revision and source still match
 * (specs.md §9.1).
 *
 * Pure Kotlin, with no Android dependencies, so it is unit-testable.
 */
class CompositionSession(private val maxChars: Int = MAX_COMPOSING_CHARS) {
    private val buffer = StringBuilder()
    private var nextRequestId = 0L

    var revision: Long = 0
        private set

    val text: String get() = buffer.toString()
    val isEmpty: Boolean get() = buffer.isEmpty()

    fun canAppend(s: String): Boolean = buffer.length + s.length <= maxChars

    fun append(s: String) {
        require(canAppend(s)) { "composing text limit exceeded" }
        buffer.append(s)
        revision++
    }

    /** Removes the last code point. Returns false if nothing was composing. */
    fun deleteLast(): Boolean {
        if (buffer.isEmpty()) return false
        buffer.setLength(buffer.offsetByCodePoints(buffer.length, -1))
        revision++
        return true
    }

    fun reset() {
        buffer.setLength(0)
        revision++
    }

    /**
     * What to ask the engine for, given the current composing text:
     * - while typing a word: that word (word scope), if it is at least 2 chars
     * - right after a space, when phrases are enabled and there are at least
     *   2 words: the whole composing phrase (phrase scope)
     * - otherwise nothing
     */
    fun currentRequest(phrasesEnabled: Boolean): SuggestionRequest? {
        if (buffer.isEmpty()) return null
        val t = text
        if (t.last().isWhitespace()) {
            if (!phrasesEnabled) return null
            val words = t.split(WHITESPACE).count { it.isNotEmpty() }
            if (words < 2) return null
            return SuggestionRequest(++nextRequestId, revision, ConversionScope.PHRASE, "", t)
        }
        val start = t.indexOfLast { it.isWhitespace() } + 1
        val word = t.substring(start)
        if (word.codePointCount(0, word.length) < 2) return null
        return SuggestionRequest(++nextRequestId, revision, ConversionScope.WORD, t.substring(0, start), word)
    }

    /**
     * The full replacement for the composing region if [candidate] (from
     * [request]) is still valid, or null if the text has changed since.
     */
    fun replacementFor(request: SuggestionRequest, candidate: String): String? {
        if (request.revision != revision || text != request.prefix + request.source) return null
        return request.prefix + candidate
    }

    companion object {
        const val MAX_COMPOSING_CHARS = 200
        private val WHITESPACE = Regex("\\s+")
    }
}
