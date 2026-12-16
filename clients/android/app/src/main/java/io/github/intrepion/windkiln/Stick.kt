package io.github.intrepion.windkiln

import kotlin.math.hypot

class Stick {
    var forward = 0f
        private set
    var right = 0f
        private set

    fun drag(dx: Float, dy: Float, radius: Float) {
        val scale = maxOf(1f, radius, hypot(dx, dy))
        right = dx / scale
        forward = -dy / scale
    }

    fun reset() = drag(0f, 0f, 1f)
}
