import Foundation

struct Stick {
    private(set) var forward: Float = 0
    private(set) var right: Float = 0

    mutating func drag(x: Float, y: Float, radius: Float) {
        let scale = max(1, radius, hypot(x, y))
        right = x / scale
        forward = -y / scale
    }

    mutating func reset() {
        self = Stick()
    }
}
