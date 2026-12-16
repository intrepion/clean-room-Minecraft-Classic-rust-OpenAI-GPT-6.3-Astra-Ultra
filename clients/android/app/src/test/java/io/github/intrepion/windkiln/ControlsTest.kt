package io.github.intrepion.windkiln

import org.junit.Assert.assertEquals
import org.junit.Test

class ControlsTest {
    @Test
    fun diagonalDragAndRelease() {
        val stick = Stick()
        stick.drag(150f, -200f, 50f)
        assertEquals(.6f, stick.right, .001f)
        assertEquals(.8f, stick.forward, .001f)
        stick.reset()
        assertEquals(0f, stick.right, .001f)
        assertEquals(0f, stick.forward, .001f)
    }
}
