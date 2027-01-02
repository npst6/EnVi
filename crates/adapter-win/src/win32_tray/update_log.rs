// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Nhật ký sự kiện trên máy (update.log), câu báo cho người dùng và thời gian máy rảnh.
// Tách khỏi updater.rs ngày 02/01/2027 để tệp đó không vượt trần 800 dòng.

/// Ghi một dòng vào `update.log` cạnh `config.json`. Không gửi đi đâu.
/// Rà soát 02/01/2027: trước đây mỗi lần ghi đè cả tệp nên dòng lỗi bị dòng sau xóa mất; nay ghi nối
/// tiếp, tệp chạm trần thì bỏ nửa cũ (`host_policy::append_log_line`).
fn write_update_log(line: &str) {
    if let Some(dir) = win_config_path().as_ref().and_then(|p| p.parent()) {
        let _ = crate::host_policy::append_log_line(
            &dir.join("update.log"),
            &format!(
                "unix={} EnVi v{} {line}",
                now_unix_secs(),
                env!("CARGO_PKG_VERSION")
            ),
            crate::host_policy::EVENT_LOG_CAP_BYTES,
        );
    }
}

/// Không bật thông báo Windows làm phiền: chỉ hiện chữ nhỏ trong Cài đặt nếu đang mở.
fn notify(text: &str) {
    let _ = settings::show_status(text);
}

/// Trả lời thao tác của người dùng: chỉ hiện ngay trong cửa sổ Cài đặt khi đang mở (0 balloon).
fn tell(text: &str) {
    let _ = settings::show_status(text);
}

/// Thời gian từ lần bấm phím hay chuột gần nhất.
fn idle_ms() -> u32 {
    let mut info = LASTINPUTINFO {
        cb_size: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dw_time: 0,
    };
    // SAFETY: info là con trỏ ra hợp lệ, cb_size đúng kích thước; GetTickCount không nhận tham số.
    unsafe {
        if GetLastInputInfo(&mut info) == 0 {
            return 0;
        }
        GetTickCount().wrapping_sub(info.dw_time)
    }
}
