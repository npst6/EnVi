// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Năm trang của cửa sổ Cài đặt.

import SwiftUI

enum SettingsPage: Int, CaseIterable, Identifiable {
    case typing, shortcuts, apps, system, about

    var id: Int { rawValue }

    var symbol: String {
        switch self {
        case .typing: "keyboard.fill"
        case .shortcuts: "text.badge.plus"
        case .apps: "square.grid.2x2.fill"
        case .system: "gearshape.fill"
        case .about: "info.circle.fill"
        }
    }

    var color: Color {
        switch self {
        case .typing: .blue
        case .shortcuts: .indigo
        case .apps: .green
        case .system: .gray
        case .about: .teal
        }
    }

    func title(_ model: SettingsModel) -> String {
        switch self {
        case .typing: model.L("Gõ phím", "Typing")
        case .shortcuts: model.L("Gõ tắt", "Shortcuts")
        case .apps: model.L("Ứng dụng", "Apps")
        case .system: model.L("Hệ thống", "System")
        case .about: model.L("Thông tin", "About")
        }
    }
}

struct SettingsRoot: View {
    @ObservedObject var model: SettingsModel
    @Environment(\.colorScheme) private var colorScheme

    private var accentColor: Color {
        colorScheme == .dark
            ? Color(red: 0x3B / 255.0, green: 0x82 / 255.0, blue: 0xF6 / 255.0)
            : Color(red: 0x0A / 255.0, green: 0x66 / 255.0, blue: 0xD6 / 255.0)
    }

    private var sidebarBg: Color {
        colorScheme == .dark
            ? Color(red: 0x25 / 255.0, green: 0x25 / 255.0, blue: 0x27 / 255.0)
            : Color(red: 0xEC / 255.0, green: 0xEC / 255.0, blue: 0xEF / 255.0)
    }

    private var navSelectedFill: Color {
        colorScheme == .dark
            ? Color(red: 0x3A / 255.0, green: 0x3A / 255.0, blue: 0x3E / 255.0)
            : Color.white
    }

