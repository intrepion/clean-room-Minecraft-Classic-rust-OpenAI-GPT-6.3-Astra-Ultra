import Foundation

enum Snapshot {
    static func read(_ handle: UInt64) -> Data {
        let size = wk_save(handle, nil, 0)
        guard size > 0 && size <= 1_048_576 else { return Data() }
        var bytes = Data(count: Int(size))
        let written = bytes.withUnsafeMutableBytes { buffer in
            wk_save(handle, buffer.bindMemory(to: UInt8.self).baseAddress, size)
        }
        return written == size ? bytes : Data()
    }

    static func restore(_ handle: UInt64, from data: Data) -> Bool {
        guard !data.isEmpty && data.count <= 1_048_576 else { return false }
        return data.withUnsafeBytes { buffer in
            wk_load(handle, buffer.bindMemory(to: UInt8.self).baseAddress, UInt32(buffer.count))
        }
    }
}
