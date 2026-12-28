// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Xử lý dán Clipboard tạm ẩn khỏi Win+V/Cloud cho chế độ Điều khiển từ xa `Gõ trực tiếp`.

struct RemotePasteItem {
    text: String,
    trailing_vk: Option<u16>,
    cursor_left: usize,
}

/// Đẩy từ có dấu sang cửa sổ Remote Desktop (Chrome Remote Desktop / RustDesk / AnyDesk / TeamViewer)
/// khi máy bị điều khiển không có bộ gõ và người dùng chọn `Gõ trực tiếp`:
/// gửi Backspace ngay trên hook (0ms), rồi ghi Clipboard ẩn khỏi Win+V + gửi Ctrl+V + Enter/Tab/Left
/// + khôi phục đa định dạng tuần tự ở luồng nền (thử lại `OpenClipboard` tối đa 5 lần nếu tạm bận).
fn send_remote_transient_clipboard(
    fg: *mut c_void,
    backspaces: usize,
    text: &str,
    trailing_vk: Option<u16>,
    cursor_left: usize,
) -> Result<(), u32> {
    if backspaces > 0 {
        send_backspaces_and_unicode(fg, backspaces, "", false)?;
    }
    static CLIP_TX: std::sync::OnceLock<std::sync::mpsc::Sender<RemotePasteItem>> =
        std::sync::OnceLock::new();
    let tx = CLIP_TX.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<RemotePasteItem>();
        let _ = std::thread::Builder::new()
            .name("envi-remote-clip".to_owned())
            .spawn(move || {
                let mut pending: std::collections::VecDeque<RemotePasteItem> =
                    std::collections::VecDeque::new();
                loop {
                    let mut item = match pending.pop_front() {
                        Some(it) => it,
                        None => match rx.recv() {
                            Ok(it) => it,
                            Err(_) => break,
                        },
                    };
                    // Gộp nhanh các chữ thuần liên tiếp; dừng gộp nếu có Enter/Tab hoặc `{cursor}` để giữ đúng thứ tự.
                    while item.trailing_vk.is_none() && item.cursor_left == 0 {
                        match rx.try_recv() {
                            Ok(next) if next.trailing_vk.is_none() && next.cursor_left == 0 => {
                                item.text.push_str(&next.text);
                            }
                            Ok(next) => {
                                pending.push_back(next);
                                break;
                            }
                            Err(_) => break,
                        }
                    }
                    let owner = TRAY_HWND_G.load(Ordering::Acquire) as *mut c_void;
                    // SAFETY: Mở Clipboard gắn chủ sở hữu `owner` (HWND khay EnVi) đúng chuẩn MSDN,
                    // thử lại tối đa 5 lần (cách 5ms) nếu ứng dụng khác vừa khóa Clipboard thoáng qua.
                    let mut opened = false;
                    for _ in 0..5 {
                        if unsafe { OpenClipboard(owner) } != 0 {
                            opened = true;
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    if !opened {
                        continue;
                    }
                    let (prev_formats, expected_seq) = unsafe {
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
                        let _ = write_transient_unicode_clipboard(&item.text);
                        let _ = CloseClipboard();
                        (saved, GetClipboardSequenceNumber())
                    };
                    std::thread::sleep(std::time::Duration::from_millis(25));
                    send_ctrl_v_paste();
                    if item.trailing_vk.is_some() || item.cursor_left > 0 {
                        std::thread::sleep(std::time::Duration::from_millis(20));
                        if let Some(vk) = item.trailing_vk {
                            send_key_tap(vk);
                        }
                        for _ in 0..item.cursor_left {
                            send_key_tap(VK_LEFT);
                        }
                    }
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
    let _ = tx.send(RemotePasteItem {
        text: text.to_owned(),
        trailing_vk,
        cursor_left,
    });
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
