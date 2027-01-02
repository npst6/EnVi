// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Dựng cửa sổ Cài đặt ở mọi tổ hợp Việt / Anh, Sáng / Tối và soát lỗi hiển thị.
// Thêm một thư mục làm tham số thì chụp ảnh từng trang vào đó.

import Cocoa

@main
enum Runner {
    static var failures: Set<String> = []

    static func state(_ lang: String, _ mode: UInt8) -> EnViPrefsState {
        EnViPrefsState(
            enabled: true, launchAtLogin: true, method: 0, modernTone: true, outputCharset: 0, smartRestore: true, autoCorrect: true,
            autoCapitalize: false, quickTyping: false, escRestoreRaw: false, macroInEnglish: false, toggleSound: false,
            wStandaloneUHorn: true, quitRivals: true, macroEnabled: true, badgeStyle: 0, remoteMode: 0,
            autoUpdate: true, toggleHotkey: "ctrl+shift", uiLanguage: lang, appearanceMode: mode,
            macros: ["hn": "Ha Noi", "kg": "Dear"], bypassApps: ["com.apple.Terminal"]
        )
    }

    /// Mọi chữ đang hiện, đọc qua cây trợ năng của chính cửa sổ (trình đọc màn hình cũng thấy đúng như vậy).
    static func labels(_ element: Any, depth: Int = 0) -> [String] {
        guard depth < 60, let node = element as? NSAccessibilityProtocol else { return [] }
        let own = [node.accessibilityLabel(), node.accessibilityTitle(), node.accessibilityValue() as? String].compactMap { $0 }
        return own + (node.accessibilityChildren() ?? []).flatMap { labels($0, depth: depth + 1) }
    }

    /// Tên ngôn ngữ và ví dụ gõ dấu thì bản tiếng Anh cũng phải có dấu.
    static func withoutSamples(_ text: String) -> String {
        ["Tiếng Việt", "Việt Nam", "việt", "hoà", "thuý", "hòa", "thúy", " â", " ư", "tư"]
            .reduce(text) { $0.replacingOccurrences(of: $1, with: "") }
    }

    static func hasVietnamese(_ text: String) -> Bool {
        text.lowercased().unicodeScalars.contains { ("\u{1EA0}"..."\u{1EF9}").contains($0) || "ăâđêôơưàáãèéìíòóõùúý".unicodeScalars.contains($0) }
    }

