// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Bộ thành phần giao diện dùng chung cho Cài đặt v5 trên macOS (chuẩn Apple System Settings / Raycast).

import SwiftUI

/// Ô màu có biểu tượng trắng như Cài đặt hệ thống.
struct SymbolTile: View {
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

/// Khung chung cho mọi trang Cài đặt: tiêu đề 20pt + vùng cuộn thoáng mắt đồng nhất 100%.
struct SettingsPageShell<Content: View>: View {
    let title: String?
    @ViewBuilder let content: Content

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                if let title {
                    Text(title)
                        .font(.system(size: 22, weight: .bold))
                        .padding(.leading, 2)
                }
                content
            }
            .padding(.horizontal, 24)
            .padding(.top, 20)
            .padding(.bottom, 22)
        }
        .background(Color(nsColor: .windowBackgroundColor))
    }
}

/// Thẻ nhóm thoáng mắt chuẩn Apple System Settings / Raycast (nền phẳng, không shadow blur nặng GPU).
struct SettingsCard<Content: View>: View {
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
                    .strokeBorder(
                        LinearGradient(
                            colors: colorScheme == .dark
                                ? [Color.white.opacity(0.16), Color.white.opacity(0.06)]
                                : [Color.black.opacity(0.07), Color.black.opacity(0.07)],
                            startPoint: .top,
                            endPoint: .bottom
                        ),
                        lineWidth: 0.75
                    )
            )
        }
    }
}

/// Dòng công tắc thoáng mắt 1 hoặc 2 dòng (nhãn căn trái, công tắc sát mép phải chuẩn Apple HIG).
struct SettingToggleRow: View {
    let title: String
    var note: String? = nil
    @Binding var isOn: Bool

    var body: some View {
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.system(size: 13))
                if let note {
                    Text(note).font(.system(size: 11)).foregroundStyle(.secondary)
                }
            }
            Spacer(minLength: 8)
            Toggle(title, isOn: $isOn)
                .labelsHidden()
                .toggleStyle(.switch)
                .accessibilityLabel(title)
        }
        .padding(.vertical, note == nil ? 7 : 8)
    }
}

/// Bảng 5 màu nhấn chuẩn Apple HIG (khớp Windows & Linux: 0=Xanh, 1=Tím, 2=Lục, 3=Cam, 4=Hồng).
func enviAccentColor(_ index: UInt8, dark: Bool) -> Color {
    switch index {
    case 1: return dark ? Color(red: 0x7C/255, green: 0x6F/255, blue: 1) : Color(red: 0x61/255, green: 0x55/255, blue: 0xF5/255)
    case 2: return dark ? Color(red: 0x30/255, green: 0xD1/255, blue: 0x58/255) : Color(red: 0x28/255, green: 0xA7/255, blue: 0x45/255)
    case 3: return dark ? Color(red: 1, green: 0x9F/255, blue: 0x0A/255) : Color(red: 0xE6/255, green: 0x77/255, blue: 0)
    case 4: return dark ? Color(red: 1, green: 0x37/255, blue: 0x5F/255) : Color(red: 0xD6/255, green: 0x33/255, blue: 0x6C/255)
    default: return dark ? Color(red: 0x3B/255, green: 0x82/255, blue: 0xF6/255) : Color(red: 0x0A/255, green: 0x66/255, blue: 0xD6/255)
    }
}

/// 3 thẻ xem trước Giao diện thu nhỏ (Sáng · Tối · Hệ thống) chuẩn Apple System Settings.
struct ThemePreviewPicker: View {
    @Binding var mode: UInt8
    let accent: Color
    let labels: (light: String, dark: String, system: String)

    var body: some View {
        HStack(spacing: 8) {
            card(tag: 1, title: labels.light, kind: 1)
            card(tag: 2, title: labels.dark, kind: 2)
            card(tag: 0, title: labels.system, kind: 0)
        }
        .frame(width: 216)
    }

    private func card(tag: UInt8, title: String, kind: Int) -> some View {
        let selected = mode == tag
        return Button { mode = tag } label: {
            VStack(spacing: 4) {
                ZStack {
                    if kind == 1 {
                        RoundedRectangle(cornerRadius: 6, style: .continuous).fill(Color(white: 0.96))
                    } else if kind == 2 {
                        RoundedRectangle(cornerRadius: 6, style: .continuous).fill(Color(white: 0.14))
                    } else {
                        HStack(spacing: 0) {
                            Color(white: 0.96)
                            Color(white: 0.14)
                        }
                        .clipShape(RoundedRectangle(cornerRadius: 6, style: .continuous))
                    }
                    VStack(alignment: .leading, spacing: 3) {
                        HStack(spacing: 2) {
                            Circle().fill(Color.red.opacity(0.75)).frame(width: 4, height: 4)
                            Circle().fill(Color.yellow.opacity(0.75)).frame(width: 4, height: 4)
                            Circle().fill(Color.green.opacity(0.75)).frame(width: 4, height: 4)
                            Spacer()
                        }
                        RoundedRectangle(cornerRadius: 2).fill(accent.opacity(0.85)).frame(width: 24, height: 4)
                        RoundedRectangle(cornerRadius: 2).fill(Color.gray.opacity(0.35)).frame(width: 36, height: 3)
                    }
                    .padding(6)
                }
                .frame(width: 66, height: 38)
                .overlay(
                    RoundedRectangle(cornerRadius: 6, style: .continuous)
                        .strokeBorder(selected ? accent : Color.primary.opacity(0.14), lineWidth: selected ? 2 : 0.75)
                )
                Text(title)
                    .font(.system(size: 11, weight: selected ? .semibold : .regular))
                    .foregroundStyle(selected ? Color.primary : Color.secondary)
            }
        }
        .buttonStyle(.plain)
    }
}

