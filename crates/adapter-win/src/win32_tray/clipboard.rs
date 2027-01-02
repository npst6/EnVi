// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Xử lý dán Clipboard tạm ẩn khỏi Win+V/Cloud cho chế độ Điều khiển từ xa `Gõ trực tiếp`.

struct RemotePasteItem {
    /// Cửa sổ đứng trước lúc gõ, để đường dự phòng `SendInput` không chèn nhầm sang cửa sổ khác.
    fg: usize,
    text: String,
    trailing_vk: Option<u16>,
    cursor_left: usize,
}

/// Các định dạng Clipboard của người dùng đã chép ra RAM, để trả lại sau khi dán.
type ClipboardBackup = Vec<(u32, Vec<u8>)>;

/// Đẩy từ có dấu sang cửa sổ Remote Desktop (Chrome Remote Desktop / RustDesk / AnyDesk / TeamViewer)
/// khi máy bị điều khiển không có bộ gõ và người dùng chọn `Gõ trực tiếp`:
/// gửi Backspace ngay trên hook (0ms), rồi ở luồng nền mượn Clipboard (ẩn khỏi Win+V) + gửi Ctrl+V +
/// Enter/Tab/Left + trả lại Clipboard (thử lại `OpenClipboard` tối đa 5 lần nếu tạm bận).
///
/// Rà soát 02/01/2027 (mục 5): chỉ mượn Clipboard khi giữ lại được TRỌN VẸN nội dung người dùng đang
/// chép (`host_policy::plan_clipboard_backup`). Không mở được, không giữ đủ, hoặc không ghi được thì
/// không đụng vào Clipboard mà chèn chữ bằng `SendInput` Unicode, để từ vừa gõ không bị mất.
/// UNVERIFIED_ON_HOST: mới kiểm biên dịch cho Windows và hàm lập kế hoạch.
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
            .spawn(move || serve_remote_pastes(&rx));
        tx
    });
    let item = RemotePasteItem {
        fg: fg as usize,
        text: text.to_owned(),
        trailing_vk,
        cursor_left,
    };
    match tx.send(item) {
        Ok(()) => Ok(()),
        // Luồng dán không còn: chèn thẳng ngay tại đây và báo kết quả thật cho bộ bắt phím.
        Err(std::sync::mpsc::SendError(item)) => type_remote_item_directly(&item),
    }
}

/// Đường dự phòng khi không mượn được Clipboard: chèn chữ bằng `SendInput` Unicode rồi gửi phím theo sau.
fn type_remote_item_directly(item: &RemotePasteItem) -> Result<(), u32> {
    send_backspaces_and_unicode(item.fg as *mut c_void, 0, &item.text, false)?;
    send_remote_trailing_keys(item);
    Ok(())
}

fn send_remote_trailing_keys(item: &RemotePasteItem) {
    if let Some(vk) = item.trailing_vk {
        send_key_tap(vk);
    }
    for _ in 0..item.cursor_left {
        send_key_tap(VK_LEFT);
    }
}

/// Ghi lý do bỏ đường dán vào nhật ký, mỗi lần chạy EnVi chỉ một dòng để không làm đầy tệp.
fn note_clipboard_paste_skipped(reason: &str) {
    static NOTED: AtomicBool = AtomicBool::new(false);
    if !NOTED.swap(true, Ordering::Relaxed) {
        write_update_log(&format!(
            "gõ trực tiếp sang máy từ xa: không mượn Clipboard ({reason}), chèn bằng SendInput"
        ));
    }
}

/// Thân luồng `envi-remote-clip`.
fn serve_remote_pastes(rx: &std::sync::mpsc::Receiver<RemotePasteItem>) {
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
        // Một từ hỏng không được làm chết luồng: các từ sau vẫn phải tới nơi.
        let _ = catch_unwind(AssertUnwindSafe(|| paste_remote_item(&item)));
    }
}

