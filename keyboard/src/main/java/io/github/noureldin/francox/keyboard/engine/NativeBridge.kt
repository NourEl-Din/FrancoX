package io.github.noureldin.francox.keyboard.engine

/**
 * Raw JNI entry points implemented in `native/android-jni`. Use
 * [FrancoXEngine] instead of calling these directly.
 */
internal object NativeBridge {
    /** False when the native library is missing or failed to load. */
    val loaded: Boolean by lazy {
        try {
            System.loadLibrary("francox_jni")
            true
        } catch (t: Throwable) {
            false
        }
    }

    @JvmStatic external fun nativeCreate(): Long

    @JvmStatic external fun nativeDestroy(handle: Long)

    @JvmStatic external fun nativeVersion(handle: Long): String?

    /** Returns `[status, candidate...]`, or null on a JNI failure. */
    @JvmStatic external fun nativeConvert(
        handle: Long,
        requestId: Long,
        text: String,
        phrase: Boolean,
        maxCandidates: Int,
    ): Array<String?>?
}
