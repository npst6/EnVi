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
        enviAccentColor(model.state.accentColor, dark: colorScheme == .dark)
    }

    private var navSelectedFill: Color {
        accentColor.opacity(colorScheme == .dark ? 0.20 : 0.12)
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
                            model.selectPage(page)
                        } label: {
                            HStack(spacing: 10) {
                                RoundedRectangle(cornerRadius: 1.5, style: .continuous)
                                    .fill(selected ? accentColor : Color.clear)
                                    .frame(width: 3, height: 18)
                                SymbolTile(symbol: page.symbol, color: page == .typing ? accentColor : page.color, size: 22)
                                Text(page.title(model))
                                    .font(.system(size: 13, weight: selected ? .semibold : .regular))
                                    .foregroundStyle(selected ? Color.primary : Color.secondary)
                                Spacer()
                            }
                            .padding(.leading, 4)
                            .padding(.trailing, 8)
                            .frame(maxWidth: .infinity, minHeight: 34, maxHeight: 34, alignment: .leading)
                            .background(
                                RoundedRectangle(cornerRadius: 8, style: .continuous)
                                    .fill(selected ? navSelectedFill : Color.clear)
                            )
                            .overlay(
                                RoundedRectangle(cornerRadius: 8, style: .continuous)
                                    .strokeBorder(selected ? Color.primary.opacity(colorScheme == .dark ? 0.12 : 0.08) : Color.clear, lineWidth: 0.5)
                            )
                            .contentShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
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
            .background(.ultraThinMaterial)

            Divider()

            Group {
                switch model.page ?? .typing {
                case .typing: TypingPage(model: model, accent: accentColor)
                case .shortcuts: ShortcutsPage(model: model)
                case .apps: AppsPage(model: model)
                case .system: SystemPage(model: model)
                case .about: AboutPage(model: model)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .tint(accentColor)
    }
}

private struct TypingPage: View {
    @ObservedObject var model: SettingsModel
    let accent: Color
    @State private var sampleText: String = ""

    var body: some View {
        SettingsPageShell(title: model.L("Gõ phím", "Typing")) {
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
                        VStack(alignment: .leading, spacing: 3) {
                            HStack(spacing: 6) {
                                Text(model.L("Gõ tiếng Việt", "Vietnamese Typing")).font(.system(size: 14, weight: .semibold))
                                Text(model.state.enabled ? "VI" : "EN")
                                    .font(.system(size: 10, weight: .bold))
                                    .foregroundStyle(model.state.enabled ? .white : .secondary)
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 2)
                                    .background(model.state.enabled ? accent : Color.primary.opacity(0.08), in: Capsule())
                            }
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
                        .frame(width: 216)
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
                        .frame(width: 216)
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
                        .frame(width: 216)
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
                        .frame(width: 216)
                    }
                    .padding(.vertical, 7)
                }
        }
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
    @State private var filterText = ""
    @State private var keyError: String? = nil
    @FocusState private var isKeyFocused: Bool

    var body: some View {
        SettingsPageShell(title: model.L("Gõ tắt", "Shortcuts")) {
            SettingsCard(title: nil) {
                    SettingToggleRow(
                        title: model.L("Bật gõ tắt", "Text Shortcuts"),
                        note: model.L("Gõ từ tắt rồi bấm phím cách", "Type a shortcut, then press Space"),
                        isOn: $model.state.macroEnabled
                    )
                    Divider()
                    SettingToggleRow(
                        title: model.L("Dùng cả khi gõ tiếng Anh", "Also in English Mode"),
                        note: model.L("Chỉ thay từ tắt, không đặt dấu", "Expands shortcuts without adding tones"),
                        isOn: $model.state.macroInEnglish
                    )
                    .disabled(!model.state.macroEnabled)
                }

                SettingsCard(title: model.L("Thêm từ mới", "New Shortcut")) {
                    HStack(spacing: 8) {
                        TextField(model.L("Từ tắt", "Shortcut"), text: $key, prompt: Text("vn"))
                            .textFieldStyle(.roundedBorder)
                            .frame(width: 110)
                            .focused($isKeyFocused)
                        TextField(model.L("Nội dung", "Replacement"), text: $text, prompt: Text("Việt Nam"))
                            .textFieldStyle(.roundedBorder)
                            .onSubmit(add)
                        Button(model.L("Thêm", "Add"), action: add)
                            .buttonStyle(.borderedProminent)
                            .disabled(cleanKey.isEmpty || cleanText.isEmpty)
                    }
                    .padding(.vertical, 8)
                }

                VStack(alignment: .leading, spacing: 6) {
                    HStack {
                        Text(model.L("Từ gõ tắt", "Saved Shortcuts"))
                            .font(.system(size: 12.5, weight: .semibold))
                            .foregroundStyle(.secondary)
                            .padding(.leading, 12)
                        Spacer()
                        Button(model.L("Nhập…", "Import…")) { model.importMacros() }.controlSize(.small)
                        Button(model.L("Xuất…", "Export…")) { model.exportMacros() }
                            .controlSize(.small)
                            .disabled(model.state.macros.isEmpty)
                    }
                    if let err = keyError {
                        Text(err).font(.system(size: 11.5)).foregroundStyle(.red).padding(.leading, 12)
                    }
                    SettingsCard(title: nil) {
                        if model.state.macros.isEmpty {
                            Text(model.L("Chưa có từ gõ tắt nào", "No shortcuts yet"))
                                .font(.system(size: 13))
                                .foregroundStyle(.secondary)
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .padding(.vertical, 10)
                        } else {
                            if model.state.macros.count >= 4 {
                                TextField(model.L("Tìm nhanh từ tắt…", "Filter shortcuts…"), text: $filterText)
                                    .textFieldStyle(.roundedBorder)
                                    .padding(.vertical, 6)
                                Divider()
                            }
                            let q = filterText.trimmingCharacters(in: .whitespaces).lowercased()
                            let keys = model.state.macros.keys.sorted().filter {
                                q.isEmpty || $0.lowercased().contains(q) || (model.state.macros[$0]?.lowercased().contains(q) ?? false)
                            }
                            ForEach(Array(keys.enumerated()), id: \.element) { idx, k in
                                if idx > 0 { Divider() }
                                HStack(spacing: 10) {
                                    Text(k).font(.system(size: 13, weight: .semibold)).frame(minWidth: 72, alignment: .leading)
                                    Text(model.state.macros[k] ?? "")
                                        .font(.system(size: 13))
                                        .foregroundStyle(.secondary)
                                        .lineLimit(2)
                                    Spacer()
                                    RemoveButton(label: model.L("Xóa", "Remove")) { model.state.macros.removeValue(forKey: k) }
                                }
                                .padding(.vertical, 8)
                            }
                        }
                    }
                }
        }
    }

    private var cleanKey: String { key.trimmingCharacters(in: .whitespaces) }
    private var cleanText: String { text.trimmingCharacters(in: .whitespaces) }

    private func add() {
        guard !cleanKey.isEmpty, !cleanText.isEmpty else { return }
        guard isValidEnViMacroKey(cleanKey) else {
            keyError = model.L("Từ tắt chỉ gồm chữ cái/số không dấu (tối đa 32 ký tự)", "Shortcut must be ASCII letters or digits only (max 32 chars)")
            return
        }
        keyError = nil
        model.state.macros[cleanKey] = cleanText
        key = ""
        text = ""
        isKeyFocused = true
    }
}

