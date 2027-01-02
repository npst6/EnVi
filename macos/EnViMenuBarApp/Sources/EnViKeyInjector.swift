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

    func injectBackspacesAndText(proxy: CGEventTapProxy, backspaces: Int, text: String, clearingSuggestion: Bool = false) {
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
    /// Clipboard không sao lưu trọn được thì không mượn nó: gõ thẳng chữ sang (xem `ClipboardBackup`).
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
        let src = self.eventSource ?? CGEventSource(stateID: .privateState)
        if remoteClipBackup == nil {
            // Bảo toàn định dạng gốc (ảnh, file, RTF/HTML, chữ) với trần 4 MiB/kiểu & 8 MiB tổng
            // (`ClipboardBackup.maxTotalBytes`, đồng bộ bản Windows). Vượt trần thì KHÔNG dán: xóa Clipboard
            // rồi chỉ trả lại một phần là làm mất ảnh / tệp người dùng đang chép (02/01/2027).
            guard pb.changeCount != remoteClipUnsafeChange, let snapshot = Self.fullSnapshot(of: pb) else {
                if pb.changeCount != remoteClipUnsafeChange {
                    remoteClipUnsafeChange = pb.changeCount
                    logEvent("khong-dan-vi-clipboard-lon")
                }
                typeRemoteItemDirectly(item, source: src)
                return
            }
            remoteClipBackup = snapshot
        }
        remoteClipGen &+= 1
        pb.clearContents()
        pb.setData(Data(), forType: NSPasteboard.PasteboardType("org.nspasteboard.TransientType"))
        pb.setString(item.text, forType: .string)
        remoteClipExpectedChange = pb.changeCount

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
                Self.postRemoteFollowUp(item.trailingKey, cursorLeft: item.cursorLeft, source: src)
                self?.drainRemotePasteQueue()
            }
        }
    }

    /// Chụp toàn bộ Clipboard; `nil` nếu có phần không đọc được hoặc vượt trần. Dừng đọc ngay ở phần đầu tiên
    /// không vừa để không kéo cả khối ảnh lớn vào RAM.
    private static func fullSnapshot(of pasteboard: NSPasteboard) -> [[NSPasteboard.PasteboardType: Data]]? {
        var usedBytes = 0
        var snapshot: [[NSPasteboard.PasteboardType: Data]] = []
        for pbItem in pasteboard.pasteboardItems ?? [] {
            var map: [NSPasteboard.PasteboardType: Data] = [:]
            for type in pbItem.types {
                let data = pbItem.data(forType: type)
                guard let data, ClipboardBackup.fits(itemBytes: data.count, usedBytes: usedBytes) else { return nil }
                map[type] = data
                usedBytes += data.count
            }
            if !map.isEmpty { snapshot.append(map) }
        }
        return snapshot
    }

    private static func postKey(_ key: CGKeyCode, source: CGEventSource?, unicode: [UniChar] = [], flags: CGEventFlags? = nil) {
        var units = unicode
        for isDown in [true, false] {
            guard let event = CGEvent(keyboardEventSource: source, virtualKey: key, keyDown: isDown) else { continue }
            if let flags { event.flags = flags }
            event.setIntegerValueField(.eventSourceUserData, value: ENVI_SYNTHETIC_TAG)
            if !units.isEmpty { event.keyboardSetUnicodeString(stringLength: units.count, unicodeString: &units) }
            event.post(tap: .cgAnnotatedSessionEventTap)
        }
    }

    /// Enter / Tab đi sau chữ và các phím mũi tên trái đưa con trỏ về chỗ `{cursor}`.
    private static func postRemoteFollowUp(_ trailingKey: CGKeyCode?, cursorLeft: Int, source: CGEventSource?) {
        if let trailingKey { postKey(trailingKey, source: source) }
        for _ in 0..<min(max(cursorLeft, 0), 64) { postKey(0x7B, source: source) }
    }

    /// Đường dự phòng khi không được mượn Clipboard: gửi từng chữ như lúc gõ ở máy này. Công cụ từ xa nào
    /// không chuyển được ký tự Unicode thì chữ có dấu có thể sai, nhưng Clipboard của người dùng còn nguyên.
    /// UNVERIFIED_ON_HOST: chưa thử với phiên điều khiển từ xa thật.
    private func typeRemoteItemDirectly(
        _ item: (text: String, trailingKey: CGKeyCode?, cursorLeft: Int), source: CGEventSource?
    ) {
        for units in InjectedText.events(item.text) {
            if units == [0x0A] {
                // Shift+Return: trong khung chat, Return trần sẽ gửi đi tin nhắn đang soạn dở.
                Self.postKey(0x24, source: source, flags: .maskShift)
            } else if units == [0x20] {
                Self.postKey(0x31, source: source, flags: [])
            } else {
                Self.postKey(0x2A, source: source, unicode: units, flags: [])
            }
        }
        Self.postRemoteFollowUp(item.trailingKey, cursorLeft: item.cursorLeft, source: source)
        // Nhường một nhịp để hàng chờ dài không giữ luồng chính liền một mạch.
        DispatchQueue.main.async { [weak self] in self?.drainRemotePasteQueue() }
    }

    static let nativeRemoteKeywords: [String] = [
        "rustdesk", "anydesk", "teamviewer", "com.microsoft.rdc", "windowsapp", "vnc", "parsec",
        "splashtop", "nomachine", "moonlight", "screensharing", "todesk", "sunlogin", "utm",
        "vmware", "parallels", "virtualbox", "ultraviewer", "deskin", "citrix", "jumpdesktop",
        "royaltsx", "anyviewer", "supremo", "dwservice", "screenconnect", "connectwise",
        "zohoassist", "logmein", "gotomypc", "beyondtrust", "edovia", "teradici", "hpanyware",
    ]
}
