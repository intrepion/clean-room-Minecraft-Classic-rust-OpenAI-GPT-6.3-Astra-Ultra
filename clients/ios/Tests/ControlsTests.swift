import Foundation
import Testing
@testable import WindkilnControls

@Test func movementStopsOnRelease() {
    var stick = Stick()
    stick.drag(x: 150, y: -200, radius: 50)
    #expect(abs(stick.forward - 0.8) < 0.001)
    #expect(abs(stick.right - 0.6) < 0.001)
    stick.reset()
    #expect(stick.right == 0)
    #expect(stick.forward == 0)
}

@Test func rejectedWorldIsPreserved() throws {
    let path = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: path) }
    var first = GardenFile(url: path)
    let initial = try first.restore { _ in false }
    #expect(initial)
    try first.save(Data([1, 2, 3]))
    var reopened = GardenFile(url: path)
    let accepted = try reopened.restore { _ in false }
    #expect(!accepted)
    try reopened.save(Data([4]))
    #expect(try Data(contentsOf: path) == Data([1, 2, 3]))
    let restored = try reopened.restore { Array($0) == [1, 2, 3] }
    #expect(restored)
    try reopened.save(Data([5]))
    #expect(try Data(contentsOf: path) == Data([5]))
}
