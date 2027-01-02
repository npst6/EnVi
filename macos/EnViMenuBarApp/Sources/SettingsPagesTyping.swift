// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Trang Gõ phím & Gõ tắt trong cửa sổ Cài đặt macOS (tách từ SettingsPages.swift để giữ <= 800 dòng).

import SwiftUI

struct TypingPage: View {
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

func openAccessibility() {
    if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
        NSWorkspace.shared.open(url)
    }
}

/// Nút xóa ở cuối hàng.
struct RemoveButton: View {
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

struct ShortcutsPage: View {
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
                                    // Từ tắt sai dạng (từ tệp nhập của bản cũ) bộ lõi không nhận: nói rõ ngay tại dòng.
                                    if !isValidEnViMacroKey(k) {
                                        Label(model.L("Không dùng được", "Cannot be used"), systemImage: "exclamationmark.triangle.fill")
                                            .font(.system(size: 11))
                                            .foregroundStyle(.orange)
                                            .help(model.L("Từ tắt chỉ gồm chữ cái/số không dấu (tối đa 32 ký tự)", "Shortcut must be ASCII letters or digits only (max 32 chars)"))
                                    }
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
