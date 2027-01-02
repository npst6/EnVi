// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

import Foundation

/// Mục "Mở cùng macOS": tệp LaunchAgent và lệnh `launchctl` đi kèm.
///
/// Trước 02/01/2027 tắt mục này chỉ xóa tệp, job đã nạp vẫn sống tới lúc đăng xuất; và đường dẫn ghi cứng
/// `/Applications` nên bản đặt ở `~/Applications` đăng ký xong không bao giờ tự mở.
enum LaunchAgent {
    static let label = "io.github.npst6.EnVi"
    static let installedExecutable = "/Applications/EnVi.app/Contents/MacOS/EnVi"

    /// Tệp chạy sẽ ghi vào LaunchAgent. Bản chạy từ ổ DMG, thư mục tạm hoặc chỗ macOS cách ly thì lần đăng
    /// nhập sau không còn ở đó, nên dùng chỗ cài chuẩn.
    static func executable(bundlePath: String, executablePath: String?) -> String {
        let transient = ["/AppTranslocation/", "/Volumes/", "/private/var/", "/var/folders/", "/tmp/"]
        guard let path = executablePath, bundlePath.hasSuffix(".app"), path.hasPrefix(bundlePath + "/"),
              !transient.contains(where: { bundlePath.contains($0) }) else { return installedExecutable }
        return path
    }

    static func plist(executable: String) -> [String: Any] {
        [
            "Label": label,
            "ProgramArguments": [executable],
            "RunAtLoad": true,
            "KeepAlive": ["SuccessfulExit": false],
        ]
    }

    /// launchd đặt `XPC_SERVICE_NAME` bằng nhãn job cho tiến trình do job khởi chạy; mở từ Finder thì biến
    /// này có dạng `application.<mã app>…` (đã xem trên máy thật 02/01/2027).
    static func isRunningAsJob(xpcServiceName: String?) -> Bool {
        xpcServiceName == label
    }

    /// Gỡ job ngay khi tắt mục khởi động, trừ khi chính EnVi đang chạy dưới job đó: `bootout` sẽ giết luôn
    /// EnVi và đóng cửa sổ Cài đặt người dùng đang bấm. Khi ấy tệp đã xóa là đủ, job tự mất lúc đăng xuất.
    static func shouldBootout(enabling: Bool, runningAsJob: Bool) -> Bool {
        !enabling && !runningAsJob
    }

    static func bootoutArguments(uid: UInt32) -> [String] {
        ["bootout", "gui/\(uid)/\(label)"]
    }
}
