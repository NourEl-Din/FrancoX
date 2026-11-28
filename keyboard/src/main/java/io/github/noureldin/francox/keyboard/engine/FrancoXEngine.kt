package io.github.noureldin.francox.keyboard.engine

enum class ConversionScope { WORD, PHRASE }

/** Typed result of one conversion. Never carries the source text. */
sealed interface ConversionResult {
    data class Candidates(val texts: List<String>) : ConversionResult

    data object NoConversion : ConversionResult

    /** [reason] is a fixed code such as `oversized_input`, never user text. */
    data class Failed(val reason: String) : ConversionResult

    companion object {
        fun fromNative(raw: Array<out String?>?): ConversionResult {
            if (raw.isNullOrEmpty()) return Failed("native")
            return when (val status = raw[0]) {
                "ok" -> {
                    val texts = raw.drop(1).filterNotNull().filter { it.isNotEmpty() }
                    if (texts.isEmpty()) NoConversion else Candidates(texts)
                }
                "no_conversion" -> NoConversion
                else -> Failed(status?.removePrefix("error:") ?: "native")
            }
        }
    }
}

/**
 * Owns one native engine instance. Not thread-safe: confine each instance
 * to a single thread (see [ConversionWorker]). Every failure becomes a
 * [ConversionResult.Failed], so callers can always fall back to literal typing.
 */
class FrancoXEngine private constructor(private var handle: Long) : AutoCloseable {

    val version: String? = runCatching { NativeBridge.nativeVersion(handle) }.getOrNull()

    fun convert(
        requestId: Long,
        text: String,
        scope: ConversionScope,
        maxCandidates: Int = MAX_CANDIDATES,
    ): ConversionResult {
        val h = handle
        if (h == 0L) return ConversionResult.Failed("closed")
        return try {
            ConversionResult.fromNative(
                NativeBridge.nativeConvert(h, requestId, text, scope == ConversionScope.PHRASE, maxCandidates),
            )
        } catch (t: Throwable) {
            ConversionResult.Failed("native")
        }
    }

    override fun close() {
        val h = handle
        handle = 0
        if (h != 0L) runCatching { NativeBridge.nativeDestroy(h) }
    }

    companion object {
        const val MAX_CANDIDATES = 3

        /** Returns null if the native library or engine data is unavailable. */
        fun create(): FrancoXEngine? {
            if (!NativeBridge.loaded) return null
            val h = try {
                NativeBridge.nativeCreate()
            } catch (t: Throwable) {
                0L
            }
            return if (h != 0L) FrancoXEngine(h) else null
        }
    }
}
