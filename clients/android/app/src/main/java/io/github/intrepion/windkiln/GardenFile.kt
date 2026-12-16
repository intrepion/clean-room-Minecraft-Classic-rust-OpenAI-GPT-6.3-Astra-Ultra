package io.github.intrepion.windkiln

import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardCopyOption

/** A failed read never turns a fresh game into a replacement for the player's save. */
class GardenFile(private val path: Path) {
    private var writable = false

    fun restore(load: (ByteArray) -> Boolean): Boolean {
        writable = false
        writable = Files.notExists(path) ||
            (Files.size(path) in 1L..1_048_576L && load(Files.readAllBytes(path)))
        return writable
    }

    fun write(snapshot: ByteArray) {
        if (!writable || snapshot.isEmpty()) return
        val temporary = path.resolveSibling(path.fileName.toString() + ".tmp")
        Files.write(temporary, snapshot)
        Files.move(temporary, path, StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING)
    }
}
