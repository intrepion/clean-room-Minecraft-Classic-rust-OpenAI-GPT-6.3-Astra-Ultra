import QuartzCore
import SwiftUI
import UIKit

@MainActor
final class Garden: NSObject, ObservableObject {
    @Published private(set) var material = 10
    @Published private(set) var flying = false
    @Published private(set) var lamps = 0
    @Published private(set) var warning: String?
    @Published var stick = Stick()
    var vertical: Float = 0

    private var handle: UInt64 = 0
    private var link: CADisplayLink?
    private var previous: CFTimeInterval = 0
    private var autosaved: CFTimeInterval = 0
    private var active = false
    private var storage = GardenFile(url: URL.documentsDirectory.appending(path: "garden.wkiln"))

    func attach(_ view: UIView, width: UInt32, height: UInt32) {
        if handle != 0 {
            wk_resize(handle, width, height)
            return
        }
        handle = wk_create(Unmanaged.passUnretained(view).toOpaque(), width, height)
        guard handle != 0 else {
            warning = "Unable to open the Metal surface."
            return
        }
        let id = handle
        do {
            let accepted = try storage.restore { Snapshot.restore(id, from: $0) }
            if !accepted { warning = "Could not restore this garden. Automatic saving is off." }
        } catch {
            warning = "Could not open the save file. Automatic saving is off."
        }
        start()
    }

    func detach() {
        stop()
        guard handle != 0 else { return }
        wk_destroy(handle)
        handle = 0
    }

    func resume(_ value: Bool) {
        active = value
        if active { start() } else { stop() }
    }

    private func start() {
        guard active && link == nil && handle != 0 else { return }
        previous = 0
        autosaved = 0
        let timer = CADisplayLink(target: self, selector: #selector(frame(_:)))
        timer.add(to: .main, forMode: .common)
        link = timer
    }

    private func stop() {
        link?.invalidate()
        link = nil
        stick.reset()
        vertical = 0
        save()
    }

    private func save() {
        guard handle != 0 else { return }
        do {
            try storage.save(Snapshot.read(handle))
        } catch {
            warning = "Save failed. Check available storage."
        }
    }

    func look(x: CGFloat, y: CGFloat) {
        guard handle != 0 else { return }
        wk_look(handle, Float(x) * 0.004, Float(-y) * 0.004)
    }

    func action(_ command: Int) {
        guard handle != 0 else { return }
        wk_action(handle, Int32(command))
        updateHUD()
    }

    private func updateHUD() {
        let block = Int(wk_selected(handle))
        if block != material && (1...16).contains(block) { material = block }
        if flying != wk_flying(handle) { flying.toggle() }
        let lit = Int(wk_lamps(handle))
        if lamps != lit { lamps = lit }
    }

    @objc private func frame(_ timer: CADisplayLink) {
        guard active && handle != 0 else { return }
        if previous == 0 { previous = timer.timestamp }
        wk_move(handle, stick.forward, stick.right, vertical, vertical > 0, false)
        wk_frame(handle, Float(timer.timestamp - previous))
        previous = timer.timestamp
        updateHUD()
        if autosaved == 0 { autosaved = previous }
        if previous - autosaved >= 10 {
            save()
            autosaved = previous
        }
    }
}

final class MetalSurface: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }
    weak var garden: Garden?

    override func didMoveToWindow() {
        super.didMoveToWindow()
        if window != nil { setNeedsLayout() } else { garden?.detach() }
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        guard let window, let metal = layer as? CAMetalLayer else { return }
        let scale = window.screen.scale
        let width = UInt32(max(0, bounds.width * scale))
        let height = UInt32(max(0, bounds.height * scale))
        guard width > 0 && height > 0 else { return }
        metal.contentsScale = scale
        metal.drawableSize = CGSize(width: CGFloat(width), height: CGFloat(height))
        garden?.attach(self, width: width, height: height)
    }
}

struct GameSurface: UIViewRepresentable {
    let garden: Garden

    func makeUIView(context: Context) -> MetalSurface {
        let view = MetalSurface()
        view.garden = garden
        return view
    }

    func updateUIView(_ view: MetalSurface, context: Context) {}

    static func dismantleUIView(_ view: MetalSurface, coordinator: ()) {
        view.garden?.detach()
        view.garden = nil
    }
}