/// 5 chấm chọn Màu nhấn đều nhau chuẩn Apple HIG (bề rộng tổng 216pt).
struct AccentColorPickerRow: View {
    @Binding var selected: UInt8
    @Environment(\.colorScheme) private var colorScheme

    private static let colorNames = ["Blue", "Indigo", "Green", "Orange", "Pink"]

    var body: some View {
        HStack(spacing: 14) {
            ForEach(0..<5, id: \.self) { idx in
                let i = UInt8(idx)
                let color = enviAccentColor(i, dark: colorScheme == .dark)
                let isSelected = selected == i
                Button { selected = i } label: {
                    Circle()
                        .fill(color)
                        .frame(width: 18, height: 18)
                        .overlay(
                            Circle()
                                .strokeBorder(Color.white.opacity(isSelected ? 0.95 : 0), lineWidth: 2)
                                .padding(2)
                        )
                        .overlay(
                            Circle()
                                .strokeBorder(isSelected ? color : Color.primary.opacity(0.12), lineWidth: isSelected ? 2 : 0.5)
                                .padding(-2)
                        )
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Self.colorNames[idx])
            }
        }
        .frame(width: 216, alignment: .trailing)
    }
}

/// Huy hiệu phím bấm (`Keycap pill`) chuẩn Apple/Raycast cho các phím tắt.
struct KeycapPill: View {
    let label: String
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        Text(label)
            .font(.system(size: 11, weight: .medium, design: .rounded))
            .foregroundStyle(.secondary)
            .padding(.horizontal, 6)
            .padding(.vertical, 2)
            .background(
                RoundedRectangle(cornerRadius: 5, style: .continuous)
                    .fill(colorScheme == .dark ? Color.white.opacity(0.09) : Color.black.opacity(0.045))
            )
            .overlay(
                RoundedRectangle(cornerRadius: 5, style: .continuous)
                    .strokeBorder(colorScheme == .dark ? Color.white.opacity(0.16) : Color.black.opacity(0.12), lineWidth: 0.75)
            )
    }
}

/// Dòng trạng thái dưới đáy cửa sổ Cài đặt. Trước 02/01/2027 luôn là chấm xanh "Đang hoạt động", kể cả
/// khi chưa có quyền Trợ năng và không phím nào được bắt.
enum EngineStatus: Equatable {
    case active, needsAccessibility, notCapturing, keyboardHeld

    static func from(isTrusted: Bool, isTapInstalled: Bool, isTapEnabled: Bool, isKeyboardHeld: Bool) -> EngineStatus {
        guard isTrusted else { return .needsAccessibility }
        guard isTapInstalled, isTapEnabled else { return .notCapturing }
        return isKeyboardHeld ? .keyboardHeld : .active
    }

    func label(_ localized: (String, String) -> String) -> String {
        switch self {
        case .active: localized("Đang hoạt động", "Active")
        case .needsAccessibility: localized("Thiếu quyền Trợ năng", "Needs Accessibility access")
        case .notCapturing: localized("Chưa bắt được phím", "Not capturing keys")
        case .keyboardHeld: localized("Bàn phím đang bị khóa", "Keyboard is locked")
        }
    }
}

/// Kiểm tra khóa gõ tắt hợp lệ (1–32 ký tự chữ/số ASCII không dấu, khớp `envi_runtime::is_valid_macro_key`).
func isValidEnViMacroKey(_ raw: String) -> Bool {
    let k = raw.trimmingCharacters(in: .whitespaces)
    guard !k.isEmpty, k.count <= 32 else { return false }
    return k.unicodeScalars.allSatisfy { s in
        s.isASCII && ((s.value >= 48 && s.value <= 57) || (s.value >= 65 && s.value <= 90) || (s.value >= 97 && s.value <= 122))
    }
}

/// Dải chip chèn nhanh biến động (`{date}`, `{time}`, `{cursor}`) vào nội dung gõ tắt.
struct MacroTokenChips: View {
    let onInsert: (String) -> Void
    private let tokens = ["{date}", "{time}", "{cursor}"]

    var body: some View {
        HStack(spacing: 6) {
            ForEach(tokens, id: \.self) { tok in
                Button { onInsert(tok) } label: {
                    KeycapPill(label: tok)
                }
                .buttonStyle(.plain)
            }
            Spacer()
        }
    }
}