fn paste_remote_item(item: &RemotePasteItem) {
    let owner = TRAY_HWND_G.load(Ordering::Acquire) as *mut c_void;
    let mut opened = false;
    for _ in 0..5 {
        // SAFETY: mở Clipboard gắn chủ sở hữu `owner` (HWND khay EnVi) đúng chuẩn MSDN; thử lại tối đa
        // 5 lần (cách 5ms) nếu ứng dụng khác vừa khóa Clipboard thoáng qua.
        if unsafe { OpenClipboard(owner) } != 0 {
            opened = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    if !opened {
        note_clipboard_paste_skipped("ứng dụng khác đang giữ Clipboard");
        let _ = type_remote_item_directly(item);
        return;
    }
    // SAFETY: Clipboard đang mở bởi luồng này suốt khối; đóng lại ở mọi nhánh trước khi rời khối.
    let borrowed = unsafe {
        match back_up_open_clipboard() {
            Err(reason) => {
                let _ = CloseClipboard();
                Err(reason)
            }
            Ok(saved) => {
                if write_transient_unicode_clipboard(&item.text) {
                    let _ = CloseClipboard();
                    Ok((saved, GetClipboardSequenceNumber()))
                } else {
                    // Ghi hỏng giữa chừng có thể đã làm trống Clipboard: trả lại ngay.
                    put_back_open_clipboard(&saved);
                    let _ = CloseClipboard();
                    Err("không ghi được chữ vào Clipboard".to_owned())
                }
            }
        }
    };
    let (saved, expected_seq) = match borrowed {
        Ok(borrowed) => borrowed,
        Err(reason) => {
            note_clipboard_paste_skipped(&reason);
            let _ = type_remote_item_directly(item);
            return;
        }
    };
    std::thread::sleep(std::time::Duration::from_millis(25));
    send_ctrl_v_paste();
    if item.trailing_vk.is_some() || item.cursor_left > 0 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        send_remote_trailing_keys(item);
    }
    std::thread::sleep(std::time::Duration::from_millis(120));
    // Chỉ trả lại nếu người dùng chưa tự Copy nội dung mới trong lúc chờ (đồng bộ với macOS).
    // SAFETY: chỉ ghi khi `OpenClipboard` thành công, và đóng lại ngay sau đó.
    unsafe {
        if GetClipboardSequenceNumber() == expected_seq && OpenClipboard(owner) != 0 {
            // Trước đó Clipboard trống thì `saved` rỗng: vẫn phải dọn chữ EnVi vừa mượn chỗ.
            put_back_open_clipboard(&saved);
            let _ = CloseClipboard();
        }
    }
}

/// Chép toàn bộ nội dung Clipboard ra RAM; `Err` (kèm lý do) nếu có định dạng không giữ lại được.
///
/// # Safety
/// Chỉ gọi giữa `OpenClipboard` thành công và `CloseClipboard` của cùng luồng.
unsafe fn back_up_open_clipboard() -> Result<ClipboardBackup, String> {
    use crate::host_policy::{
        is_memory_clipboard_format, plan_clipboard_backup, ClipboardBackupPlan, ClipboardFormat,
        MAX_BACKUP_FORMATS,
    };
    let mut seen: Vec<ClipboardFormat> = Vec::new();
    let mut handles: Vec<*mut c_void> = Vec::new();
    // SAFETY: Clipboard đang mở nên liệt kê và lấy tay cầm dữ liệu là hợp lệ; tay cầm do Clipboard sở hữu,
    // chỉ đọc cỡ chứ không giải phóng.
    let mut id = EnumClipboardFormats(0);
    while id != 0 && seen.len() <= MAX_BACKUP_FORMATS {
        let handle = if is_memory_clipboard_format(id) {
            GetClipboardData(id)
        } else {
            ptr::null_mut()
        };
        let bytes = (!handle.is_null()).then(|| GlobalSize(handle));
        seen.push(ClipboardFormat { id, bytes });
        handles.push(handle);
        id = EnumClipboardFormats(id);
    }
    let copy = match plan_clipboard_backup(&seen) {
        ClipboardBackupPlan::Complete { copy } => copy,
        ClipboardBackupPlan::Incomplete { format, gap } => {
            return Err(format!("định dạng {format:#06x} không giữ lại được: {gap:?}"));
        }
    };
    let mut saved = ClipboardBackup::with_capacity(copy.len());
    for (format, handle) in seen.iter().zip(handles) {
        let Some(bytes) = format.bytes.filter(|_| copy.contains(&format.id)) else {
            continue;
        };
        // SAFETY: `handle` khác rỗng (vì có `bytes`) và `GlobalSize` vừa báo khối nhớ dài `bytes` byte;
        // khóa xong mới đọc, đọc xong mở khóa.
        let data = GlobalLock(handle).cast::<u8>();
        if data.is_null() {
            return Err(format!("định dạng {:#06x} không khóa được để chép", format.id));
        }
        saved.push((format.id, std::slice::from_raw_parts(data, bytes).to_vec()));
        let _ = GlobalUnlock(handle);
    }
    Ok(saved)
}

/// Xóa Clipboard rồi đặt lại các định dạng đã chép (ảnh, tệp, HTML, RTF, chữ).
///
/// # Safety
/// Chỉ gọi giữa `OpenClipboard` thành công và `CloseClipboard` của cùng luồng.
unsafe fn put_back_open_clipboard(saved: &[(u32, Vec<u8>)]) {
    let _ = EmptyClipboard();
    for (format, bytes) in saved {
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
        if memory.is_null() {
            continue;
        }
        let target = GlobalLock(memory).cast::<u8>();
        if target.is_null() {
            let _ = GlobalFree(memory);
            continue;
        }
        // SAFETY: khối vừa cấp dài đúng `bytes.len()` byte và không chồng lên `bytes`.
        ptr::copy_nonoverlapping(bytes.as_ptr(), target, bytes.len());
        let _ = GlobalUnlock(memory);
        // Đặt thành công thì Clipboard giữ khối nhớ; thất bại thì ta phải tự giải phóng.
        if SetClipboardData(*format, memory).is_null() {
            let _ = GlobalFree(memory);
        }
    }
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