    var body: some View {
        HStack(spacing: 0) {
            // Cài đặt v5 — phong cách Apple System Settings / Raycast (700×500): Sidebar 188px cố định + nội dung thoáng rộng.
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: 10) {
                    Image(nsImage: NSApp.applicationIconImage)
                        .resizable()
                        .frame(width: 26, height: 26)
                    VStack(alignment: .leading, spacing: 1) {
                        Text("EnVi")
                            .font(.system(size: 14.5, weight: .semibold))
                        Text("v\(Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "")")
                            .font(.system(size: 11))
                            .foregroundStyle(.secondary)
                    }
                    Spacer()
                }
                .padding(.horizontal, 16)
                .padding(.top, 16)
                .padding(.bottom, 16)

                VStack(spacing: 3) {
                    ForEach(SettingsPage.allCases) { page in
                        let selected = (model.page ?? .typing) == page
                        Button {
                            model.page = page
                        } label: {
                            HStack(spacing: 10) {
                                SymbolTile(symbol: page.symbol, color: page == .typing ? accentColor : page.color, size: 22)
                                Text(page.title(model))
                                    .font(.system(size: 13, weight: selected ? .semibold : .regular))
                                    .foregroundStyle(selected ? Color.primary : Color.secondary)
                                Spacer()
                            }
                            .padding(.horizontal, 8)
                            .frame(height: 34)
                            .background(
                                RoundedRectangle(cornerRadius: 8, style: .continuous)
                                    .fill(selected ? navSelectedFill : Color.clear)
                            )
                            .overlay(
                                RoundedRectangle(cornerRadius: 8, style: .continuous)
                                    .strokeBorder(selected ? Color.primary.opacity(colorScheme == .dark ? 0.12 : 0.08) : Color.clear, lineWidth: 0.5)
                            )
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(page.title(model))
                    }
                }
                .padding(.horizontal, 10)

                Spacer()

                HStack(spacing: 6) {
                    Circle()
                        .fill(Color.green)
                        .frame(width: 7, height: 7)
                    Text(model.L("Đang hoạt động", "Active"))
                        .font(.system(size: 11.5))
                        .foregroundStyle(.secondary)
                }
                .padding(.horizontal, 18)
                .padding(.bottom, 14)
            }
            .frame(width: 188)
            .frame(maxHeight: .infinity)
            .background(sidebarBg)

            Divider()

            Group {
                switch model.page ?? .typing {
                case .typing: TypingPage(model: model, accent: accentColor)
                case .shortcuts: ShortcutsPage(model: model).formStyle(.grouped)
                case .apps: AppsPage(model: model).formStyle(.grouped)
                case .system: SystemPage(model: model).formStyle(.grouped)
                case .about: AboutPage(model: model).formStyle(.grouped)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .tint(accentColor)
    }
}

/// Ô màu có biểu tượng trắng như Cài đặt hệ thống.
private struct SymbolTile: View {
    let symbol: String
    let color: Color
    let size: CGFloat

    var body: some View {
        Image(systemName: symbol)
            .font(.system(size: size * 0.54, weight: .medium))
            .foregroundStyle(.white)
            .frame(width: size, height: size)
            .background(color.gradient, in: RoundedRectangle(cornerRadius: size * 0.25, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: size * 0.25, style: .continuous)
                    .strokeBorder(.white.opacity(0.24), lineWidth: 0.5)
            )
            .accessibilityHidden(true)
    }
}

/// Công tắc có dòng giải thích bên dưới.
private struct Switch: View {
    let title: String
    let note: String
    @Binding var isOn: Bool

    init(_ title: String, _ note: String, _ isOn: Binding<Bool>) {
        self.title = title
        self.note = note
        _isOn = isOn
    }

    var body: some View {
        Toggle(isOn: $isOn) {
            Text(title)
            Text(note)
        }
    }
}

/// Thẻ nhóm thoáng mắt chuẩn Apple System Settings / Raycast (nền phẳng, không shadow blur nặng GPU).
private struct SettingsCard<Content: View>: View {
    let title: String?
    @ViewBuilder let content: Content
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            if let title {
                Text(title)
                    .font(.system(size: 12.5, weight: .semibold))
                    .foregroundStyle(.secondary)
                    .padding(.leading, 12)
            }
            VStack(spacing: 0) {
                content
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 4)
            .background(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .fill(colorScheme == .dark ? Color(red: 0x2B / 255.0, green: 0x2B / 255.0, blue: 0x2E / 255.0) : Color.white)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .strokeBorder(Color.primary.opacity(colorScheme == .dark ? 0.10 : 0.08), lineWidth: 0.5)
            )
        }
    }
}

/// Dòng công tắc thoáng mắt 1 hoặc 2 dòng.
private struct SettingToggleRow: View {
    let title: String
    var note: String? = nil
    @Binding var isOn: Bool

    var body: some View {
        Toggle(isOn: $isOn) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.system(size: 13))
                if let note {
                    Text(note).font(.system(size: 11)).foregroundStyle(.secondary)
                }
            }
        }
        .toggleStyle(.switch)
        .padding(.vertical, note == nil ? 7 : 8)
    }
}

private struct TypingPage: View {
    @ObservedObject var model: SettingsModel
    let accent: Color
    @State private var sampleText: String = ""

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Text(model.L("Gõ phím", "Typing"))
                    .font(.system(size: 20, weight: .bold))
                    .padding(.leading, 2)

                if !model.isTrusted {
                    HStack(spacing: 8) {
                        Label(model.L("Cần quyền Trợ năng để gõ được", "Accessibility access is needed to type"),
                              systemImage: "exclamationmark.triangle.fill")
                            .font(.system(size: 12.5))
                            .foregroundStyle(.orange)
                        Spacer()
                        Button(model.L("Mở Cài đặt…", "Open Settings…")) { openAccessibility() }
                            .controlSize(.small)
                    }
                    .padding(.horizontal, 14)
                    .padding(.vertical, 10)
                    .background(Color.orange.opacity(0.12), in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                }

                // Thẻ Hero đầu trang: Bật/tắt gõ Việt + ô gõ thử trực tiếp.
                SettingsCard(title: nil) {
                    HStack(spacing: 12) {
                        SymbolTile(symbol: "keyboard.fill", color: accent, size: 36)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(model.L("Gõ tiếng Việt", "Vietnamese Typing")).font(.system(size: 14, weight: .semibold))
                            Text(model.L("Tự nhớ riêng cho từng ứng dụng", "Remembered for each app"))
                                .font(.system(size: 11.5)).foregroundStyle(.secondary)
                        }
                        Spacer()
                        Toggle("", isOn: $model.state.enabled)
                            .labelsHidden()
                            .toggleStyle(.switch)
                    }
                    .padding(.vertical, 8)
                    Divider()
                    TextField(model.L("Gõ vào đây để thử (vd: vieetj → việt)…", "Type here to test (e.g. vieetj → việt)…"), text: $sampleText)
                        .textFieldStyle(.roundedBorder)
                        .padding(.vertical, 8)
                }

