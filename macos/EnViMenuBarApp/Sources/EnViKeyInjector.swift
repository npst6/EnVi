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
    /// xếp hàng tuần tự (FIFO), lưu tạm Clipboard gốc (trần 4/8 MiB), gửi tổ hợp phím vật lý `kVK_Control (0x3B)` + `V`,
    /// sau đó gửi tiếp Enter/Tab/`{cursor}` theo đúng thứ tự, rồi khôi phục Clipboard.
    func commitRemoteTextViaTransientClipboard(_ text: String, trailingKey: CGKeyCode? = nil, cursorLeft: Int = 0) {
        if trailingKey == nil, cursorLeft == 0, let last = remotePasteQueue.last,
           last.trailingKey == nil, last.cursorLeft == 0 {
            remotePasteQueue[remotePasteQueue.count - 1].text += text
        } else {
            remotePasteQueue.append((text: text, trailingKey: trailingKey, cursorLeft: cursorLeft))
        }
        if !remotePasteBusy {
            drainRemotePasteQueue()
        }
    }

    private func drainRemotePasteQueue() {
        guard !remotePasteQueue.isEmpty else {
            remotePasteBusy = false
            let gen = remoteClipGen
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.22) { [weak self] in
                guard let self = self, self.remoteClipGen == gen, !self.remotePasteBusy else { return }
                let backup = self.remoteClipBackup
                self.remoteClipBackup = nil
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
            return
        }
        remotePasteBusy = true
        let item = remotePasteQueue.removeFirst()
        let pb = NSPasteboard.general
        if remoteClipBackup == nil {
            // Bảo toàn định dạng gốc (ảnh, file, RTF/HTML, chữ) với trần 4 MiB/kiểu & 8 MiB tổng
            // (đồng bộ bản Windows) để không khựng khi Clipboard đang giữ ảnh/tệp lớn.
            let maxItemBytes = 4 * 1024 * 1024
            let maxTotalBytes = 8 * 1024 * 1024
            var totalBytes = 0
            var snapshot: [[NSPasteboard.PasteboardType: Data]] = []
            for pbItem in (pb.pasteboardItems ?? []) {
                var map: [NSPasteboard.PasteboardType: Data] = [:]
                for t in pbItem.types {
                    guard totalBytes < maxTotalBytes else { break }
                    if let d = pbItem.data(forType: t), d.count <= maxItemBytes, totalBytes + d.count <= maxTotalBytes {
                        map[t] = d
                        totalBytes += d.count
                    }
                }
                if !map.isEmpty { snapshot.append(map) }
            }
            remoteClipBackup = snapshot
        }
        remoteClipGen &+= 1
        pb.clearContents()
        pb.setData(Data(), forType: NSPasteboard.PasteboardType("org.nspasteboard.TransientType"))
        pb.setString(item.text, forType: .string)
        remoteClipExpectedChange = pb.changeCount

        let src = self.eventSource ?? CGEventSource(stateID: .privateState)
        // Gửi phím vật lý Control (0x3B) + V (0x09) để Chrome Remote Desktop / HID chuyển tiếp chính xác.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.045) { [weak self] in
            if let ctrlDn = CGEvent(keyboardEventSource: src, virtualKey: 0x3B, keyDown: true),
               let vDn = CGEvent(keyboardEventSource: src, virtualKey: 0x09, keyDown: true),
               let vUp = CGEvent(keyboardEventSource: src, virtualKey: 0x09, keyDown: false),
               let ctrlUp = CGEvent(keyboardEventSource: src, virtualKey: 0x3B, keyDown: false) {
                ctrlDn.flags = .maskControl
                vDn.flags = .maskControl
                vUp.flags = .maskControl
                for ev in [ctrlDn, vDn, vUp, ctrlUp] {
                    ev.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                    ev.post(tap: .cgAnnotatedSessionEventTap)
                }
            }
            let followDelay: TimeInterval = (item.trailingKey != nil || item.cursorLeft > 0) ? 0.025 : 0.015
            DispatchQueue.main.asyncAfter(deadline: .now() + followDelay) { [weak self] in
                if let tk = item.trailingKey,
                   let dn = CGEvent(keyboardEventSource: src, virtualKey: tk, keyDown: true),
                   let up = CGEvent(keyboardEventSource: src, virtualKey: tk, keyDown: false) {
                    dn.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                    up.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                    dn.post(tap: .cgAnnotatedSessionEventTap)
                    up.post(tap: .cgAnnotatedSessionEventTap)
                }
                if item.cursorLeft > 0 {
                    for _ in 0..<min(item.cursorLeft, 64) {
                        if let dn = CGEvent(keyboardEventSource: src, virtualKey: 0x7B, keyDown: true),
                           let up = CGEvent(keyboardEventSource: src, virtualKey: 0x7B, keyDown: false) {
                            dn.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                            up.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
                            dn.post(tap: .cgAnnotatedSessionEventTap)
                            up.post(tap: .cgAnnotatedSessionEventTap)
                        }
                    }
                }
                self?.drainRemotePasteQueue()
            }
        }
    }

    static let nativeRemoteKeywords: [String] = [
        "rustdesk", "anydesk", "teamviewer", "com.microsoft.rdc", "windowsapp", "vnc", "parsec",
        "splashtop", "nomachine", "moonlight", "screensharing", "todesk", "sunlogin", "utm",
        "vmware", "parallels", "virtualbox", "ultraviewer", "deskin", "citrix", "jumpdesktop",
        "royaltsx", "anyviewer", "supremo", "dwservice", "screenconnect", "connectwise",
        "zohoassist", "logmein", "gotomypc", "beyondtrust", "edovia", "teradici", "hpanyware",
    ]
}
