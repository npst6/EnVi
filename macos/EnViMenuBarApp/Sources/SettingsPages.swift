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
                        .fill(model.engineStatus == .active ? Color.green : Color.orange)
                        .frame(width: 7, height: 7)
                    Text(model.engineStatus.label(model.L))
                        .font(.system(size: 11.5))
                        .foregroundStyle(.secondary)
                        .lineLimit(2)
                        .fixedSize(horizontal: false, vertical: true)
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
                        Text(model.L("Lõi gõ ngoại tuyến", "Offline core"))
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
