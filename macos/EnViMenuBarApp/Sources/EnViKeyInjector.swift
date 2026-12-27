// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Chèn phím Unicode qua CGEvent, ánh xạ fallback ASCII và dán Clipboard tạm cho Remote Desktop trên macOS.

import ApplicationServices
import Carbon
import Cocoa

extension EnViMenuBarAppDelegate {
    /// Ánh xạ mã phím ảo `kVK_ANSI_*` của macOS sang ký tự ASCII khi ứng dụng điều khiển từ xa
    /// (Chrome Remote Desktop / RustDesk / AnyDesk / VNC) phát sự kiện `CGEvent` không kèm `unicodeString`.
    static func fallbackAsciiScalar(keyCode: UInt16, upper: Bool) -> UInt32 {
        let lower: UInt32? = switch keyCode {
        case 0x00: 97  // a
        case 0x0B: 98  // b
        case 0x08: 99  // c
        case 0x02: 100 // d
        case 0x0E: 101 // e
        case 0x03: 102 // f
        case 0x05: 103 // g
        case 0x04: 104 // h
        case 0x22: 105 // i
        case 0x26: 106 // j
        case 0x28: 107 // k
        case 0x25: 108 // l
        case 0x2E: 109 // m
        case 0x2D: 110 // n
        case 0x1F: 111 // o
        case 0x23: 112 // p
        case 0x0C: 113 // q
        case 0x0F: 114 // r
        case 0x01: 115 // s
        case 0x11: 116 // t
        case 0x20: 117 // u
        case 0x09: 118 // v
        case 0x0D: 119 // w
        case 0x07: 120 // x
        case 0x10: 121 // y
        case 0x06: 122 // z
        case 0x12: 49  // 1
        case 0x13: 50  // 2
        case 0x14: 51  // 3
        case 0x15: 52  // 4
        case 0x17: 53  // 5
        case 0x16: 54  // 6
        case 0x1A: 55  // 7
        case 0x1C: 56  // 8
        case 0x19: 57  // 9
        case 0x1D: 48  // 0
        case 0x21: 91  // [
        case 0x1E: 93  // ]
        default: nil
        }
        guard let ch = lower else { return 0 }
        return (upper && ch >= 97 && ch <= 122) ? (ch - 32) : ch
    }

    func injectBackspacesAndText(proxy: CGEventTapProxy, backspaces: Int, text: String, isLowPower: Bool, clearingSuggestion: Bool = false) {
        // Use persistent `.privateState` source and printable non-letter keyCode `0x2A` (`kVK_ANSI_Backslash`):
        // - `0xFE` is out-of-range and dropped by WindowServer/Chromium.
        // - `0x00` (`kVK_ANSI_A`) collides during fast `a`->`f`/`r`/`s` rollover (`chào`, `vào`, `cả`, `các`).
        // - `0x2A` is a valid printable ANSI keycode that never collides with any `a-z` key.
        // Không chèn độ trễ: đo 25/12/2026, Claude Code 2.1.358 nhận đúng khi xóa và chữ đến cùng một lượt.
        let src = self.eventSource ?? CGEventSource(stateID: .privateState)
        for step in SuggestionPolicy.erase(Int(backspaces), clearingSuggestion: clearingSuggestion) {
            var vk: CGKeyCode = 0x33
            var units: [UniChar] = []
            if case .text(let text) = step {
                vk = 0x2A
                units = Array(text.utf16)
            }
            if let down = CGEvent(keyboardEventSource: src, virtualKey: vk, keyDown: true),
               let up = CGEvent(keyboardEventSource: src, virtualKey: vk, keyDown: false) {
                for item in [down, up] {
                    item.flags = []
                    item.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                    if !units.isEmpty {
                        item.keyboardSetUnicodeString(stringLength: units.count, unicodeString: &units)
                    }
                    item.tapPostEvent(proxy)
                }
            }
        }
        // Mỗi sự kiện chỉ mang một chữ. Gói nhiều chữ thì Chromium báo phím 229 và khung dòng lệnh trong
        // các IDE đọc lại ô nhập bằng hẹn giờ: máy bận là gửi trùng ("winấnanxasuanxasu", 25/12).
        _ = isLowPower
        for units in InjectedText.events(text) {
            let isNewline = units == [0x0A]
            let isSpace = units == [0x20]
            var units = units
            for isDown in [true, false] {
                let vk: CGKeyCode = isNewline ? 0x24 : (isSpace ? 0x31 : 0x2A)
                guard let item = CGEvent(keyboardEventSource: src, virtualKey: vk, keyDown: isDown)
                else { continue }
                // Shift+Return: trong khung chat, Return trần sẽ gửi đi tin nhắn đang soạn dở.
                item.flags = isNewline ? .maskShift : []
                item.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                if !isNewline && !isSpace {
                    item.keyboardSetUnicodeString(stringLength: units.count, unicodeString: &units)
                }
                item.tapPostEvent(proxy)
            }
        }
    }