                SettingsCard(title: model.L("Cơ bản", "Basics")) {
                    HStack {
                        Text(model.L("Kiểu gõ", "Input Method")).font(.system(size: 13))
                        Spacer()
                        Picker("", selection: $model.state.method) {
                            Text("Telex").tag(UInt8(0))
                            Text("VNI").tag(UInt8(1))
                            Text("VIQR").tag(UInt8(2))
                        }
                        .labelsHidden()
                        .pickerStyle(.segmented)
                        .frame(width: 186)
                    }
                    .padding(.vertical, 7)
                    Divider()
                    HStack {
                        Text(model.L("Phím chuyển Việt – Anh", "Switch Shortcut")).font(.system(size: 13))
                        Spacer()
                        Picker("", selection: $model.state.toggleHotkey) {
                            Text("Control + Shift").tag("ctrl+shift")
                            Text("Option + Shift").tag("opt+shift")
                            Text("Option + Z").tag("opt+z")
                            Text("Control + Option + E").tag("ctrl+opt+e")
                            Text("Control + Shift + E").tag("ctrl+shift+e")
                            Text("Command + Shift + E").tag("cmd+shift+e")
                        }
                        .labelsHidden()
                        .frame(maxWidth: 186)
                    }
                    .padding(.vertical, 7)
                    Divider()
                    HStack {
                        Text(model.L("Bảng mã", "Character Set")).font(.system(size: 13))
                        Spacer()
                        Picker("", selection: $model.state.outputCharset) {
                            Text("Unicode").tag(UInt8(0))
                            Text("TCVN3 (ABC)").tag(UInt8(1))
                            Text("VNI Windows").tag(UInt8(2))
                        }
                        .labelsHidden()
                        .frame(maxWidth: 160)
                    }
                    .padding(.vertical, 7)
                    Divider()
                    SettingToggleRow(title: model.L("Âm báo khi chuyển", "Sound When Switching"), isOn: $model.state.toggleSound)
                }

                SettingsCard(title: model.L("Đặt dấu & Chính tả", "Tones & Spelling")) {
                    SettingToggleRow(
                        title: model.L("Đặt dấu kiểu mới (hoà, thuý)", "Modern Tone Marks (hoà, thuý)"),
                        note: model.L("Tắt để dùng kiểu cũ (hòa, thúy)", "Turn off for classic (hòa, thúy)"),
                        isOn: $model.state.modernTone
                    )
                    Divider()
                    SettingToggleRow(
                        title: model.L("Giữ nguyên từ tiếng Anh", "Keep English Words"),
                        note: model.L("Tự nhận diện từ tiếng Anh và địa chỉ web", "Skips English words and web addresses"),
                        isOn: $model.state.smartRestore
                    )
                    Divider()
                    SettingToggleRow(
                        title: model.L("Tự sửa lỗi gõ nhầm", "Fix Typos"),
                        note: model.L("Sửa đảo phím và nhầm g / gh", "Fixes swapped keys and g / gh mix-ups"),
                        isOn: $model.state.autoCorrect
                    )
                }

