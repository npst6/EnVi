// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

import Foundation

/// Có sao lưu trọn được Clipboard trước khi mượn nó để dán chữ sang máy từ xa hay không.
///
/// Trước 02/01/2027 mục nào quá trần thì bị bỏ qua, rồi Clipboard bị xóa và chỉ trả lại phần đã chụp:
/// người dùng đang chép ảnh hay tệp lớn là mất. Nay không chụp trọn được thì không đụng tới Clipboard.
enum ClipboardBackup {
    static let maxItemBytes = 4 * 1024 * 1024
    static let maxTotalBytes = 8 * 1024 * 1024

    /// `itemBytes` là `nil` khi không đọc được dữ liệu của kiểu đó; `usedBytes` là phần đã chụp trước nó.
    static func fits(itemBytes: Int?, usedBytes: Int) -> Bool {
        guard let size = itemBytes else { return false }
        return size <= maxItemBytes && usedBytes + size <= maxTotalBytes
    }

    /// Mỗi mục Clipboard là danh sách cỡ dữ liệu theo từng kiểu.
    static func canBackUpFully(_ items: [[Int?]]) -> Bool {
        var used = 0
        for size in items.joined() {
            guard fits(itemBytes: size, usedBytes: used) else { return false }
            used += size ?? 0
        }
        return true
    }
}
