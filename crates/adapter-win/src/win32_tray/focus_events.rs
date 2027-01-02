// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Đổi cửa sổ / đổi ô nhập: nạp trạng thái của app đứng trước, công tắc cho mọi app, lưu đoạn vừa gõ.
// Tách khỏi hook.rs ngày 02/01/2027 để tệp hook không vượt trần 800 dòng.

/// Bấm phím tắt ngay sau khi đổi app (chưa gõ chữ nào): lấy trạng thái của app đang đứng trước
/// (kể cả cờ `last_fg_remote` và `last_fg_bypassed`) rồi mới đảo, tránh nuốt/nhường nhầm phím tắt.
/// TUYỆT ĐỐI không gán `st.last_fg_hwnd` ở đây, để phím chữ đầu tiên vẫn thấy `hwnd_changed = true`
/// và gọi `st.session.on_focus_changed(...)` đầy đủ.
fn adopt_foreground_app(st: &mut HostState) {
    // SAFETY: GetForegroundWindow không nhận con trỏ; HWND rỗng được xử lý ở hàm đọc tên.
    let fg = unsafe { GetForegroundWindow() };
    let proc_name = foreground_process_name(fg);
    let is_browser = is_browser_process(&proc_name);
    crate::win32_focus::watch_page(is_browser);
    st.last_fg_is_browser = is_browser;
    st.last_fg_bypassed = envi_runtime::is_auto_bypass_game(&proc_name)
        || st
            .bypass_apps
            .iter()
            .any(|b| b.eq_ignore_ascii_case(&proc_name));
    st.last_fg_remote = if crate::is_remote_win_process(&proc_name) {
        true
    } else if is_browser {
        let title = foreground_window_title(fg);
        envi_runtime::title_is_remote_session(&title)
            || envi_runtime::title_matches_remote_host(&title, &st.remote_hosts)
            || crate::win32_focus::page_is_remote(fg as usize).unwrap_or(false)
    } else {
        false
    };
    if !proc_name.is_empty() && proc_name != st.last_proc_name {
        st.vietnamese_enabled = envi_runtime::vietnamese_for_app(
            st.per_app_enabled.get(&proc_name).copied(),
            st.default_enabled,
        );
        st.last_proc_name = proc_name;
    }
}

/// Công tắc trong Cài đặt: đổi cho mọi app. Không lưu lại, để mở máy lên luôn gõ được tiếng Việt.
fn flip_for_all_apps(st: &mut HostState) {
    st.default_enabled = !st.default_enabled;
    st.per_app_enabled.clear();
    st.vietnamese_enabled = st.default_enabled;
    st.session.reset_word();
    settings::show_enabled(st.default_enabled);
    sound_the_switch(st.default_enabled);
    update_tray_tip(st);
}

fn sound_the_switch(vietnamese: bool) {
    if TOGGLE_SOUND.load(Ordering::Relaxed) {
        crate::win32_sound::play(vietnamese);
    }
}

/// Ghi đoạn vừa gõ ra tệp trên máy, chỉ khi người dùng chủ động bấm. Không gửi đi đâu.
fn save_typing_report(st: &mut HostState) -> bool {
    let report = st.session.take_typing_report();
    let Some(dir) = win_config_path().and_then(|p| Some(p.parent()?.join("loi-go"))) else {
        return false;
    };
    if report.is_empty() || std::fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let body = format!(
        "EnVi {} | {} | method={:?} smartRestore={} autoCorrect={}\n{report}",
        env!("CARGO_PKG_VERSION"),
        st.last_proc_name,
        st.method,
        st.current_cfg.smart_restore,
        st.current_cfg.auto_correct,
    );
    std::fs::write(dir.join(format!("loi-{seconds}.txt")), body).is_ok()
}

/// Đổi cửa sổ (kể cả bằng chuột) thì nạp trạng thái của app đó, để bật/tắt từ khay ghi đúng app.
unsafe extern "system" fn on_foreground_changed(
    _: *mut c_void,
    _: u32,
    hwnd: *mut c_void,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // Cửa sổ mới chưa được dò: coi là "chưa biết" cho tới khi luồng dò trả lời.
        crate::win32_focus::focus_moved();
        // Thanh tác vụ / vùng khay không phải app người dùng đang gõ.
        let class = foreground_class_name(hwnd);
        if matches!(
            class.as_str(),
            "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "NotifyIconOverflowWindow"
                | "TopLevelWindowForOverflowXamlIsland"
        ) {
            return;
        }
        HOST.with(|cell| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                if let Some(st) = guard.as_mut() {
                    let before = st.vietnamese_enabled;
                    // Win+L, UAC: KEYUP rơi vào màn hình bảo mật, không để phím bị coi là đang giữ.
                    st.key_is_down = [false; 256];
                    adopt_foreground_app(st);
                    if st.vietnamese_enabled != before {
                        post_tray_sync(st.hwnd);
                    }
                }
            }
        });
    }));
}

/// Con trỏ sang ô khác trong cùng cửa sổ (`EVENT_OBJECT_FOCUS`).
unsafe extern "system" fn on_focus_changed(
    _: *mut c_void,
    _: u32,
    _: *mut c_void,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    // Rà soát 02/01/2027: hàm gọi ngược của Windows phải chặn panic, và ô vừa đổi là "chưa biết".
    let _ = catch_unwind(crate::win32_focus::focus_moved);
}
