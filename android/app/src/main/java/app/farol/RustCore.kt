package app.farol

/**
 * Ponte para o núcleo Rust compartilhado. Comandos e respostas em
 * JSON, mesmo caminho que a interface Windows usa.
 */
object RustCore {
    init {
        System.loadLibrary("farol")
    }

    @JvmStatic
    external fun nativeCreate(): Long

    @JvmStatic
    external fun nativeDestroy(id: Long)

    @JvmStatic
    external fun nativeCommand(id: Long, json: String): String?

    @JvmStatic
    external fun nativeVersion(): String?
}
