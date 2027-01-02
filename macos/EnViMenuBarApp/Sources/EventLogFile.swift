// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

import Foundation

/// Tệp nhật ký `events.log`: ghi nối, đầy thì giữ nửa mới nhất.
///
/// Trước 02/01/2027 tệp chạm 200 KB là bị ghi đè bằng đúng một dòng, nên lúc cần tra lỗi chập chờn thì
/// mọi dòng trước đó đã mất.
enum EventLogFile {
    static let maxBytes = 200_000

    /// Nửa sau của tệp, bắt đầu từ đầu một dòng trọn vẹn.
    static func newestHalf(_ data: Data, maxBytes: Int) -> Data {
        let keep = maxBytes / 2
        guard data.count > keep else { return data }
        let tail = data.suffix(keep)
        guard let lineEnd = tail.firstIndex(of: 0x0A) else { return Data() }
        return Data(tail.suffix(from: tail.index(after: lineEnd)))
    }

    static func append(_ line: Data, to url: URL, maxBytes: Int = maxBytes) {
        let manager = FileManager.default
        defer { try? manager.setAttributes([.posixPermissions: 0o600], ofItemAtPath: url.path) }
        let size = (try? manager.attributesOfItem(atPath: url.path)[.size] as? Int) ?? nil
        if let size, size + line.count <= maxBytes, let file = try? FileHandle(forWritingTo: url) {
            _ = try? file.seekToEnd()
            try? file.write(contentsOf: line)
            try? file.close()
            return
        }
        let old = (try? Data(contentsOf: url)) ?? Data()
        try? (newestHalf(old, maxBytes: maxBytes) + line).write(to: url, options: .atomic)
    }
}
