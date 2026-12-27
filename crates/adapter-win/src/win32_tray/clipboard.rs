// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Xử lý dán Clipboard tạm ẩn khỏi Win+V/Cloud cho chế độ Điều khiển từ xa `Gõ trực tiếp`.

/// Đẩy từ có dấu sang cửa sổ Remote Desktop (Chrome Remote Desktop / RustDesk / AnyDesk / TeamViewer)
/// khi máy bị điều khiển không có bộ gõ và người dùng chọn `Gõ trực tiếp`:
/// gửi Backspace ngay trên hook (0ms), rồi ghi Clipboard ẩn khỏi Win+V + gửi Ctrl+V + khôi phục đa định dạng ở luồng nền.
fn send_remote_transient_clipboard(
    fg: *mut c_void,
    backspaces: usize,
    text: &str,
) -> Result<(), u32> {
    if backspaces > 0 {
        send_backspaces_and_unicode(fg, backspaces, "", false)?;
    }
    static CLIP_TX: std::sync::OnceLock<std::sync::mpsc::Sender<String>> =
        std::sync::OnceLock::new();
    let tx = CLIP_TX.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let _ = std::thread::Builder::new()
            .name("envi-remote-clip".to_owned())
            .spawn(move || {
                while let Ok(mut payload) = rx.recv() {
                    // Gộp nhanh các chữ tới liền trong hàng đợi (FIFO) để không dán đè nhau khi gõ nhanh.
                    while let Ok(next) = rx.try_recv() {
                        payload.push_str(&next);
                    }
                    let owner = TRAY_HWND_G.load(Ordering::Acquire) as *mut c_void;
                    // SAFETY: Mở Clipboard gắn chủ sở hữu `owner` (HWND khay EnVi) đúng chuẩn MSDN
                    // để `EmptyClipboard()` + `SetClipboardData()` không thất bại.
                    let (prev_formats, expected_seq) = unsafe {
                        if OpenClipboard(owner) == 0 {
                            continue;
                        }
                        let mut saved: Vec<(u32, Vec<u8>)> = Vec::new();
                        let mut total_bytes = 0usize;
                        let mut fmt = EnumClipboardFormats(0);
                        while fmt != 0 && saved.len() < 16 {
                            let is_hglobal_fmt =
                                matches!(fmt, 1 | 7 | 8 | 13 | 15 | 17) || fmt >= 0xC000;
                            if is_hglobal_fmt {
                                let h_data = GetClipboardData(fmt);
                                if !h_data.is_null() {
                                    let bytes = GlobalSize(h_data);
                                    if bytes > 0
                                        && bytes <= 4 * 1024 * 1024
                                        && total_bytes + bytes <= 8 * 1024 * 1024
                                    {
                                        let p = GlobalLock(h_data).cast::<u8>();
                                        if !p.is_null() {
                                            saved.push((
                                                fmt,
                                                std::slice::from_raw_parts(p, bytes).to_vec(),
                                            ));
                                            total_bytes += bytes;
                                            let _ = GlobalUnlock(h_data);
                                        }
                                    }
                                }
                            }
                            fmt = EnumClipboardFormats(fmt);
                        }
                        let _ = write_transient_unicode_clipboard(&payload);
                        let _ = CloseClipboard();
                        (saved, GetClipboardSequenceNumber())
                    };
                    std::thread::sleep(std::time::Duration::from_millis(25));
                    send_ctrl_v_paste();
                    std::thread::sleep(std::time::Duration::from_millis(120));
                    // Chỉ khôi phục nếu người dùng chưa tự Copy nội dung mới trong lúc chờ (đồng bộ với macOS).
                    if !prev_formats.is_empty()
                        && unsafe { GetClipboardSequenceNumber() } == expected_seq
                    {
                        // SAFETY: Khôi phục toàn bộ định dạng Clipboard gốc (ảnh, file, HTML, RTF, chữ).
                        unsafe {
                            if OpenClipboard(owner) != 0 {
                                let _ = EmptyClipboard();
                                for (fmt, bytes) in prev_formats {
                                    let h_mem = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
                                    if !h_mem.is_null() {
                                        let dst = GlobalLock(h_mem).cast::<u8>();
                                        if !dst.is_null() {
                                            ptr::copy_nonoverlapping(
                                                bytes.as_ptr(),
                                                dst,
                                                bytes.len(),
                                            );
                                            let _ = GlobalUnlock(h_mem);
                                            if SetClipboardData(fmt, h_mem).is_null() {
                                                let _ = GlobalFree(h_mem);
                                            }
                                        } else {
                                            let _ = GlobalFree(h_mem);
                                        }
                                    }
                                }
                                let _ = CloseClipboard();
                            }
                        }
                    }
                }
            });
        tx
    });
    let _ = tx.send(text.to_owned());
    Ok(())
}

/// Ghi chuỗi UTF-16 vào Clipboard đang mở và tắt lưu vào lịch sử Win+V / Cloud Clipboard.
/// SAFETY: Chỉ gọi giữa `OpenClipboard` thành công và `CloseClipboard`.
unsafe fn write_transient_unicode_clipboard(text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let h_mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * size_of::<u16>());
    if h_mem.is_null() {
        return false;
    }
    let dst = GlobalLock(h_mem).cast::<u16>();
    if dst.is_null() {
        let _ = GlobalFree(h_mem);
        return false;
    }
    ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
    let _ = GlobalUnlock(h_mem);
    let _ = EmptyClipboard();
    if SetClipboardData(CF_UNICODETEXT, h_mem).is_null() {
        let _ = GlobalFree(h_mem);
        return false;
    }
    for fmt_name in ["CanIncludeInClipboardHistory", "CanUploadToCloudClipboard"] {
        let w_fmt = to_wide_null(fmt_name);
        let fmt_id = RegisterClipboardFormatW(w_fmt.as_ptr());
        if fmt_id != 0 {
            let h_flag = GlobalAlloc(GMEM_MOVEABLE, 4);
            if !h_flag.is_null() {
                let p = GlobalLock(h_flag).cast::<u32>();
                if !p.is_null() {
                    *p = 0;
                    let _ = GlobalUnlock(h_flag);
                    if SetClipboardData(fmt_id, h_flag).is_null() {
                        let _ = GlobalFree(h_flag);
                    }
                } else {
                    let _ = GlobalFree(h_flag);
                }
            }
        }
    }
    true
}

fn send_ctrl_v_paste() {
    let tag = synthetic_tag();
    let make = |vk: u16, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        u: INPUT_UNION {
            ki: KEYBDINPUT {
                w_vk: vk,
                w_scan: 0,
                dw_flags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dw_extra_info: tag,
            },
        },
    };
    let inputs = [
        make(VK_CONTROL as u16, false),
        make(0x56, false),
        make(0x56, true),
        make(VK_CONTROL as u16, true),
    ];
    // SAFETY: Mảng `inputs` hợp lệ và có độ dài đúng 4 phần tử.
    unsafe {
        let _ = SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        );
    }
}
