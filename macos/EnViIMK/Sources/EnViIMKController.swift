// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Đường gõ thứ hai qua InputMethodKit (IMK), dùng preedit gốc (`setMarkedText`).
//
// Tình trạng thật (rà soát 02/01/2027): THỬ NGHIỆM, CHƯA PHÁT HÀNH. CI chỉ dựng được gói; chưa ai cài và gõ
// thử trên máy thật (UNVERIFIED_ON_HOST). Dòng chú thích cũ nói "vẫn gõ được khi app khác giữ khóa Secure
// Event Input" là sai: bộ lõi hỏi cờ toàn cục `IsSecureEventInputEnabled` ở mọi phím
// (`crates/adapter-mac/src/imk_controller.rs`, `handle_key`) và cho phím đi thẳng khi cờ bật, kể cả khi
// ô đang gõ không phải ô mật khẩu. Muốn IMK gõ được lúc đó phải đổi cách bộ lõi nhận biết ô mật khẩu
// (theo ô nhập của chính client) và thử trên máy thật trước đã.

import Cocoa
import InputMethodKit

@objc(EnViIMKController)
final class EnViIMKController: IMKInputController {
    private var handle: OpaquePointer?
    private var currentMarkedText: String = ""
    private var lastBundleId: String = ""

    override init!(server: IMKServer!, delegate: Any!, client inputClient: Any!) {
        super.init(server: server, delegate: delegate, client: inputClient)
        var method: UInt8 = 0
        var modernTone: UInt8 = 1
        var smartRestore: UInt8 = 1
        var autoCorrect: UInt8 = 1
        var wStandalone: UInt8 = 1
        var autoCap: UInt8 = 0
        var quickType: UInt8 = 0
        var escRaw: UInt8 = 0
        let cfgURL = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/EV/config.json")
        if let data = try? Data(contentsOf: cfgURL),
           let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {
            if let m = obj["method"] as? Int { method = UInt8(clamping: m) }
            if let v = obj["modernTone"] as? Bool { modernTone = v ? 1 : 0 }
            if let v = obj["smartRestore"] as? Bool { smartRestore = v ? 1 : 0 }
            if let v = obj["autoCorrect"] as? Bool { autoCorrect = v ? 1 : 0 }
            if let v = obj["wStandaloneUHorn"] as? Bool { wStandalone = v ? 1 : 0 }
            if let v = obj["autoCapitalize"] as? Bool { autoCap = v ? 1 : 0 }
            if let v = obj["quickTyping"] as? Bool { quickType = v ? 1 : 0 }
            if let v = obj["escRestoreRaw"] as? Bool { escRaw = v ? 1 : 0 }
        }
        if let h = envi_mac_new(method, modernTone) {
            // Chế độ IMK dùng preedit gốc, không xóa/gõ lại bằng Backspace.
            envi_mac_set_legacy_mode(h, 0)
            envi_mac_set_smart_restore(h, smartRestore)
            envi_mac_set_auto_correct(h, autoCorrect)
            envi_mac_set_w_standalone_u_horn(h, wStandalone)
            envi_mac_set_auto_capitalize(h, autoCap)
            envi_mac_set_quick_typing(h, quickType)
            envi_mac_set_esc_restore_raw(h, escRaw)
            self.handle = h
        }
    }

    deinit {
        if let h = handle {
            envi_mac_free(h)
        }
    }

    override func activateServer(_ sender: Any!) {
        super.activateServer(sender)
        guard let h = handle, let client = sender as? IMKTextInput else { return }
        let bundleId = client.bundleIdentifier() ?? ""
        lastBundleId = bundleId
        bundleId.withCString { bid in
            "IMKTextInput".withCString { cls in
                _ = envi_mac_focus_changed(h, bid, cls)
            }
        }
    }

    override func deactivateServer(_ sender: Any!) {
        commitComposition(sender)
        super.deactivateServer(sender)
    }

    override func commitComposition(_ sender: Any!) {
        guard let client = sender as? IMKTextInput else { return }
        let notFound = NSRange(location: NSNotFound, length: NSNotFound)
        if !currentMarkedText.isEmpty {
            let committed = currentMarkedText
            currentMarkedText = ""
            client.insertText(committed, replacementRange: notFound)
        } else {
            client.setMarkedText("", selectionRange: NSRange(location: 0, length: 0), replacementRange: notFound)
        }
        if let h = handle {
            lastBundleId.withCString { bid in
                "IMKTextInput".withCString { cls in
                    _ = envi_mac_focus_changed(h, bid, cls)
                }
            }
        }
    }

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let event = event, event.type == .keyDown,
              let h = handle,
              let client = sender as? IMKTextInput else {
            return false
        }
        let scalar: UInt32 = event.characters?.unicodeScalars.first?.value ?? 0
        let tsMs = UInt64(event.timestamp * 1000.0)
        let res = envi_mac_handle_key(
            h,
            event.keyCode,
            UInt64(event.modifierFlags.rawValue),
            scalar,
            tsMs,
            0,
            0
        )
        defer {
            if let ptr = res.text_utf8 {
                envi_mac_free_string(ptr)
            }
        }

        let text = res.text_utf8.map { String(cString: $0) } ?? ""
        let notFound = NSRange(location: NSNotFound, length: NSNotFound)
        switch res.kind {
        case ENVI_MAC_PASS_THROUGH, ENVI_MAC_YIELD_TO_APP:
            if !currentMarkedText.isEmpty {
                commitComposition(sender)
            }
            return false
        case ENVI_MAC_HANDLED_NO_OP:
            return true
        case ENVI_MAC_SET_MARKED_TEXT:
            currentMarkedText = text
            let attrs: [NSAttributedString.Key: Any] = [
                .underlineStyle: NSUnderlineStyle.single.rawValue,
            ]
            let marked = NSAttributedString(string: text, attributes: attrs)
            let len = (text as NSString).length
            client.setMarkedText(marked, selectionRange: NSRange(location: len, length: 0), replacementRange: notFound)
            return true
        case ENVI_MAC_INSERT_TEXT:
            currentMarkedText = ""
            client.insertText(text, replacementRange: notFound)
            // Cho Enter (36/76) và Tab (48) đi tiếp tới ứng dụng sau khi chốt từ.
            if event.keyCode == 36 || event.keyCode == 76 || event.keyCode == 48 {
                return false
            }
            return true
        case ENVI_MAC_UNMARK_TEXT:
            if !currentMarkedText.isEmpty {
                let committed = currentMarkedText
                currentMarkedText = ""
                client.insertText(committed, replacementRange: notFound)
            } else {
                client.setMarkedText("", selectionRange: NSRange(location: 0, length: 0), replacementRange: notFound)
            }
            return false
        default:
            return false
        }
    }
}