private struct AppsPage: View {
    @ObservedObject var model: SettingsModel
    @State private var openApps: [String] = []
    @State private var newNeverWord: String = ""

    var body: some View {
        SettingsPageShell(title: model.L("Ứng dụng", "Apps")) {
            SettingsCard(title: model.L("Luôn gõ tiếng Anh trong", "Always Type English In")) {
                    if model.state.bypassApps.isEmpty {
                        Text(model.L("Chưa chọn ứng dụng nào", "No apps yet"))
                            .font(.system(size: 13))
                            .foregroundStyle(.secondary)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(.vertical, 10)
                    } else {
                        ForEach(Array(model.state.bypassApps.enumerated()), id: \.element) { idx, id in
                            if idx > 0 { Divider() }
                            HStack {
                                AppLabel(id: id)
                                Spacer()
                                RemoveButton(label: model.L("Xóa", "Remove")) { model.state.bypassApps.removeAll { $0 == id } }
                            }
                            .padding(.vertical, 7)
                        }
                    }
                    Divider()
                    HStack {
                        Text(model.L("Ô mật khẩu luôn được tự bỏ qua.", "Password fields are always skipped."))
                            .font(.system(size: 11.5))
                            .foregroundStyle(.secondary)
                        Spacer()
                        Menu(model.L("Thêm ứng dụng", "Add App")) {
                            ForEach(candidates, id: \.self) { id in
                                Button { model.state.bypassApps.append(id) } label: { AppLabel(id: id) }
                            }
                        }
                        .fixedSize()
                    }
                    .padding(.vertical, 8)
                }

            SettingsCard(title: model.L("Từ không bỏ dấu", "Never Accent Words")) {
                if model.state.neverAccentWords.isEmpty {
                    Text(model.L("Chưa có từ ngoại lệ nào", "No excluded words yet"))
                        .font(.system(size: 13))
                        .foregroundStyle(.secondary)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.vertical, 8)
                } else {
                    ForEach(Array(model.state.neverAccentWords.enumerated()), id: \.element) { idx, w in
                        if idx > 0 { Divider() }
                        HStack {
                            Text(w).font(.system(size: 13))
                            Spacer()
                            RemoveButton(label: model.L("Xóa", "Remove")) {
                                model.state.neverAccentWords.removeAll { $0 == w }
                            }
                        }
                        .padding(.vertical, 6)
                    }
                }
                Divider()
                HStack(spacing: 8) {
                    TextField(model.L("Từ giữ nguyên (vd: EnVi)", "Keep literal (e.g. EnVi)"), text: $newNeverWord)
                        .textFieldStyle(.roundedBorder)
                        .onSubmit(addNeverWord)
                    Button(model.L("Thêm", "Add"), action: addNeverWord)
                        .buttonStyle(.borderedProminent)
                        .disabled(newNeverWord.trimmingCharacters(in: .whitespaces).isEmpty)
                }
                .padding(.vertical, 8)
            }
        }
        .onAppear(perform: refreshOpenApps)
    }

    private func addNeverWord() {
        let w = newNeverWord.trimmingCharacters(in: .whitespaces)
        guard !w.isEmpty else { return }
        if !model.state.neverAccentWords.contains(where: { $0.caseInsensitiveCompare(w) == .orderedSame }) {
            model.state.neverAccentWords.append(w)
        }
        newNeverWord = ""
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

/// Cache tên & biểu tượng app theo `bundleIdentifier` (có trần 200 mục chống phình RAM khi chạy dài ngày).
private enum AppLabelCache {
    private static let lock = NSLock()
    private static let maxEntries = 200
    private static var names: [String: String] = [:]
    private static var icons: [String: NSImage] = [:]

    static func name(_ id: String) -> String {
        lock.lock()
        if let hit = names[id] { lock.unlock(); return hit }
        lock.unlock()
        let path = NSWorkspace.shared.urlForApplication(withBundleIdentifier: id)?.path
        let resolved = path.map(FileManager.default.displayName(atPath:)) ?? id
        lock.lock()
        if names.count >= maxEntries { names.removeAll(keepingCapacity: true) }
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
        if icons.count >= maxEntries { icons.removeAll(keepingCapacity: true) }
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
        SettingsPageShell(title: model.L("Hệ thống", "System")) {
            SettingsCard(title: model.L("Hiển thị", "Display")) {
                    HStack {
                        Text(model.L("Giao diện", "Appearance")).font(.system(size: 13))
                        Spacer()
                        ThemePreviewPicker(
                            mode: $model.state.appearanceMode,
                            accent: enviAccentColor(model.state.accentColor, dark: false),
                            labels: (
                                light: model.L("Sáng", "Light"),
                                dark: model.L("Tối", "Dark"),
                                system: model.L("Hệ thống", "System")
                            )
                        )
                    }
                    .padding(.vertical, 7)
                    Divider()
                    HStack {
                        Text(model.L("Màu nhấn", "Accent Color")).font(.system(size: 13))
                        Spacer()
                        AccentColorPickerRow(selected: $model.state.accentColor)
                    }
                    .padding(.vertical, 8)
                    Divider()
                    HStack {
                        Text(model.L("Ngôn ngữ", "Language")).font(.system(size: 13))
                        Spacer()
                        Picker("", selection: $model.state.uiLanguage) {
                            Text(model.L("Theo hệ thống", "System")).tag("auto")
                            Text("Tiếng Việt").tag("vi")
                            Text("English").tag("en")
                        }
                        .labelsHidden()
                        .frame(width: 216)
                    }
                    .padding(.vertical, 7)
                    Divider()
                    HStack {
                        Text(model.L("Biểu tượng thanh menu", "Menu Bar Icon")).font(.system(size: 13))
                        Spacer()
                        Picker("", selection: $model.state.badgeStyle) {
                            Text(model.L("Chữ V / E", "Letter V / E")).tag(UInt8(0))
                            Text(model.L("Ô màu", "Colored Badge")).tag(UInt8(1))
                        }
                        .labelsHidden()
                        .frame(width: 216)
                    }
                    .padding(.vertical, 7)
                }

                SettingsCard(title: model.L("Khởi động & Cập nhật", "Startup & Updates")) {
                    SettingToggleRow(title: model.L("Mở cùng macOS", "Open at Login"), isOn: $model.state.launchAtLogin)
                    Divider()
                    SettingToggleRow(
                        title: model.L("Tự động cập nhật", "Automatic Updates"),
                        note: model.L("Tắt để chạy 100% ngoại tuyến, không kết nối GitHub", "Turn off for 100% offline mode with no GitHub checks"),
                        isOn: $model.state.autoUpdate
                    )
                    Divider()
                    HStack {
                        Text(model.L("Quyền Trợ năng", "Accessibility Access")).font(.system(size: 13))
                        Spacer()
                        if model.isTrusted {
                            Label(model.L("Đã cấp", "Granted"), systemImage: "checkmark.circle.fill")
                                .font(.system(size: 12.5))
                                .foregroundStyle(.green)
                        } else {
                            Button(model.L("Mở Cài đặt…", "Open Settings…")) { openAccessibility() }
                        }
                    }
                    .padding(.vertical, 8)
                    Divider()
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(model.L("Cập nhật", "Updates")).font(.system(size: 13))
                            if model.updateText.isEmpty {
                                Text(model.L("Tự cài khi máy rảnh, luôn kiểm chữ ký", "Installs when idle, always signature-checked"))
                                    .font(.system(size: 11)).foregroundStyle(.secondary)
                            } else {
                                Text(model.updateText).font(.system(size: 11)).foregroundStyle(model.updateColor)
                            }
                        }
                        Spacer()
                        Button(model.L("Cập nhật", "Update")) { model.onCheckUpdates() }
                            .buttonStyle(.borderedProminent)
                            .disabled(model.isUpdating)
                    }
                    .padding(.vertical, 8)
                }

                SettingsCard(title: model.L("Chuyển bảng mã đoạn vừa chép", "Convert Copied Text")) {
                    HStack {
                        Text(model.L("Unicode sang", "Unicode to")).font(.system(size: 13))
                        Spacer()
                        Button("TCVN3") { model.convert(0, "TCVN3") }
                        Button("VNI") { model.convert(2, "VNI") }
                    }
                    .padding(.vertical, 7)
                    Divider()
                    HStack {
                        Text(model.L("TCVN3 sang", "TCVN3 to")).font(.system(size: 13))
                        Spacer()
                        Button("Unicode") { model.convert(1, "Unicode") }
                    }
                    .padding(.vertical, 7)
                    if !model.notice.isEmpty {
                        Divider()
                        Text(model.notice)
                            .font(.system(size: 11.5))
                            .foregroundStyle(.secondary)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(.vertical, 6)
                    }
                }
        }
    }
}