                SettingsCard(title: model.L("Tiện ích & Tương thích", "Smart Typing & Compatibility")) {
                    SettingToggleRow(title: model.L("Viết hoa đầu câu", "Capitalize Sentences"), isOn: $model.state.autoCapitalize)
                    Divider()
                    SettingToggleRow(
                        title: model.L("Gõ nhanh phụ âm", "Quick Consonants"),
                        note: "cc → ch, nn → ng, f → ph, j → gi",
                        isOn: $model.state.quickTyping
                    )
                    Divider()
                    SettingToggleRow(
                        title: model.L("Bấm ESC khôi phục chữ gốc", "ESC Restores Raw Text"),
                        note: model.L("Hoàn tác 1 chạm về phím gốc đang gõ", "One-tap undo back to raw ASCII"),
                        isOn: $model.state.escRestoreRaw
                    )
                    Divider()
                    SettingToggleRow(title: model.L("Gõ W đứng riêng → ư", "Standalone W → ư"), isOn: $model.state.wStandaloneUHorn)
                    Divider()
                    SettingToggleRow(title: model.L("Tự tắt bộ gõ khác", "Quit Other IMEs"), isOn: $model.state.quitRivals)
                    Divider()
                    HStack {
                        Text(model.L("Điều khiển từ xa", "Remote Desktop")).font(.system(size: 13))
                        Spacer()
                        Picker("", selection: $model.state.remoteMode) {
                            Text(model.L("Nhường máy xa", "Yield to remote")).tag(UInt8(0))
                            Text(model.L("Gõ trực tiếp", "Direct typing")).tag(UInt8(1))
                        }
                        .labelsHidden()
                        .frame(maxWidth: 160)
                    }
                    .padding(.vertical, 7)
                }
            }
            .padding(.horizontal, 24)
            .padding(.top, 20)
            .padding(.bottom, 22)
        }
        .background(Color(nsColor: .windowBackgroundColor))
    }
}

private func openAccessibility() {
    if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
        NSWorkspace.shared.open(url)
    }
}

/// Nút xóa ở cuối hàng.
private struct RemoveButton: View {
    let label: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Image(systemName: "minus.circle.fill").foregroundStyle(.secondary)
        }
        .buttonStyle(.borderless)
        .help(label)
        .accessibilityLabel(label)
    }
}

private struct ShortcutsPage: View {
    @ObservedObject var model: SettingsModel
    @State private var key = ""
    @State private var text = ""
    @FocusState private var isKeyFocused: Bool

    var body: some View {
        Form {
            Section {
                Switch(
                    model.L("Bật gõ tắt", "Text Shortcuts"),
                    model.L("Gõ từ tắt rồi bấm phím cách", "Type a shortcut, then press Space"), $model.state.macroEnabled
                )
                Switch(
                    model.L("Dùng cả khi gõ tiếng Anh", "Also in English Mode"),
                    model.L("Chỉ thay từ tắt, không đặt dấu", "Expands shortcuts without adding tones"), $model.state.macroInEnglish
                )
                .disabled(!model.state.macroEnabled)
            }
            Section(model.L("Thêm từ mới", "New Shortcut")) {
                TextField(model.L("Từ tắt", "Shortcut"), text: $key, prompt: Text("vn"))
                    .focused($isKeyFocused)
                TextField(model.L("Nội dung", "Replacement"), text: $text, prompt: Text("Việt Nam"))
                    .onSubmit(add)
                HStack {
                    Spacer()
                    Button(model.L("Thêm", "Add"), action: add)
                        .buttonStyle(.borderedProminent)
                        .disabled(cleanKey.isEmpty || cleanText.isEmpty)
                }
            }
            Section {
                if model.state.macros.isEmpty {
                    Text(model.L("Chưa có từ gõ tắt nào", "No shortcuts yet")).foregroundStyle(.secondary)
                }
                ForEach(model.state.macros.keys.sorted(), id: \.self) { key in
                    LabeledContent {
                        HStack(spacing: 10) {
                            Text(model.state.macros[key] ?? "").foregroundStyle(.secondary).lineLimit(2)
                            RemoveButton(label: model.L("Xóa", "Remove")) { model.state.macros.removeValue(forKey: key) }
                        }
                    } label: {
                        Text(key).font(.body.weight(.semibold))
                    }
                }
            } header: {
                HStack {
                    Text(model.L("Từ gõ tắt", "Saved Shortcuts"))
                    Spacer()
                    Button(model.L("Nhập…", "Import…")) { model.importMacros() }
                    Button(model.L("Xuất…", "Export…")) { model.exportMacros() }.disabled(model.state.macros.isEmpty)
                }
                .controlSize(.small)
            }
        }
    }

    private var cleanKey: String { key.trimmingCharacters(in: .whitespaces) }
    private var cleanText: String { text.trimmingCharacters(in: .whitespaces) }

