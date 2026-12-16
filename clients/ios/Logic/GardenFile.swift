import Foundation

struct GardenFile {
    let url: URL
    private var writable = false

    init(url: URL) {
        self.url = url
    }

    mutating func restore(_ load: (Data) -> Bool) throws -> Bool {
        writable = false
        do {
            let data = try Data(contentsOf: url)
            writable = !data.isEmpty && data.count <= 1_048_576 && load(data)
        } catch CocoaError.fileReadNoSuchFile {
            writable = true
        }
        return writable
    }

    func save(_ bytes: Data) throws {
        guard writable && !bytes.isEmpty else { return }
        try bytes.write(to: url, options: .atomic)
    }
}
