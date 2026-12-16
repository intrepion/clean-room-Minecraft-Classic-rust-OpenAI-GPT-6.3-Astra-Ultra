package io.github.intrepion.windkiln

import java.nio.file.Files
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class GardenFileTest {
    @Test
    fun aRejectedSnapshotSurvivesTheNextAutosave() {
        val dir = Files.createTempDirectory("windkiln")
        try {
            val path = dir.resolve("garden.wkiln")
            val bytes = byteArrayOf(86, 2, 17)
            val initial = GardenFile(path)
            assertTrue(initial.restore { false })
            initial.write(bytes)
            val reopened = GardenFile(path)
            assertFalse(reopened.restore { false })
            reopened.write(byteArrayOf(6))
            assertArrayEquals(bytes, Files.readAllBytes(path))
            val valid = GardenFile(path)
            assertTrue(valid.restore { it.contentEquals(bytes) })
            valid.write(byteArrayOf(1, 2))
            assertArrayEquals(byteArrayOf(1, 2), Files.readAllBytes(path))
        } finally {
            dir.toFile().deleteRecursively()
        }
    }
}