    /// Dán từ có dấu sang cửa sổ Remote Desktop (Chrome Remote Desktop / RustDesk / AnyDesk / TeamViewer)
    /// khi máy bị điều khiển không có bộ gõ và người dùng bật chế độ `Gõ trực tiếp`:
    /// lưu tạm Clipboard gốc (đa định dạng), gắn cờ ẩn khỏi lịch sử (`TransientType`), gửi Ctrl+V, rồi khôi phục.
    func commitRemoteTextViaTransientClipboard(_ text: String) {
        let pb = NSPasteboard.general
        if remoteClipBackup == nil {
            // Bảo toàn định dạng gốc (ảnh, file, RTF/HTML, chữ) với trần 4 MiB/kiểu & 8 MiB tổng
            // (đồng bộ bản Windows) để không khựng khi Clipboard đang giữ ảnh/tệp lớn.
            let maxItemBytes = 4 * 1024 * 1024
            let maxTotalBytes = 8 * 1024 * 1024
            var totalBytes = 0
            var snapshot: [[NSPasteboard.PasteboardType: Data]] = []
            for item in (pb.pasteboardItems ?? []) {
                var map: [NSPasteboard.PasteboardType: Data] = [:]
                for t in item.types {
                    guard totalBytes < maxTotalBytes else { break }
                    if let d = item.data(forType: t), d.count <= maxItemBytes, totalBytes + d.count <= maxTotalBytes {
                        map[t] = d
                        totalBytes += d.count
                    }
                }
                if !map.isEmpty { snapshot.append(map) }
            }
            remoteClipBackup = snapshot
        }
        remoteClipGen &+= 1
        let gen = remoteClipGen
        pb.clearContents()
        pb.setData(Data(), forType: NSPasteboard.PasteboardType("org.nspasteboard.TransientType"))
        pb.setString(text, forType: .string)
        remoteClipExpectedChange = pb.changeCount

        let src = self.eventSource ?? CGEventSource(stateID: .privateState)
        // Gửi Control+V (kVK_ANSI_V = 0x09) để dán vào máy Windows/Linux đang bị điều khiển.
        let pasteDelay: TimeInterval = 0.025
        DispatchQueue.main.asyncAfter(deadline: .now() + pasteDelay) {
            if let down = CGEvent(keyboardEventSource: src, virtualKey: 0x09, keyDown: true),
               let up = CGEvent(keyboardEventSource: src, virtualKey: 0x09, keyDown: false) {
                down.flags = .maskControl
                up.flags = .maskControl
                down.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                up.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                down.post(tap: .cgAnnotatedSessionEventTap)
                up.post(tap: .cgAnnotatedSessionEventTap)
            }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.18) { [weak self] in
            guard let self = self, self.remoteClipGen == gen else { return }
            let backup = self.remoteClipBackup
            self.remoteClipBackup = nil
            // Chỉ khôi phục nếu người dùng chưa tự Copy nội dung mới trong lúc chờ.
            guard NSPasteboard.general.changeCount == self.remoteClipExpectedChange else { return }
            NSPasteboard.general.clearContents()
            if let backup, !backup.isEmpty {
                let items: [NSPasteboardItem] = backup.map { dict in
                    let it = NSPasteboardItem()
                    for (t, d) in dict {
                        it.setData(d, forType: t)
                    }
                    return it
                }
                NSPasteboard.general.writeObjects(items)
            }
        }
    }

    static let nativeRemoteKeywords: [String] = [
        "rustdesk", "anydesk", "teamviewer", "com.microsoft.rdc", "vnc", "parsec", "splashtop",
        "nomachine", "moonlight", "screensharing", "todesk", "sunlogin", "utm",
        "vmware", "parallels", "virtualbox", "ultraviewer", "deskin", "citrix",
        "jumpdesktop", "royaltsx",
    ]
}