private struct AboutPage: View {
    @ObservedObject var model: SettingsModel

    var body: some View {
        ScrollView {
            VStack(spacing: 16) {
                VStack(spacing: 8) {
                    ZStack {
                        Circle()
                            .fill(Color.accentColor.opacity(0.14))
                            .frame(width: 104, height: 104)
                        Image(nsImage: NSApp.applicationIconImage)
                            .resizable()
                            .frame(width: 84, height: 84)
                    }
                    Text("EnVi").font(.system(size: 22, weight: .bold))
                    HStack(spacing: 6) {
                        Text("v\(version)")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)
                            .padding(.horizontal, 10)
                            .padding(.vertical, 3)
                            .background(.quaternary, in: Capsule())
                        Text(model.L("100% Ngoại tuyến", "100% Offline"))
                            .font(.caption.weight(.medium))
                            .foregroundStyle(.secondary)
                            .padding(.horizontal, 9)
                            .padding(.vertical, 3)
                            .background(.quaternary, in: Capsule())
                        Text("Ed25519")
                            .font(.caption.weight(.medium))
                            .foregroundStyle(.secondary)
                            .padding(.horizontal, 9)
                            .padding(.vertical, 3)
                            .background(.quaternary, in: Capsule())
                    }
                    Label(
                        model.L("Mọi phím gõ chỉ xử lý trên máy này, không gửi đi đâu.", "Keystrokes stay on this Mac and are never sent anywhere."),
                        systemImage: "lock.shield.fill"
                    )
                    .font(.system(size: 12.5))
                    .foregroundStyle(.secondary)
                }
                .padding(.top, 12)

                SettingsCard(title: nil) {
                    HStack {
                        Text(model.L("Phiên bản", "Version")).font(.system(size: 13))
                        Spacer()
                        Text(version).font(.system(size: 13)).foregroundStyle(.secondary)
                    }
                    .padding(.vertical, 8)
                    Divider()
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(model.L("Cập nhật phần mềm", "Software Update")).font(.system(size: 13))
                            if model.updateText.isEmpty {
                                Text(model.L("Tự kiểm tra và cài ngầm khi có bản mới", "Checks and installs updates silently in the background"))
                                    .font(.system(size: 11)).foregroundStyle(.secondary)
                            } else {
                                Text(model.updateText).font(.system(size: 11)).foregroundStyle(model.updateColor)
                            }
                        }
                        Spacer()
                        Button(model.L("Cập nhật", "Update")) { model.onCheckUpdates() }
                            .buttonStyle(.borderedProminent)
                            .disabled(model.isUpdating)
                    }
                    .padding(.vertical, 8)
                    Divider()
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(model.L("Gặp lỗi gõ?", "Typing Glitch?")).font(.system(size: 13))
                            Text(model.L("Bấm Control + Option + L ngay lúc đó cũng được", "Or press Control + Option + L right away"))
                                .font(.system(size: 11)).foregroundStyle(.secondary)
                        }
                        Spacer()
                        Button(model.L("Lưu đoạn vừa gõ", "Save Last Typing")) { model.onSaveTypingReport() }
                    }
                    .padding(.vertical, 8)
                }
            }
            .padding(.horizontal, 24)
            .padding(.top, 16)
            .padding(.bottom, 22)
        }
        .background(Color(nsColor: .windowBackgroundColor))
    }

    private var version: String {
        Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "?"
    }
}
