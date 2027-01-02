// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Phím tắt toàn cục, chuyển trạng thái Việt–Anh theo ứng dụng và cài/gỡ hook Win32.

/// Xử lý phím tắt toàn cục (Panic Reset, lưu báo lỗi, phím tiện ích Clipboard/Cài đặt).
/// Trả `true` nếu phím đã được tiêu thụ để không lọt sang ứng dụng đang mở.
fn try_handle_global_shortcut(vk_code: u32, ctrl: bool, alt: bool, shift: bool) -> bool {
    // Thoát 0 ns cho 99,9% phím thường: mọi phím tắt toàn cục đều bắt buộc có Ctrl.
    // TUYỆT ĐỐI không gọi `adopt_foreground_app` (`OpenProcess`/`GetWindowTextW`) trước khi
    // xác định đúng tổ hợp phím tắt, nếu không luồng hook `WH_KEYBOARD_LL` sẽ bị đơ khi điều khiển từ xa!
    if !ctrl {
        return false;
    }
    let vk16 = vk_code as u16;
    // Instant Panic Reset: Ctrl + Alt + Esc clears any stuck composing buffer
    if alt && !shift && vk16 == VK_ESCAPE {
        HOST.with(|cell| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                if let Some(st) = guard.as_mut() {
                    st.session.reset_word();
                    st.last_title_check_ms = 0;
                }
            }
        });
        return true;
    }

    // Ctrl + Alt + L: lưu đoạn vừa gõ. Chừa Alt phải vì AltGr + L là chữ "ł" của bàn phím Ba Lan.
    let is_save_typing = alt && !shift && vk16 == VK_L && unsafe { GetAsyncKeyState(VK_RMENU) } >= 0;
    // Familiar global utility shortcuts (dispatched asynchronously via PostMessageW
    // so the WH_KEYBOARD_LL hook returns in <0.05ms):
    // - Ctrl + Shift + F5: Open Settings window
    // - Ctrl + Shift + F6: Quick-convert Clipboard (TCVN3/VNI/NFD -> Unicode NFC)
    // - Ctrl + Shift + F9: Quick-strip Vietnamese diacritics in Clipboard
    let util_cmd = if shift && !alt {
        match vk16 {
            VK_F5 => Some(IDM_SETTINGS),
            VK_F6 => Some(IDM_CLIP_AUTO_UNI),
            VK_F9 => Some(IDM_CLIP_STRIP),
            _ => None,
        }
    } else {
        None
    };
    if !is_save_typing && util_cmd.is_none() {
        return false;
    }

    // Nhường phím tắt toàn cục (Ctrl+Alt+L, Ctrl+Shift+F5/F6/F9) cho ứng dụng bỏ qua & phiên điều khiển từ xa.
    let yield_app = HOST.with(|cell| {
        cell.try_borrow_mut()
            .ok()
            .and_then(|mut g| {
                g.as_mut().map(|st| {
                    adopt_foreground_app(st);
                    yields_to_remote(st) || st.last_fg_bypassed
                })
            })
            .unwrap_or(false)
    });
    if yield_app {
        return false;
    }

    if is_save_typing {
        let tray_hwnd = TRAY_HWND_G.load(Ordering::Acquire) as *mut c_void;
        // SAFETY: tray_hwnd do chính app tạo; PostMessageW chịu được HWND đã hủy.
        unsafe {
            let _ = PostMessageW(tray_hwnd, WM_COMMAND, IDM_SAVE_TYPING, 0);
        }
        return true;
    }

    if let Some(cmd) = util_cmd {
        let tray_hwnd = TRAY_HWND_G.load(Ordering::Acquire) as *mut c_void;
        if !tray_hwnd.is_null() {
            // SAFETY: tray_hwnd do chính app tạo; PostMessageW chịu được HWND đã hủy.
            unsafe {
                let _ = PostMessageW(tray_hwnd, WM_COMMAND, cmd, 0);
            }
        }
        return true;
    }

    false
}

/// Đang điều khiển máy khác: phím chuyển là của máy kia, đổi cả hai bên thì lệch nhau.
fn yields_to_remote(st: &HostState) -> bool {
    st.current_cfg.remote_policy == ime_protocol::RemoteCommitPolicy::PassThroughToRemote
        && (st.last_fg_remote || crate::is_remote_win_process(&st.last_proc_name))
}

/// Đổi Việt/Anh cho app đang gõ (chỉ đẩy tin nhắn cập nhật khay bất đồng bộ để không chặn hook).
fn flip_vietnamese(st: &mut HostState) {
    st.vietnamese_enabled = !st.vietnamese_enabled;
    st.session.reset_word();
    if !st.last_proc_name.is_empty() {
        st.per_app_enabled
            .insert(st.last_proc_name.clone(), st.vietnamese_enabled);
    }
    sound_the_switch(st.vietnamese_enabled);
    post_tray_sync(st.hwnd);
    if !st.hwnd.is_null() {
        // SAFETY: `st.hwnd` là cửa sổ khay của EnVi; PostMessageW bất đồng bộ 0 µs trên hook.
        unsafe {
            let _ = PostMessageW(st.hwnd, WM_COMMAND, IDM_HUD_FLASH, 0);
        }
    }
}

