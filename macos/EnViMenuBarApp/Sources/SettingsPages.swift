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

    private var tabPillFill: Color {
        colorScheme == .dark
            ? Color(red: 0x4A / 255.0, green: 0x4A / 255.0, blue: 0x4E / 255.0)
            : Color.white
    }

    var body: some View {
        VStack(spacing: 0) {
            // Cài đặt v4 đồng bộ 3 hệ: thanh đầu gọn + 5 Tab kiểu Apple Segmented (660×468).
            VStack(spacing: 8) {
                HStack(spacing: 8) {
                    Image(nsImage: NSApp.applicationIconImage)
                        .resizable()
                        .frame(width: 24, height: 24)
                    Text("EnVi v\(Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "")")
                        .font(.system(size: 14, weight: .semibold))
                    Spacer()
                    HStack(spacing: 5) {
                        Circle()
                            .fill(Color.green)
                            .frame(width: 7, height: 7)
                        Text(model.L("Đang hoạt động", "Active"))
                            .font(.system(size: 11))
                            .foregroundStyle(.secondary)
                    }
                }
                // Thanh 5 Tab kiểu Apple Segmented (nền trắng/xám nổi, chữ đậm — không tô cục xanh chói).
                HStack(spacing: 3) {
                    ForEach(SettingsPage.allCases) { page in
                        let selected = (model.page ?? .typing) == page
                        Button {
                            model.page = page
                        } label: {
                            Text(page.title(model))
                                .font(.system(size: 12, weight: selected ? .semibold : .regular))
                                .foregroundStyle(selected ? Color.primary : Color.secondary)
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 5)
                                .background(
                                    RoundedRectangle(cornerRadius: 6, style: .continuous)
                                        .fill(selected ? tabPillFill : Color.clear)
                                )
                                .overlay(
                                    RoundedRectangle(cornerRadius: 6, style: .continuous)
                                        .strokeBorder(selected ? Color.primary.opacity(colorScheme == .dark ? 0.12 : 0.08) : Color.clear, lineWidth: 0.5)
                                )
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(page.title(model))
                    }
                }
                .padding(2.5)
                .background(
                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                        .fill(Color.primary.opacity(0.06))
                )
            }
            .padding(.horizontal, 16)
            .padding(.top, 9)
            .padding(.bottom, 9)
            .background(Color(nsColor: .windowBackgroundColor))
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

/// Thẻ nhóm gọn cho bố cục 2 cột không cuộn trên trang Gõ phím.
private struct CompactCard<Content: View>: View {
    let title: String
    @ViewBuilder let content: Content
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        VStack(alignment: .leading, spacing: 5) {
            Text(title)
                .font(.system(size: 12, weight: .semibold))
                .foregroundStyle(.secondary)
                .padding(.leading, 10)
            VStack(spacing: 0) {
                content
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 4)
            .background(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .fill(colorScheme == .dark ? Color(white: 0.16) : Color.white)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .strokeBorder(Color.primary.opacity(colorScheme == .dark ? 0.10 : 0.08), lineWidth: 0.5)
            )
        }
    }
}

/// Dòng công tắc gọn 1 hàng cho bố cục 2 cột.
private struct CompactToggle: View {
    let title: String
    @Binding var isOn: Bool

    var body: some View {
        Toggle(isOn: $isOn) {
            Text(title).font(.system(size: 12.5))
        }
        .toggleStyle(.switch)
        .controlSize(.small)
        .frame(height: 30)
    }
}

private struct TypingPage: View {
    @ObservedObject var model: SettingsModel
    let accent: Color
    @State private var sampleText: String = ""
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        VStack(spacing: 10) {
            if !model.isTrusted {
                HStack(spacing: 8) {
                    Label(model.L("Cần quyền Trợ năng để gõ được", "Accessibility access is needed to type"),
                          systemImage: "exclamationmark.triangle.fill")
                        .font(.system(size: 12))
                        .foregroundStyle(.orange)
                    Spacer()
                    Button(model.L("Mở Cài đặt…", "Open Settings…")) { openAccessibility() }
                        .controlSize(.small)
                }
                .padding(.horizontal, 12)
                .padding(.vertical, 6)
                .background(Color.orange.opacity(0.12), in: RoundedRectangle(cornerRadius: 10, style: .continuous))
            }

            // Thẻ Hero 1 dòng: Bật/tắt gõ Việt + ô gõ thử trực tiếp ngay trên cùng.
            HStack(spacing: 12) {
                SymbolTile(symbol: "keyboard.fill", color: accent, size: 32)
                VStack(alignment: .leading, spacing: 1) {
                    Text(model.L("Gõ tiếng Việt", "Vietnamese Typing")).font(.system(size: 13.5, weight: .semibold))
                    Text(model.L("Nhớ riêng cho từng ứng dụng", "Remembered for each app"))
                        .font(.system(size: 11)).foregroundStyle(.secondary)
                }
                Spacer(minLength: 8)
                TextField(model.L("Gõ thử…", "Test…"), text: $sampleText)
                    .textFieldStyle(.roundedBorder)
                    .controlSize(.small)
                    .frame(width: 170)
                Toggle("", isOn: $model.state.enabled)
                    .labelsHidden()
                    .toggleStyle(.switch)
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .fill(colorScheme == .dark ? Color(white: 0.16) : Color.white)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .strokeBorder(Color.primary.opacity(colorScheme == .dark ? 0.10 : 0.08), lineWidth: 0.5)
            )

            // Bố cục 2 cột đối xứng 0 cần cuộn (khớp Windows & Linux).
            HStack(alignment: .top, spacing: 12) {
                VStack(spacing: 10) {
                    CompactCard(title: model.L("Cơ bản", "Basics")) {
                        HStack {
                            Text(model.L("Kiểu gõ", "Input Method")).font(.system(size: 12.5))
                            Spacer()
                            Picker("", selection: $model.state.method) {
                                Text("Telex").tag(UInt8(0))
                                Text("VNI").tag(UInt8(1))
                                Text("VIQR").tag(UInt8(2))
                            }
                            .labelsHidden()
                            .pickerStyle(.segmented)
                            .controlSize(.small)
                            .frame(width: 156)
                        }
                        .frame(height: 30)
                        Divider()
                        HStack {
                            Text(model.L("Phím chuyển", "Switch Key")).font(.system(size: 12.5))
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
                            .controlSize(.small)
                            .frame(maxWidth: 162)
                        }
                        .frame(height: 30)
                        Divider()
                        HStack {
                            Text(model.L("Bảng mã", "Charset")).font(.system(size: 12.5))
                            Spacer()
                            Picker("", selection: $model.state.outputCharset) {
                                Text("Unicode").tag(UInt8(0))
                                Text("TCVN3 (ABC)").tag(UInt8(1))
                                Text("VNI Windows").tag(UInt8(2))
                            }
                            .labelsHidden()
                            .controlSize(.small)
                            .frame(maxWidth: 150)
                        }
                        .frame(height: 30)
                        Divider()
                        CompactToggle(title: model.L("Âm báo khi chuyển", "Switch Sound"), isOn: $model.state.toggleSound)
                    }

                    CompactCard(title: model.L("Tương thích", "Compatibility")) {
                        CompactToggle(title: model.L("Tự tắt bộ gõ khác", "Quit Other IMEs"), isOn: $model.state.quitRivals)
                        Divider()
                        HStack {
                            Text(model.L("Điều khiển từ xa", "Remote Desktop")).font(.system(size: 12.5))
                            Spacer()
                            Picker("", selection: $model.state.remoteMode) {
                                Text(model.L("Nhường máy xa", "Yield to remote")).tag(UInt8(0))
                                Text(model.L("Gõ trực tiếp", "Direct typing")).tag(UInt8(1))
                            }
                            .labelsHidden()
                            .controlSize(.small)
                            .frame(maxWidth: 146)
                        }
                        .frame(height: 30)
                    }
                }
                .frame(maxWidth: .infinity)

                VStack(spacing: 10) {
                    CompactCard(title: model.L("Đặt dấu & Chính tả", "Tones & Spelling")) {
                        CompactToggle(title: model.L("Đặt dấu mới (hoà, thuý)", "Modern Tones (hoà, thuý)"), isOn: $model.state.modernTone)
                        Divider()
                        CompactToggle(title: model.L("Giữ nguyên từ tiếng Anh", "Keep English Words"), isOn: $model.state.smartRestore)
                        Divider()
                        CompactToggle(title: model.L("Tự sửa lỗi gõ nhầm", "Fix Typos"), isOn: $model.state.autoCorrect)
                        Divider()
                        CompactToggle(title: model.L("Gõ W đứng riêng → ư", "Standalone W → ư"), isOn: $model.state.wStandaloneUHorn)
                    }

                    CompactCard(title: model.L("Tiện ích gõ nhanh", "Smart Typing")) {
                        CompactToggle(title: model.L("Viết hoa đầu câu", "Capitalize Sentences"), isOn: $model.state.autoCapitalize)
                        Divider()
                        CompactToggle(title: model.L("Gõ nhanh phụ âm", "Quick Consonants"), isOn: $model.state.quickTyping)
                        Divider()
                        CompactToggle(title: model.L("Bấm ESC khôi phục gốc", "ESC Restores Raw"), isOn: $model.state.escRestoreRaw)
                    }
                }
                .frame(maxWidth: .infinity)
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 16)
        .padding(.top, 10)
        .padding(.bottom, 12)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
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
                    Button(model.L("Kiểm tra", "Check Now")) { model.onCheckUpdates() }.disabled(model.isUpdating)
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
                    Button(model.L("Kiểm tra ngay", "Check Now")) { model.onCheckUpdates() }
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