    static func main() {
        _ = NSApplication.shared
        NSApp.setActivationPolicy(.accessory)
        let shots = CommandLine.arguments.dropFirst().first
        NSApp.applicationIconImage = NSImage(contentsOfFile: "macos/EnViMenuBarApp/Assets/AppIcon-1024.png")
        for lang in ["vi", "en"] {
            for mode in [UInt8(1), 2] {
                let name = "\(lang)-\(mode == 1 ? "sang" : "toi")"
                let controller = EnViPreferencesWindowController(state: state(lang, mode), onApply: { _ in
                    failures.insert("\(name): mở cửa sổ mà cài đặt tự đổi")
                })
                guard let window = controller.window else { continue }
                window.orderBack(nil)
                window.layoutIfNeeded()
                for tab in 1...SettingsPage.allCases.count {
                    if let key = NSEvent.keyEvent(
                        with: .keyDown, location: .zero, modifierFlags: .command, timestamp: 0,
                        windowNumber: window.windowNumber, context: nil, characters: "\(tab)",
                        charactersIgnoringModifiers: "\(tab)", isARepeat: false, keyCode: 0
                    ) { _ = window.performKeyEquivalent(with: key) }
                    RunLoop.current.run(until: Date().addingTimeInterval(shots == nil ? 0.15 : 0.6))
                    let expected = SettingsPage.allCases[tab - 1].title(SettingsModel(state: state(lang, mode)))
                    // Máy CI chậm (26/12): trang chưa vẽ xong sau nhịp chờ đầu nên chỉ thấy 2 nhãn.
                    var texts = labels(window)
                    let deadline = Date().addingTimeInterval(3)
                    while !texts.contains(where: { $0.contains(expected) }), Date() < deadline {
                        RunLoop.current.run(until: Date().addingTimeInterval(0.05))
                        texts = labels(window)
                    }
                    if !texts.contains(where: { $0.contains(expected) }) {
                        failures.insert("\(name) trang \(tab): không thấy '\(expected)' trong \(texts.count) nhãn")
                    }
                    if lang == "en" {
                        for text in texts where hasVietnamese(withoutSamples(text)) {
                            failures.insert("\(name) trang \(tab): còn tiếng Việt '\(text)'")
                        }
                    }
                    if let shots { save(window, "\(shots)/\(name)-\(tab).png") }
                }
                window.close()
            }
        }
        let macros = ["vn": "Việt Nam", "url": "https://vidu.test"]
        if SettingsModel.parseMacros("# ghi chú\n" + SettingsModel.formatMacros(macros)) != macros {
            failures.insert("xuất rồi nhập lại gõ tắt bị khác")
        }
        // 02/01/2027: tệp nhập có từ tắt sai dạng thì phải loại ra và kể tên, không nhận rồi gõ không ra.
        let mixed = SettingsModel.splitImported([
            "vn": "Việt Nam", "địa-chỉ": "12 Phố Thử", "a.b": "x", String(repeating: "k", count: 33): "dài", "HN2": "Hà Nội",
        ])
        if mixed.accepted != ["vn": "Việt Nam", "HN2": "Hà Nội"] { failures.insert("nhập gõ tắt: nhận sai \(mixed.accepted.keys.sorted())") }
        if mixed.rejected != ["a.b", String(repeating: "k", count: 33), "địa-chỉ"] { failures.insert("nhập gõ tắt: loại sai \(mixed.rejected)") }
        if SettingsModel.shortList(["a", "b", "c"], limit: 2) != "a, b… (+1)" || SettingsModel.shortList(["a"]) != "a" {
            failures.insert("danh sách rút gọn sai")
        }
        // 02/01/2027: chấm trạng thái phải theo tình trạng thật của bộ bắt phím.
        let statuses: [(Bool, Bool, Bool, Bool, EngineStatus)] = [
            (true, true, true, false, .active), (false, true, true, false, .needsAccessibility),
            (true, false, false, false, .notCapturing), (true, true, false, false, .notCapturing),
            (true, true, true, true, .keyboardHeld), (false, false, false, true, .needsAccessibility),
        ]
        for (trusted, installed, enabled, held, want) in statuses
        where EngineStatus.from(isTrusted: trusted, isTapInstalled: installed, isTapEnabled: enabled, isKeyboardHeld: held) != want {
            failures.insert("trạng thái bộ bắt phím sai: \(trusted) \(installed) \(enabled) \(held) phải là \(want)")
        }
        // Cây trợ năng của SwiftUI chỉ dựng khi có trình đọc màn hình, nên kiểm qua trạng thái của cửa sổ và
        // chữ của từng trạng thái; thêm thư mục ảnh thì chụp lại để xem tận mắt.
        for status in [EngineStatus.active, .needsAccessibility, .notCapturing, .keyboardHeld] {
            let english = status.label { _, en in en }
            if english.isEmpty || hasVietnamese(english) { failures.insert("trạng thái \(status): bản tiếng Anh sai '\(english)'") }
            if !hasVietnamese(status.label { vi, _ in vi }) { failures.insert("trạng thái \(status): thiếu bản tiếng Việt") }
        }
        for (status, lang) in [(EngineStatus.keyboardHeld, "en"), (.notCapturing, "vi")] {
            let controller = EnViPreferencesWindowController(state: state(lang, 1), onApply: { _ in })
            controller.setEngineStatus(status)
            if controller.engineStatus != status { failures.insert("cửa sổ không nhận trạng thái \(status)") }
            guard let shots, let window = controller.window else { continue }
            window.orderBack(nil)
            window.layoutIfNeeded()
            RunLoop.current.run(until: Date().addingTimeInterval(0.6))
            save(window, "\(shots)/trang-thai-\(lang).png")
            window.close()
        }
        failures.sorted().forEach { print("FAIL \($0)") }
        if !failures.isEmpty { exit(1) }
        print("SETTINGS_OK")
    }

    /// Chụp đúng thứ màn hình đang hiện, có cả kính. macOS cho app chụp cửa sổ của chính nó mà không cần quyền.
    static func save(_ window: NSWindow, _ path: String) {
        typealias Capture = @convention(c) (CGRect, UInt32, UInt32, UInt32) -> Unmanaged<CGImage>?
        guard let symbol = dlsym(dlopen(nil, RTLD_NOW), "CGWindowListCreateImage") else { return }
        let capture = unsafeBitCast(symbol, to: Capture.self)
        guard let image = capture(.null, 8, UInt32(window.windowNumber), 1)?.takeRetainedValue() else { return }
        try? NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: path))
    }
}
