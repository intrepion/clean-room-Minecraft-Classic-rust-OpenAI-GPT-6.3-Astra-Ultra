package io.github.intrepion.windkiln

import android.app.Activity
import android.app.AlertDialog
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.Choreographer
import android.view.Gravity
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import java.io.IOException

private val materials = arrayOf(
    "Grass", "Clay", "Stone", "Wood", "Leaves", "Plank", "Glass", "Water",
    "Lamp", "Copper", "Turbine", "Flower", "Sand", "Brick", "Canvas", "Blossom"
)

class GardenActivity : Activity(), SurfaceHolder.Callback, Choreographer.FrameCallback {
    private val clock by lazy { Choreographer.getInstance() }
    private val storage by lazy { GardenFile(filesDir.toPath().resolve("garden.wkiln")) }
    private val stick = Stick()
    private var handle = 0L
    private var running = false
    private var paused = false
    private var vertical = 0f
    private var previous = 0L
    private var saved = 0L
    private var warning = false
    private lateinit var material: Button
    private lateinit var flight: Button
    private lateinit var lamps: TextView
    private lateinit var joystick: Joystick

    private fun dp(value: Int) = (value * resources.displayMetrics.density).toInt()

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        val screen = FrameLayout(this)
        val world = SurfaceView(this)
        world.holder.addCallback(this)
        screen.addView(world)
        installLook(world)
        val hud = FrameLayout(this)
        hud.fitsSystemWindows = true
        screen.addView(hud)
        hud.isMotionEventSplittingEnabled = true
        screen.isMotionEventSplittingEnabled = true
        val crosshair = TextView(this).apply {
            text = "+"
            textSize = 32f
            setTextColor(0xffffffff.toInt())
            setShadowLayer(4f, 1f, 1f, 0xff102f3a.toInt())
        }
        screen.addView(crosshair, FrameLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT, Gravity.CENTER))

        val top = row()
        material = button("Blocks") { palette() }
        flight = button("Fly") { act(19) }
        top.addView(button("Menu") { menu() })
        top.addView(material)
        top.addView(flight)
        hud.addView(top, corner(Gravity.TOP or Gravity.START))

        lamps = TextView(this).apply {
            textSize = 15f
            setTextColor(0xffffffff.toInt())
            setShadowLayer(5f, 1f, 2f, 0xff17394c.toInt())
        }
        hud.addView(lamps, corner(Gravity.TOP or Gravity.START).apply { topMargin = dp(64) })

        joystick = Joystick()
        hud.addView(joystick, FrameLayout.LayoutParams(dp(116), dp(116), Gravity.BOTTOM or Gravity.START)
            .apply { setMargins(dp(14), 0, dp(14), dp(24)) })
        val edits = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(row().apply {
                addView(lift("Up", 1f))
                addView(lift("Down", -1f))
            })
            addView(row().apply {
                addView(button("Remove") { act(17) })
                addView(button("Place") { act(18) })
            })
        }
        hud.addView(edits, corner(Gravity.BOTTOM or Gravity.END))
        setContentView(screen)
    }

    private fun row() = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
    private fun corner(gravity: Int) =
        FrameLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT, gravity)
            .apply { setMargins(dp(8), dp(8), dp(8), dp(14)) }

    private fun button(label: String, pressed: () -> Unit) = Button(this).apply {
        text = label
        isAllCaps = false
        typeface = Typeface.DEFAULT_BOLD
        textSize = 15f
        minWidth = dp(72)
        minimumWidth = dp(72)
        setTextColor(0xff203b47.toInt())
        setPadding(dp(12), 0, dp(12), 0)
        background = GradientDrawable().apply {
            cornerRadius = dp(12).toFloat()
            setColor(if (label == "Place") 0xff48d7b7.toInt() else 0xfffff5d8.toInt())
            setStroke(dp(2), 0xff203b47.toInt())
        }
        layoutParams = LinearLayout.LayoutParams(WRAP_CONTENT, dp(48)).apply {
            setMargins(dp(2), dp(2), dp(2), dp(2))
        }
        setOnClickListener { if (handle != 0L) pressed() }
    }

    private fun lift(label: String, direction: Float) = button(label) {}.apply {
        setOnTouchListener { _, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> vertical = direction
                MotionEvent.ACTION_CANCEL, MotionEvent.ACTION_UP -> vertical = 0f
            }
            false
        }
    }

    private fun installLook(view: View) {
        var x = 0f
        var y = 0f
        view.setOnTouchListener { _, event ->
            if (event.actionMasked == MotionEvent.ACTION_MOVE && handle != 0L) {
                val scale = .004f / resources.displayMetrics.density
                Native.look(handle, (event.x - x) * scale, (y - event.y) * scale)
            }
            x = event.x
            y = event.y
            true
        }
    }

    private inner class Joystick : View(this@GardenActivity) {
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG)

        override fun onDraw(canvas: Canvas) {
            val radius = width / 2f
            paint.color = 0xaa183948.toInt()
            canvas.drawCircle(radius, radius, radius, paint)
            paint.color = 0xfffdf4dd.toInt()
            canvas.drawCircle(radius * (1 + .54f * stick.right), radius * (1 - .54f * stick.forward),
                radius * .43f, paint)
        }

        override fun onTouchEvent(event: MotionEvent): Boolean {
            when (event.actionMasked) {
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> stick.reset()
                else -> stick.drag(event.x - width / 2f, event.y - height / 2f, width * .27f)
            }
            invalidate()
            return true
        }
    }

    private fun act(id: Int) {
        Native.action(handle, id)
        updateHud()
    }

    private fun updateHud() {
        material.text = materials.getOrNull(Native.selected(handle) - 1) ?: "Blocks"
        flight.text = if (Native.flying(handle)) "Land" else "Fly"
        lamps.text = getString(R.string.lamp_count, Native.lamps(handle))
    }

    private fun menu() {
        paused = true
        stop()
        AlertDialog.Builder(this).setTitle("Windkiln")
            .setItems(arrayOf("Resume", "Undo", "Redo", "Respawn", "Save and close")) { _, index ->
                when (index) {
                    1 -> act(21)
                    2 -> act(22)
                    3 -> act(20)
                    4 -> finish()
                }
            }
            .setOnDismissListener { paused = false; start() }.show()
    }

    private fun palette() {
        paused = true
        stop()
        AlertDialog.Builder(this).setTitle("Choose a block")
            .setItems(materials) { _, index -> act(index + 1) }
            .setOnDismissListener { paused = false; start() }.show()
    }

    override fun surfaceCreated(holder: SurfaceHolder) = Unit

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        if (width == 0 || height == 0) return
        if (handle != 0L) {
            Native.resize(handle, width, height)
            return
        }
        handle = Native.create(holder.surface, width, height)
        if (handle == 0L) {
            lamps.text = "No compatible graphics device"
            return
        }
        try {
            if (!storage.restore { Native.load(handle, it) }) warn()
        } catch (_: IOException) {
            warn()
        }
        updateHud()
        start()
    }

    private fun warn() {
        if (warning) return
        warning = true
        Toast.makeText(this, "Storage unavailable. Your previous save is preserved.", Toast.LENGTH_LONG).show()
    }

    private fun save() {
        if (handle == 0L) return
        try {
            storage.write(Native.save(handle))
        } catch (_: IOException) {
            warn()
        }
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        stop()
        if (handle != 0L) Native.destroy(handle)
        handle = 0
    }

    override fun onResume() {
        super.onResume()
        running = true
        start()
    }

    override fun onPause() {
        running = false
        stop()
        super.onPause()
    }

    private fun start() {
        if (!running || paused || handle == 0L || isFinishing) return
        clock.removeFrameCallback(this)
        previous = 0
        saved = 0
        clock.postFrameCallback(this)
    }

    private fun stop() {
        clock.removeFrameCallback(this)
        stick.reset()
        joystick.invalidate()
        vertical = 0f
        save()
    }

    override fun doFrame(now: Long) {
        if (!running || paused || handle == 0L) return
        if (previous == 0L) previous = now
        Native.move(handle, stick.forward, stick.right, vertical, vertical > 0f, false)
        Native.frame(handle, (now - previous) / 1_000_000_000f)
        previous = now
        if (saved == 0L) saved = now
        if (now - saved > 10_000_000_000L) {
            save()
            saved = now
        }
        clock.postFrameCallback(this)
    }
}