static LAST_LAYOUT_SWITCH_TICK: AtomicU32 = AtomicU32::new(0);

/// Chủ dự án chốt 02/01/2027: bật "tự tắt bộ gõ khác" thì tắt cả bộ gõ tiếng Việt có sẵn của
/// Windows, vì hai bộ gõ cùng bỏ dấu sẽ ra chữ lặp. Xin cửa sổ đang gõ đổi sang bố cục Latin.
/// Trả về `true` khi cửa sổ còn ở bố cục tiếng Việt: phím này để nguyên cho Windows xử lý.
/// UNVERIFIED_ON_HOST: mới kiểm biên dịch và hàm chọn bố cục, chưa gõ trên máy Windows thật.
fn leave_vietnamese_layout(fg: *mut c_void, hkl: usize) -> bool {
    const WM_INPUTLANGCHANGEREQUEST: u32 = 0x0050;
    // "00000409": bố cục US, nạp khi máy không còn bố cục Latin nào khác.
    const EN_US: [u16; 9] = [0x30, 0x30, 0x30, 0x30, 0x30, 0x34, 0x30, 0x39, 0];
    if !envi_runtime::is_vietnamese_layout(hkl) || !QUIT_RIVALS.load(Ordering::Relaxed) {
        return false;
    }
    // SAFETY: bộ đệm 16 phần tử đúng cỡ đã khai; chuỗi KLID kết thúc bằng 0; PostMessageW
    // không chặn và chịu được cửa sổ đã hủy.
    unsafe {
        let now = GetTickCount();
        // Ứng dụng cần một nhịp để đổi bố cục: không xin lại ở mỗi phím.
        if now.wrapping_sub(LAST_LAYOUT_SWITCH_TICK.load(Ordering::Relaxed)) < 500 {
            return true;
        }
        LAST_LAYOUT_SWITCH_TICK.store(now, Ordering::Relaxed);
        let mut list = [ptr::null_mut::<c_void>(); 16];
        let count = GetKeyboardLayoutList(16, list.as_mut_ptr()).clamp(0, 16) as usize;
        let handles = list.map(|layout| layout as usize);
        let target = envi_runtime::pick_replacement_layout(&handles[..count]).or_else(|| {
            let loaded = LoadKeyboardLayoutW(EN_US.as_ptr(), 0) as usize;
            (loaded != 0).then_some(loaded)
        });
        if let Some(layout) = target {
            let _ = PostMessageW(fg, WM_INPUTLANGCHANGEREQUEST, 0, layout as isize);
        }
    }
    true
}

static KB_HOOK: AtomicUsize = AtomicUsize::new(0);
static MOUSE_HOOK: AtomicUsize = AtomicUsize::new(0);
static LAST_HOOK_TICK: AtomicU32 = AtomicU32::new(0);
/// Nhịp riêng của hook chuột: gộp chung thì rê chuột che mất việc hook bàn phím đã chết.
static LAST_MOUSE_HOOK_TICK: AtomicU32 = AtomicU32::new(0);

fn hook_heartbeat() {
    // SAFETY: GetTickCount không nhận tham số.
    LAST_HOOK_TICK.store(unsafe { GetTickCount() }, Ordering::Relaxed);
}

fn mouse_heartbeat() {
    // SAFETY: GetTickCount không nhận tham số.
    LAST_MOUSE_HOOK_TICK.store(unsafe { GetTickCount() }, Ordering::Relaxed);
}

fn keyboard_hook_looks_dead(last_input_tick: u32) -> bool {
    envi_runtime::keyboard_hook_looks_dead(
        last_input_tick,
        LAST_HOOK_TICK.load(Ordering::Relaxed),
        LAST_MOUSE_HOOK_TICK.load(Ordering::Relaxed),
    )
}

/// Gỡ (nếu có) rồi cài lại hai hook; phải chạy trên luồng bơm thông điệp.
fn install_hooks() {
    let pairs: [(
        &AtomicUsize,
        i32,
        unsafe extern "system" fn(i32, usize, isize) -> isize,
    ); 2] = [
        (&KB_HOOK, WH_KEYBOARD_LL, ll_keyboard_proc),
        (&MOUSE_HOOK, WH_MOUSE_LL, ll_mouse_proc),
    ];
    for (slot, id, callback) in pairs {
        // SAFETY: handle trong slot do chính hàm này tạo; callback sống suốt chương trình.
        unsafe {
            let old = slot.swap(0, Ordering::Relaxed);
            if old != 0 {
                let _ = UnhookWindowsHookEx(old as *mut c_void);
            }
            let new = SetWindowsHookExW(id, callback, ptr::null_mut(), 0);
            slot.store(new as usize, Ordering::Relaxed);
        }
    }
    // Phím gõ lúc hook chết không được ghi lại: từ đang nhớ và phím đang giữ đều có thể sai.
    HOST.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            if let Some(st) = guard.as_mut() {
                st.session.reset_word();
                st.key_is_down = [false; 256];
            }
        }
    });
    hook_heartbeat();
    mouse_heartbeat();
}
