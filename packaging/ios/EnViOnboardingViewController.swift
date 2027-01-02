// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

import UIKit

/// Bản nháp màn hình hướng dẫn của ứng dụng chứa bàn phím EnVi trên iOS.
///
/// Tình trạng thật (02/01/2027): CHƯA phải sản phẩm phát hành; chưa có dự án Xcode, chưa từng chạy
/// trên thiết bị hay nộp App Store. UNVERIFIED_ON_HOST.
///
/// iOS buộc người dùng tự bật bàn phím tùy biến một lần trong Cài đặt -> EnVi -> Bàn phím.
/// Bàn phím chạy với `RequestsOpenAccess = false` nên không có quyền dùng mạng. Màn hình này cũng không
/// tự gọi mạng: trước 02/01/2027 nút "Kiểm tra phiên bản mới" gọi thẳng api.github.com trong khi chính
/// màn hình ghi "100% offline"; nay nút chỉ mở trang phát hành trong trình duyệt khi người dùng bấm.
final class EnViOnboardingViewController: UIViewController {
    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground

        let stack = UIStackView()
        stack.axis = .vertical
        stack.spacing = 16
        stack.translatesAutoresizingMaskIntoConstraints = false

        let title = UILabel()
        title.text = "EnVi — Bàn phím Tiếng Việt"
        title.font = .systemFont(ofSize: 26, weight: .bold)

        let subtitle = UILabel()
        let current = (Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String) ?? "1.0.86"
        subtitle.text = "Bàn phím không dùng mạng · Không đòi Full Access · Trần RAM 256 KiB chống giết app.\n\nChạm nút bên dưới → Bàn phím → Bật EnVi để dùng ngay trên toàn iPhone/iPad.\n\nPhiên bản đang cài: v\(current)"
        subtitle.numberOfLines = 0
        subtitle.textColor = .secondaryLabel

        let openBtn = UIButton(type: .system)
        openBtn.setTitle("Mở Cài đặt để bật bàn phím EnVi", for: .normal)
        openBtn.titleLabel?.font = .systemFont(ofSize: 16, weight: .semibold)
        openBtn.addTarget(self, action: #selector(openSettings), for: .touchUpInside)

        let updateBtn = UIButton(type: .system)
        updateBtn.setTitle("Mở trang bản mới (GitHub Releases)", for: .normal)
        updateBtn.addTarget(self, action: #selector(openReleasesPage), for: .touchUpInside)

        stack.addArrangedSubview(title)
        stack.addArrangedSubview(subtitle)
        stack.addArrangedSubview(openBtn)
        stack.addArrangedSubview(updateBtn)
        view.addSubview(stack)

        NSLayoutConstraint.activate([
            stack.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            stack.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 24),
            stack.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -24),
        ])
    }

    @objc private func openSettings() {
        if let url = URL(string: UIApplication.openSettingsURLString) {
            UIApplication.shared.open(url)
        }
    }

    /// Mở trang phát hành bằng trình duyệt của máy; ứng dụng không tự gửi yêu cầu mạng nào.
    @objc private func openReleasesPage() {
        if let url = URL(string: "https://github.com/npst6/EnVi/releases/latest") {
            UIApplication.shared.open(url)
        }
    }
}
