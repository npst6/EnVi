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
            Toggle("", isOn: $isOn)
                .labelsHidden()
                .toggleStyle(.switch)
        }
        .padding(.vertical, note == nil ? 7 : 8)
    }
}
