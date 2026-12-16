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

@Test func invalidSizesNeverReachTheDecoder() throws {
    let path = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: path) }
    var storage = GardenFile(url: path)
    let new = try storage.restore { _ in false }
    #expect(new)
    try storage.save(Data())
    #expect(!FileManager.default.fileExists(atPath: path.path))
    for size in [0, 1_048_577] {
        let data = Data(count: size)
        try data.write(to: path)
        let accepted = try storage.restore { _ in
            Issue.record("Invalid size reached the decoder")
            return false
        }
        #expect(!accepted)
        try storage.save(Data([2]))
        #expect(try Data(contentsOf: path) == data)
    }
}
