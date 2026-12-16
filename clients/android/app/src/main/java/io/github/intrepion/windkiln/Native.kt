package io.github.intrepion.windkiln

import android.view.Surface

internal object Native {
    init { System.loadLibrary("windkiln_mobile") }

    external fun create(surface: Surface, width: Int, height: Int): Long
    external fun resize(handle: Long, width: Int, height: Int)
    external fun frame(handle: Long, seconds: Float)
    external fun move(handle: Long, forward: Float, right: Float, up: Float, jump: Boolean, sprint: Boolean)
    external fun look(handle: Long, yaw: Float, pitch: Float)
    external fun action(handle: Long, command: Int)
    external fun selected(handle: Long): Int
    external fun flying(handle: Long): Boolean
    external fun lamps(handle: Long): Int
    external fun save(handle: Long): ByteArray
    external fun load(handle: Long, data: ByteArray): Boolean
    external fun destroy(handle: Long)
}
