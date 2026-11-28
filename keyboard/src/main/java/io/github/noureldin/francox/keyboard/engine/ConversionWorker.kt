package io.github.noureldin.francox.keyboard.engine

import android.os.Handler
import android.os.Looper
import io.github.noureldin.francox.keyboard.SuggestionRequest
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicLong

/**
 * Runs all engine work on one background thread, so key handling never
 * waits on conversion. Results are posted back to the main thread. A request
 * superseded before it starts is skipped. The caller still checks each
 * result's revision, because a superseded request may already be running.
 *
 * All public methods must be called on the main thread.
 */
class ConversionWorker(
    private val onReady: (available: Boolean) -> Unit,
    private val onResult: (SuggestionRequest, ConversionResult) -> Unit,
) {
    private val executor = Executors.newSingleThreadExecutor { r ->
        Thread(r, "francox-conversion").apply { isDaemon = true }
    }
    private val main = Handler(Looper.getMainLooper())
    private val latestRequestId = AtomicLong(NO_REQUEST)
    private var closed = false

    /** Confined to the executor thread. */
    private var engine: FrancoXEngine? = null

    @Volatile
    var available: Boolean = false
        private set

    fun start() {
        executor.execute {
            engine = FrancoXEngine.create()
            val ok = engine != null
            available = ok
            main.post { if (!closed) onReady(ok) }
        }
    }

    fun submit(request: SuggestionRequest) {
        if (closed) return
        latestRequestId.set(request.id)
        executor.execute {
            if (latestRequestId.get() != request.id) return@execute
            val result = engine?.convert(request.id, request.source, request.scope)
                ?: ConversionResult.Failed("unavailable")
            main.post { if (!closed) onResult(request, result) }
        }
    }

    /** Drops queued work; any in-flight result is ignored by revision. */
    fun cancelPending() {
        latestRequestId.set(NO_REQUEST)
    }

    fun shutdown() {
        if (closed) return
        closed = true
        latestRequestId.set(NO_REQUEST)
        executor.execute {
            engine?.close()
            engine = null
        }
        executor.shutdown()
    }

    private companion object {
        const val NO_REQUEST = -1L
    }
}
