// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Việc chậm (ghi cấu hình có DPAPI, chuyển mã Clipboard) chạy ngoài luồng bắt phím.
//
// Rà soát 02/01/2027 (mục 2 và 7): bộ bắt phím, bộ bắt chuột, khay và cửa sổ Cài đặt chung một luồng,
// nên mỗi lần đọc/ghi đĩa ở đó làm chậm phím của cả máy. Chưa tách hẳn luồng; chỉ dời việc rõ ràng chậm.

type ConfigEdit = Box<dyn FnOnce(&mut envi_runtime::EnViRuntimeConfig) -> bool + Send>;

/// Gửi một lệnh cho cửa sổ khay mà không chờ; gọi được từ mọi luồng.
fn post_tray_command(command: usize) {
    let tray = TRAY_HWND_G.load(Ordering::Acquire) as *mut c_void;
    if !tray.is_null() {
        // SAFETY: HWND do chính EnVi tạo; PostMessageW không chặn và chịu được cửa sổ đã hủy.
        unsafe {
            let _ = PostMessageW(tray, WM_COMMAND, command, 0);
        }
    }
}

/// Xếp một thay đổi cấu hình vào hàng chờ của luồng ghi duy nhất. Không chờ nên gọi được ngay trong
/// bộ bắt phím. Thay đổi được ghi đúng thứ tự xếp hàng và đi qua cùng khóa với cửa sổ Cài đặt
/// (`win32_secret::save_change_if`), nên không nơi nào ghi đè mất thay đổi của nơi khác.
/// `edit` trả về `false` khi không có gì đổi thì không ghi đĩa.
/// UNVERIFIED_ON_HOST: mới kiểm biên dịch cho Windows.
fn queue_config_change(
    edit: impl FnOnce(&mut envi_runtime::EnViRuntimeConfig) -> bool + Send + 'static,
) {
    static QUEUE: std::sync::OnceLock<Option<std::sync::mpsc::Sender<ConfigEdit>>> =
        std::sync::OnceLock::new();
    let queue = QUEUE.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<ConfigEdit>();
        std::thread::Builder::new()
            .name("envi-config-save".to_owned())
            .spawn(move || {
                lower_background_thread_priority();
                while let Ok(edit) = rx.recv() {
                    let Some(path) = win_config_path() else {
                        continue;
                    };
                    // `edit` là mã của nơi gọi: nó panic thì chỉ mất thay đổi đó, luồng ghi vẫn sống.
                    let saved = catch_unwind(AssertUnwindSafe(|| {
                        win32_secret::save_change_if(&path, edit)
                    }));
                    match saved {
                        Ok(Ok(_)) => post_tray_command(IDM_CONFIG_SAVED),
                        Ok(Err(e)) => write_update_log(&format!("LỖI lưu cấu hình: {e}")),
                        Err(_) => write_update_log("LỖI lưu cấu hình: thay đổi dừng vì lỗi bất ngờ"),
                    }
                }
            })
            .ok()
            .map(|_| tx)
    });
    let queued = queue
        .as_ref()
        .is_some_and(|tx| tx.send(Box::new(edit)).is_ok());
    if !queued {
        write_update_log("LỖI lưu cấu hình: không có luồng ghi, thay đổi chỉ còn trong RAM");
    }
}

/// Chuyển mã Clipboard ở luồng riêng: văn bản tới 2 triệu ký tự mất hàng trăm ms, không được chạy
/// trên luồng bắt phím. Đang chuyển dở thì bỏ qua lần bấm mới.
/// UNVERIFIED_ON_HOST: mới kiểm biên dịch cho Windows.
fn spawn_clipboard_conversion(hwnd: *mut c_void, mode: u8) {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    let owner = hwnd as usize;
    let spawned = std::thread::Builder::new()
        .name("envi-clip-convert".to_owned())
        .spawn(move || {
            let _ = catch_unwind(|| convert_clipboard_charset(owner as *mut c_void, mode));
            BUSY.store(false, Ordering::Release);
        });
    if spawned.is_err() {
        BUSY.store(false, Ordering::Release);
    }
}