    private func add() {
        guard !cleanKey.isEmpty, !cleanText.isEmpty else { return }
        model.state.macros[cleanKey] = cleanText
        key = ""
        text = ""
        isKeyFocused = true
    }
}

private struct AppsPage: View {
    @ObservedObject var model: SettingsModel
    @State private var openApps: [String] = []

    var body: some View {
        Form {
            Section {
                if model.state.bypassApps.isEmpty {
                    Text(model.L("Chưa chọn ứng dụng nào", "No apps yet")).foregroundStyle(.secondary)
                }
                ForEach(model.state.bypassApps, id: \.self) { id in
                    LabeledContent {
                        RemoveButton(label: model.L("Xóa", "Remove")) { model.state.bypassApps.removeAll { $0 == id } }
                    } label: {
                        AppLabel(id: id)
                    }
                }
                HStack {
                    Spacer()
                    Menu(model.L("Thêm ứng dụng", "Add App")) {
                        ForEach(candidates, id: \.self) { id in
                            Button { model.state.bypassApps.append(id) } label: { AppLabel(id: id) }
                        }
                    }
                    .fixedSize()
                }
            } header: {
                Text(model.L("Luôn gõ tiếng Anh trong", "Always Type English In"))
            } footer: {
                Text(model.L("Ô mật khẩu luôn được tự bỏ qua.", "Password fields are always skipped."))
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .onAppear(perform: refreshOpenApps)
    }

    private var candidates: [String] {
        let excluded = Set(model.state.bypassApps)
        return openApps.filter { !excluded.contains($0) }
    }

    /// Quét danh sách app đang mở một lần khi mở tab (không lặp trong `body` mỗi lần bấm nút).
    private func refreshOpenApps() {
        let open = NSWorkspace.shared.runningApplications.filter { $0.activationPolicy == .regular }
        let ids = Array(Set(open.compactMap(\.bundleIdentifier)))
        DispatchQueue.global(qos: .userInitiated).async {
            let sorted = ids.sorted {
                AppLabelCache.name($0).localizedCaseInsensitiveCompare(AppLabelCache.name($1)) == .orderedAscending
            }
            DispatchQueue.main.async { openApps = sorted }
        }
    }
}

/// Cache tên & biểu tượng app theo `bundleIdentifier` để không gọi LaunchServices / đọc `.icns` lặp trên luồng chính.
private enum AppLabelCache {
    private static let lock = NSLock()
    private static var names: [String: String] = [:]
    private static var icons: [String: NSImage] = [:]

    static func name(_ id: String) -> String {
        lock.lock()
        if let hit = names[id] { lock.unlock(); return hit }
        lock.unlock()
        let path = NSWorkspace.shared.urlForApplication(withBundleIdentifier: id)?.path
        let resolved = path.map(FileManager.default.displayName(atPath:)) ?? id
        lock.lock()
        names[id] = resolved
        lock.unlock()
        return resolved
    }

    static func icon(_ id: String) -> NSImage {
        lock.lock()
        if let hit = icons[id] { lock.unlock(); return hit }
        lock.unlock()
        let path = NSWorkspace.shared.urlForApplication(withBundleIdentifier: id)?.path
        let image = path.map(NSWorkspace.shared.icon(forFile:)) ?? NSWorkspace.shared.icon(for: .applicationBundle)
        image.size = NSSize(width: 20, height: 20)
        lock.lock()
        icons[id] = image
        lock.unlock()
        return image
    }
}

/// Tên và biểu tượng thật của app. App đã gỡ thì không còn tên, đành hiện mã.
private struct AppLabel: View {
    let id: String

    var body: some View {
        Label {
            Text(AppLabelCache.name(id))
        } icon: {
            Image(nsImage: AppLabelCache.icon(id))
        }
    }
}

private struct SystemPage: View {
    @ObservedObject var model: SettingsModel

    var body: some View {
        Form {
            Section {
                Picker(model.L("Giao diện", "Appearance"), selection: $model.state.appearanceMode) {
                    Text(model.L("Tự động", "Auto")).tag(UInt8(0))
                    Text(model.L("Sáng", "Light")).tag(UInt8(1))
                    Text(model.L("Tối", "Dark")).tag(UInt8(2))
                }
                .pickerStyle(.segmented)
                Picker(model.L("Ngôn ngữ", "Language"), selection: $model.state.uiLanguage) {
                    Text(model.L("Theo hệ thống", "System")).tag("auto")
                    Text("Tiếng Việt").tag("vi")
                    Text("English").tag("en")
                }
                Picker(model.L("Biểu tượng thanh menu", "Menu Bar Icon"), selection: $model.state.badgeStyle) {
                    Text(model.L("Chữ V / E", "Letter V / E")).tag(UInt8(0))
                    Text(model.L("Ô màu", "Colored Badge")).tag(UInt8(1))
                }
            }
            Section {
                Toggle(model.L("Mở cùng macOS", "Open at Login"), isOn: $model.state.launchAtLogin)
                LabeledContent(model.L("Quyền Trợ năng", "Accessibility Access")) {
                    if model.isTrusted {
                        Label(model.L("Đã cấp", "Granted"), systemImage: "checkmark.circle.fill").foregroundStyle(.green)
                    } else {
                        Button(model.L("Mở Cài đặt…", "Open Settings…")) { openAccessibility() }
                    }
                }
                LabeledContent {
                    Button(model.L("Cập nhật", "Update")) { model.onCheckUpdates() }.disabled(model.isUpdating)
                } label: {
                    Text(model.L("Cập nhật", "Updates"))
                    if model.updateText.isEmpty {
                        Text(model.L("Tự cài khi máy rảnh, luôn kiểm chữ ký", "Installs when idle, always signature-checked"))
                    } else {
                        Text(model.updateText).foregroundStyle(model.updateColor)
                    }
                }
            }
            Section {
                LabeledContent(model.L("Unicode sang", "Unicode to")) {
                    Button("TCVN3") { model.convert(0, "TCVN3") }
                    Button("VNI") { model.convert(2, "VNI") }
                }
                LabeledContent(model.L("TCVN3 sang", "TCVN3 to")) {
                    Button("Unicode") { model.convert(1, "Unicode") }
                }
            } header: {
                Text(model.L("Chuyển bảng mã đoạn vừa chép", "Convert Copied Text"))
            } footer: {
                if !model.notice.isEmpty {
                    Text(model.notice).frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
    }
}

private struct AboutPage: View {
    @ObservedObject var model: SettingsModel

    var body: some View {
        Form {
            Section {
                LabeledContent(model.L("Phiên bản", "Version"), value: version)
                LabeledContent {
                    Button(model.L("Cập nhật", "Update")) { model.onCheckUpdates() }
                        .disabled(model.isUpdating)
                } label: {
                    Text(model.L("Cập nhật phần mềm", "Software Update"))
                    if model.updateText.isEmpty {
                        Text(model.L("Tự kiểm tra và cài ngầm khi có bản mới", "Checks and installs updates silently in the background"))
                    } else {
                        Text(model.updateText).foregroundStyle(model.updateColor)
                    }
                }
                LabeledContent {
                    Button(model.L("Lưu đoạn vừa gõ", "Save Last Typing")) { model.onSaveTypingReport() }
                } label: {
                    Text(model.L("Gặp lỗi gõ?", "Typing Glitch?"))
                    Text(model.L("Bấm Control + Option + L ngay lúc đó cũng được", "Or press Control + Option + L right away"))
                }
            } header: {
                VStack(spacing: 8) {
                    Image(nsImage: NSApp.applicationIconImage)
                        .resizable()
                        .frame(width: 96, height: 96)
                        .shadow(color: .black.opacity(0.14), radius: 10, y: 4)
                    Text("EnVi").font(.title.bold())
                    Text("v\(version)")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                        .padding(.horizontal, 10)
                        .padding(.vertical, 3)
                        .background(.quaternary, in: Capsule())
                    Label(
                        model.L("Mọi phím gõ chỉ xử lý trên máy này, không gửi đi đâu.", "Keystrokes stay on this Mac and are never sent anywhere."),
                        systemImage: "lock.shield.fill"
                    )
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
                }
                .frame(maxWidth: .infinity)
                .padding(.bottom, 12)
            }
        }
    }

    private var version: String {
        Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "?"
    }
}
