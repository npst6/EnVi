// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::ffi::{CStr, CString};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use adapter_mac::ffi::{
    envi_mac_focus_changed, envi_mac_free, envi_mac_free_string, envi_mac_handle_key, envi_mac_new,
    envi_mac_report_conflict, EnViMacActionKind,
};
use adapter_mac::imk_controller::{
    KVK_DELETE, KVK_ESCAPE, KVK_SPACE, NS_MOD_CONTROL, NS_MOD_OPTION,
};
use adapter_mac::{
    is_remote_desktop_bundle, is_secure_event_input_enabled, MacImkDirective, MacImkSession,
    MacKeyEvent, SecureInputDetector,
};
use ime_protocol::{ConflictSignal, LayoutConfig, ResetReason};

#[derive(Debug, Clone)]
struct MockSecureInput {
    enabled: Arc<AtomicBool>,
}

impl SecureInputDetector for MockSecureInput {
    fn is_secure_input_enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }
}

fn char_event(ch: char, ts: u64) -> MacKeyEvent {
    MacKeyEvent {
        key_code: 0,
        modifier_flags: 0,
        unicode_char: Some(ch),
        timestamp_ms: ts,
        rtt_ms: 4,
        is_synthetic: false,
    }
}

#[test]
fn imk_session_composes_marked_text_and_commits_on_space() {
    let secure = Arc::new(AtomicBool::new(false));
    let mut session =
        MacImkSession::with_detector(LayoutConfig::default(), MockSecureInput { enabled: secure });
    let epoch = session.on_focus_changed("com.apple.TextEdit", "NSTextView");
    assert_eq!(epoch, 2);

    let mut last = MacImkDirective::PassThrough;
    for (i, ch) in "vieetj".chars().enumerate() {
        last = session.handle_key(&char_event(ch, (i as u64 + 1) * 15));
    }
    assert!(matches!(
        last,
        MacImkDirective::SetMarkedText { ref text, cursor_chars: 4, .. } if text == "việt"
    ));

    // Space commits atomically via InsertText (0 backspaces)
    let commit = session.handle_key(&MacKeyEvent {
        key_code: KVK_SPACE,
        modifier_flags: 0,
        unicode_char: Some(' '),
        timestamp_ms: 200,
        rtt_ms: 4,
        is_synthetic: false,
    });
    assert!(matches!(
        commit,
        MacImkDirective::InsertText { ref text, .. } if text == "việt "
    ));
    assert_eq!(session.current_preedit(), "");
}

#[test]
fn imk_session_respects_secure_event_input_and_focus_epoch_reset() {
    let secure = Arc::new(AtomicBool::new(false));
    let mut session = MacImkSession::with_detector(
        LayoutConfig::default(),
        MockSecureInput {
            enabled: Arc::clone(&secure),
        },
    );
    let _ = session.on_focus_changed("com.apple.Safari", "WKWebView");
    let _ = session.handle_key(&char_event('v', 10));
    let _ = session.handle_key(&char_event('i', 20));
    assert_eq!(session.current_preedit(), "vi");

    // Password field activates macOS Secure Event Input mid-session
    secure.store(true, Ordering::SeqCst);
    let dir = session.handle_key(&char_event('e', 30));
    assert_eq!(dir, MacImkDirective::PassThrough);
    assert_eq!(session.current_preedit(), "");

    // Leaving password field restores normal composition on next focus change
    secure.store(false, Ordering::SeqCst);
    let e2 = session.on_focus_changed("com.apple.Notes", "ICTextView");
    assert!(e2 > 2);
    let dir2 = session.handle_key(&char_event('a', 40));
    assert!(matches!(
        dir2,
        MacImkDirective::SetMarkedText { ref text, .. } if text == "a"
    ));
}

#[test]
fn imk_session_auto_switches_remote_desktop_to_safe_commit_and_handles_hotkeys() {
    assert!(is_remote_desktop_bundle("com.microsoft.rdc.macos"));
    assert!(is_remote_desktop_bundle("com.carriez.rustdesk"));
    assert!(is_remote_desktop_bundle("com.carriez.flutter_hbb"));
    assert!(is_remote_desktop_bundle("com.philandro.anydesk"));
    assert!(is_remote_desktop_bundle("com.custom.RemoteDesktopClient"));
    assert!(!is_remote_desktop_bundle("com.apple.TextEdit"));

    let secure = Arc::new(AtomicBool::new(false));
    let mut session =
        MacImkSession::with_detector(LayoutConfig::default(), MockSecureInput { enabled: secure });
    let _ = session.on_focus_changed("com.microsoft.rdc.macos", "RDPView");

    // Default policy (PassThroughToRemote): yields raw keys so remote host's IME never double-processes
    assert_eq!(
        session.handle_key(&char_event('a', 10)),
        MacImkDirective::PassThrough
    );

    // Opt-in LocalSafeCommit (for clean remote hosts without Vietnamese IME)
    session.set_config(LayoutConfig {
        remote_policy: ime_protocol::RemoteCommitPolicy::LocalSafeCommit,
        ..LayoutConfig::default()
    });

    // In SafeCommit mode, mid-word keystrokes buffer as HandledNoOp until Space emits InsertText
    for (i, ch) in "vieetj".chars().enumerate() {
        let d = session.handle_key(&char_event(ch, (i as u64 + 1) * 10));
        assert_eq!(d, MacImkDirective::HandledNoOp);
    }
    let commit = session.handle_key(&MacKeyEvent {
        key_code: KVK_SPACE,
        modifier_flags: 0,
        unicode_char: Some(' '),
        timestamp_ms: 100,
        rtt_ms: 5,
        is_synthetic: false,
    });
    assert!(matches!(
        commit,
        MacImkDirective::InsertText { ref text, .. } if text == "việt "
    ));

    // Ctrl+Option+Esc triggers PanicReset
    let panic_reset = session.handle_key(&MacKeyEvent {
        key_code: KVK_ESCAPE,
        modifier_flags: NS_MOD_CONTROL | NS_MOD_OPTION,
        unicode_char: None,
        timestamp_ms: 120,
        rtt_ms: 2,
        is_synthetic: false,
    });
    assert!(matches!(
        panic_reset,
        MacImkDirective::UnmarkText {
            reason: ResetReason::PanicHotkey,
            ..
        }
    ));

    // Backspace when buffer empty passes through to OS
    let bs = session.handle_key(&MacKeyEvent {
        key_code: KVK_DELETE,
        modifier_flags: 0,
        unicode_char: None,
        timestamp_ms: 130,
        rtt_ms: 2,
        is_synthetic: false,
    });
    assert_eq!(bs, MacImkDirective::PassThrough);

    // Conflict auto-yields app profile
    let yielded = session.report_conflict(ConflictSignal::DuplicateChar);
    assert!(matches!(
        yielded,
        MacImkDirective::YieldToApp {
            reason: ResetReason::ConflictAutoYield,
            ..
        }
    ));
}

/// Kết quả một phím qua C-ABI ở dạng so sánh được. Rà soát 02/01/2027: các ca cũ chỉ gọi hàm rồi giải
/// phóng chuỗi, không kiểm gì, nên bộ lõi trả sai cũng vẫn xanh.
#[derive(Debug, Clone, PartialEq, Eq)]
struct KeyOutcome {
    kind: EnViMacActionKind,
    text: Option<String>,
    backspaces: usize,
}

fn outcome(kind: EnViMacActionKind, text: Option<&str>, backspaces: usize) -> KeyOutcome {
    KeyOutcome {
        kind,
        text: text.map(str::to_owned),
        backspaces,
    }
}

fn passes() -> KeyOutcome {
    outcome(EnViMacActionKind::PassThrough, None, 0)
}

/// Đọc rồi giải phóng chuỗi do C-ABI trả về.
///
/// # Safety
/// `text` phải là NULL hoặc chuỗi do `adapter-mac` cấp phát và chưa giải phóng.
#[allow(unsafe_code)]
unsafe fn take_text(text: *mut std::ffi::c_char) -> Option<String> {
    if text.is_null() {
        return None;
    }
    // SAFETY: Bên gọi bảo đảm `text` là chuỗi kết thúc NUL còn sống; giải phóng đúng một lần tại đây.
    unsafe {
        let owned = CStr::from_ptr(text).to_string_lossy().into_owned();
        envi_mac_free_string(text);
        Some(owned)
    }
}

/// Gõ một phím qua C-ABI.
///
/// # Safety
/// `handle` phải là tay cầm còn sống từ `envi_mac_new`, dùng trên một luồng.
#[allow(unsafe_code)]
unsafe fn press(
    handle: *mut adapter_mac::ffi::EnViMacHandle,
    key_code: u16,
    scalar: u32,
    timestamp_ms: u64,
    synthetic: u8,
) -> KeyOutcome {
    // SAFETY: Bên gọi bảo đảm `handle` còn sống; chuỗi trả về được `take_text` giải phóng.
    unsafe {
        let res = envi_mac_handle_key(handle, key_code, 0, scalar, timestamp_ms, 2, synthetic);
        KeyOutcome {
            kind: res.kind,
            text: take_text(res.text_utf8),
            backspaces: res.backspaces,
        }
    }
}

/// Gõ cả chuỗi (dấu cách đi bằng mã phím Space), trả kết quả từng phím.
///
/// # Safety
/// Như `press`.
#[allow(unsafe_code)]
unsafe fn type_keys(
    handle: *mut adapter_mac::ffi::EnViMacHandle,
    keys: &str,
    start_ms: u64,
) -> Vec<KeyOutcome> {
    keys.chars()
        .enumerate()
        .map(|(i, ch)| {
            let key_code = if ch == ' ' { KVK_SPACE } else { 0 };
            // SAFETY: Chuyển tiếp đúng điều kiện của `press`.
            unsafe { press(handle, key_code, ch as u32, start_ms + (i as u64) * 15, 0) }
        })
        .collect()
}

#[test]
fn host_carbon_secure_event_input_links_and_executes_cleanly() {
    // Gọi thật `IsSecureEventInputEnabled` của Carbon. Máy đang bật hay tắt khóa bàn phím thì không biết
    // trước, nhưng hai lần hỏi liền nhau (trong 100 ms nhớ đệm) và cảm biến của phiên gõ phải cùng một đáp án.
    adapter_mac::secure_input::invalidate_secure_input_cache();
    let first = is_secure_event_input_enabled();
    assert_eq!(is_secure_event_input_enabled(), first);
    assert_eq!(
        adapter_mac::MacCarbonSecureInput.is_secure_input_enabled(),
        first
    );
}

#[test]
#[allow(unsafe_code)]
fn ffi_c_abi_roundtrip_and_null_pointer_safety() {
    // SAFETY: Testing explicit NULL-pointer guard behavior on all FFI entry points.
    unsafe {
        envi_mac_free(ptr::null_mut());
        envi_mac_free_string(ptr::null_mut());
        assert_eq!(
            envi_mac_focus_changed(ptr::null_mut(), ptr::null(), ptr::null()),
            0
        );
        let null_res = envi_mac_handle_key(ptr::null_mut(), 0, 0, 'a' as u32, 10, 1, 0);
        assert_eq!(null_res.kind, EnViMacActionKind::PassThrough);
        assert!(null_res.text_utf8.is_null());
    }

    let handle = envi_mac_new(0, 1); // Telex, Modern
    assert!(!handle.is_null());

    // Chuỗi C viết thẳng: ca cũ dùng `if let Ok(..)` nên hỏng thì lặng lẽ bỏ qua cả khối kiểm.
    // SAFETY: `handle` còn sống và cả hai chuỗi đều kết thúc NUL.
    let epoch = unsafe {
        envi_mac_focus_changed(
            handle,
            c"com.apple.TextEdit".as_ptr(),
            c"NSTextView".as_ptr(),
        )
    };
    assert_eq!(epoch, 2);

    // Máy đang bị khóa bàn phím (Secure Event Input) thì bộ lõi phải cho mọi phím đi thẳng; không thì
    // "hoaf" phải thành "hoà". Nhánh nào cũng có kiểm, không nhánh nào bỏ qua.
    let secure = is_secure_event_input_enabled();
    let mut last_text = None;
    for (i, ch) in "hoaf".chars().enumerate() {
        // SAFETY: `handle` is live with exclusive single-thread test access.
        let res =
            unsafe { envi_mac_handle_key(handle, 0, 0, ch as u32, (i as u64 + 1) * 10, 3, 0) };
        if secure {
            assert_eq!(res.kind, EnViMacActionKind::PassThrough);
        } else {
            assert_eq!(res.kind, EnViMacActionKind::SetMarkedText);
            assert_eq!(res.focus_epoch, 2);
            assert_eq!(res.seq, i as u64 + 1);
        }
        // SAFETY: Chuỗi do `envi_mac_handle_key` cấp phát, giải phóng một lần trong `take_text`.
        last_text = unsafe { take_text(res.text_utf8) };
    }
    assert_eq!(
        last_text.as_deref(),
        if secure { None } else { Some("hoà") }
    );

    if !secure {
        // SAFETY: `handle` is live; returned string is freed immediately.
        let conflict = unsafe { envi_mac_report_conflict(handle, 1) };
        assert_eq!(conflict.kind, EnViMacActionKind::YieldToApp);
        // Chỉ thị nhường mang mã app để tầng Swift biết app nào bị nhường.
        // SAFETY: Chuỗi của `envi_mac_report_conflict`, giải phóng một lần.
        assert_eq!(
            unsafe { take_text(conflict.text_utf8) }.as_deref(),
            Some("com.apple.TextEdit")
        );
    }

    // SAFETY: `handle` is live and freed exactly once here.
    unsafe { envi_mac_free(handle) };
}

/// Kiểm thử phủ kín toàn bộ 22 hàm C-ABI của `adapter-mac/src/ffi.rs` (cả giá trị hợp lệ lẫn con trỏ NULL).
#[test]
#[allow(unsafe_code)]
fn ffi_full_surface_coverage_and_null_guards() {
    use adapter_mac::ffi::*;
    // SAFETY: Kiểm thử an toàn con trỏ NULL cho toàn bộ điểm vào C-ABI.
    unsafe {
        envi_mac_set_legacy_mode(ptr::null_mut(), 1);
        envi_mac_set_smart_restore(ptr::null_mut(), 1);
        envi_mac_set_config(ptr::null_mut(), 1, 0);
        envi_mac_set_auto_capitalize(ptr::null_mut(), 1);
        envi_mac_set_quick_typing(ptr::null_mut(), 1);
        envi_mac_set_esc_restore_raw(ptr::null_mut(), 1);
        envi_mac_set_output_charset(ptr::null_mut(), 1);
        envi_mac_set_macros_only(ptr::null_mut(), 0);
        envi_mac_set_remote_policy(ptr::null_mut(), 1);
        envi_mac_set_auto_correct(ptr::null_mut(), 1);
        envi_mac_set_w_standalone_u_horn(ptr::null_mut(), 1);
        assert_eq!(envi_mac_take_cursor_left(ptr::null_mut()), 0);
        envi_mac_set_tz_offset_secs(ptr::null_mut(), 25_200);
        envi_mac_set_never_accent_words(ptr::null_mut(), ptr::null());
        envi_mac_clear_macros(ptr::null_mut());
        envi_mac_recall_text(ptr::null_mut(), ptr::null());
        assert_eq!(
            envi_mac_add_macro(ptr::null_mut(), ptr::null(), ptr::null()),
            0
        );
        assert_eq!(envi_mac_is_key_slip(ptr::null_mut(), 0, 10, 1), 0);
        assert!(envi_mac_convert_charset(ptr::null(), 0).is_null());
        assert!(envi_mac_export_diagnostics_json(ptr::null_mut()).is_null());
        assert!(envi_mac_take_typing_report(ptr::null_mut()).is_null());
        let null_conflict = envi_mac_report_conflict(ptr::null_mut(), 1);
        assert_eq!(null_conflict.kind, EnViMacActionKind::PassThrough);
        assert!(null_conflict.text_utf8.is_null());
        assert_eq!(
            envi_mac_verify_update(
                ptr::null(),
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                ptr::null()
            ),
            0
        );
    }

    let h = envi_mac_new(1, 0); // VNI, Classic
    assert!(!h.is_null());
    // Các kiểm về chữ gõ ra chỉ đúng khi máy không bị khóa bàn phím; bị khóa thì mọi phím phải đi thẳng.
    let secure = is_secure_event_input_enabled();
    // SAFETY: `h` hợp lệ, dùng đơn luồng, giải phóng đúng 1 lần ở cuối hàm.
    unsafe {
        envi_mac_set_config(h, 0, 1); // Telex, Modern
        envi_mac_set_legacy_mode(h, 1);
        envi_mac_set_smart_restore(h, 1);
        envi_mac_set_auto_capitalize(h, 0);
        envi_mac_set_quick_typing(h, 0);
        envi_mac_set_esc_restore_raw(h, 1);
        envi_mac_set_output_charset(h, 0);
        envi_mac_set_macros_only(h, 0);
        envi_mac_set_tz_offset_secs(h, 7 * 3600);
        envi_mac_set_never_accent_words(h, c"EnVi\nSonTung".as_ptr());
        assert_eq!(envi_mac_take_cursor_left(h), 0);
        envi_mac_set_remote_policy(h, 0);
        envi_mac_set_auto_correct(h, 1);
        envi_mac_set_w_standalone_u_horn(h, 1);
        assert_eq!(
            envi_mac_focus_changed(h, c"com.apple.TextEdit".as_ptr(), c"NSTextView".as_ptr()),
            2
        );

        // Gõ tắt phải thật sự bung ra, và xóa rồi thì không bung nữa.
        assert_eq!(
            envi_mac_add_macro(h, c"vn".as_ptr(), c"Việt Nam".as_ptr()),
            1
        );
        assert_eq!(
            envi_mac_add_macro(h, c"kg".as_ptr(), c"Kính gửi {cursor},".as_ptr()),
            1
        );
        if secure {
            assert_eq!(type_keys(h, "vn ", 100), vec![passes(), passes(), passes()]);
        } else {
            assert_eq!(
                type_keys(h, "vn ", 100),
                vec![
                    passes(),
                    passes(),
                    outcome(EnViMacActionKind::InsertText, Some("Việt Nam "), 2)
                ]
            );
            assert_eq!(envi_mac_take_cursor_left(h), 0);
            // `{cursor}` bị bỏ khỏi chữ chèn, con trỏ phải lùi qua ", " (2 ký tự) và chỉ báo một lần.
            assert_eq!(
                type_keys(h, "kg ", 200).last(),
                Some(&outcome(
                    EnViMacActionKind::InsertText,
                    Some("Kính gửi , "),
                    2
                ))
            );
            assert_eq!(envi_mac_take_cursor_left(h), 2);
            assert_eq!(envi_mac_take_cursor_left(h), 0);
        }
        envi_mac_clear_macros(h);
        assert_eq!(type_keys(h, "vn ", 300), vec![passes(), passes(), passes()]);

        // Đổi kiểu gõ qua C-ABI phải có tác dụng ngay: VNI "a1" ra "á".
        envi_mac_set_config(h, 1, 1);
        if !secure {
            assert_eq!(
                type_keys(h, "a1 ", 400),
                vec![
                    passes(),
                    outcome(EnViMacActionKind::InsertText, Some("á"), 1),
                    passes()
                ]
            );
        }
        envi_mac_set_config(h, 0, 1);

        // Chuyển mã qua FFI (bỏ dấu mode=4).
        let conv = envi_mac_convert_charset(c"Tiếng Việt".as_ptr(), 4);
        assert_eq!(take_text(conv).as_deref(), Some("Tieng Viet"));

        // Nhớ lại chữ trước con trỏ + kiểm tra chống giữ phím lỡ tay (`is_key_slip`).
        envi_mac_recall_text(h, c"xin chao".as_ptr());
        assert_eq!(envi_mac_is_key_slip(h, 12, 1000, 0), 0);
        assert_eq!(envi_mac_is_key_slip(h, 12, 1100, 1), 1);
        assert_eq!(envi_mac_is_key_slip(h, 12, 2100, 1), 0);

        // Chẩn đoán là mảng JSON và KHÔNG được lộ phím đã gõ: mọi phím ghi là "*".
        let diag = take_text(envi_mac_export_diagnostics_json(h)).unwrap_or_default();
        assert!(diag.starts_with('[') && diag.ends_with(']'), "{diag}");
        if !secure {
            assert!(diag.contains(r#""mode":"LegacyInject""#), "{diag}");
            assert!(diag.contains(r#""key":"*""#), "{diag}");
        }
        assert!(
            !diag.contains("Việt") && !diag.contains(r#""key":"v""#),
            "{diag}"
        );

        // Đoạn gõ lấy ra một lần là hết (không nằm lại trong RAM chờ lần lấy sau).
        let report = take_text(envi_mac_take_typing_report(h));
        if !secure {
            assert!(report.is_some_and(|r| r.contains("Việt Nam")));
        }
        assert!(envi_mac_take_typing_report(h).is_null());

        // Mã xung đột 1–3 là tín hiệu thật: nhường app. Mã 0 và mã lạ không được làm bộ gõ nhường.
        for code in 0..=5u8 {
            let r = envi_mac_report_conflict(h, code);
            let want = if (1..=3).contains(&code) {
                EnViMacActionKind::YieldToApp
            } else {
                EnViMacActionKind::UnmarkText
            };
            assert_eq!(r.kind, want, "conflict code {code}");
            envi_mac_free_string(r.text_utf8);
        }

        // Xác thực chữ ký cập nhật sai -> phải trả 0.
        let sums = b"bad sums";
        let sig = [0u8; 64];
        let zero_sha = CString::new("0".repeat(64));
        assert!(zero_sha.is_ok());
        let zero_sha = zero_sha.unwrap_or_default();
        assert_eq!(
            envi_mac_verify_update(
                c"v1.0.39".as_ptr(),
                sums.as_ptr(),
                sums.len(),
                sig.as_ptr(),
                sig.len(),
                c"EnVi-macos-arm64.dmg".as_ptr(),
                zero_sha.as_ptr()
            ),
            0
        );

        envi_mac_free(h);
    }
}

/// Kiểm thử phủ sâu `imk_controller.rs` + `ffi.rs`: tất cả phím đặc biệt macOS (Return/KeypadEnter/Tab/Esc/Arrows),
/// chế độ LegacyInject + SafeCommit + UnmarkText/InsertText.
#[test]
#[allow(unsafe_code)]
fn mac_ffi_and_controller_exhaustive_keys_and_commit_modes() {
    use adapter_mac::ffi::*;
    let h = envi_mac_new(0, 1);
    assert!(!h.is_null());
    let secure = is_secure_event_input_enabled();
    let insert = |text: &'static str, backspaces: usize| {
        if secure {
            passes()
        } else {
            outcome(EnViMacActionKind::InsertText, Some(text), backspaces)
        }
    };
    // SAFETY: `h` hợp lệ, dùng đơn luồng.
    unsafe {
        envi_mac_set_legacy_mode(h, 1);
        assert_eq!(
            envi_mac_focus_changed(h, c"com.apple.TextEdit".as_ptr(), c"NSTextView".as_ptr()),
            2
        );
        // Chế độ chèn phím: chữ thường đi thẳng, chỉ phím tạo dấu mới xóa-chèn lại đúng số ký tự.
        assert_eq!(
            type_keys(h, "vieetj ", 15),
            vec![
                passes(),
                passes(),
                passes(),
                insert("ê", 1),
                passes(),
                insert("ệt", 2),
                passes()
            ]
        );
        // Return(36), KeypadEnter(76), Tab(48), Delete(51), Esc(53), bốn mũi tên: không phím nào bị nuốt.
        for kc in [36u16, 76, 48, 51, 53, 123, 124, 125, 126] {
            assert_eq!(
                press(h, kc, 0, 200 + u64::from(kc), 0),
                passes(),
                "key {kc}"
            );
        }
        // Phím do chính EnVi bơm (synthetic = 1) không được xử lý lại, kẻo lặp vô hạn.
        let synthetic = press(h, 0, 'a' as u32, 400, 1);
        if !secure {
            assert_eq!(synthetic, outcome(EnViMacActionKind::HandledNoOp, None, 0));
        }

        // Cửa sổ điều khiển từ xa, chế độ "gõ trực tiếp" (1): vẫn đặt dấu tại máy này.
        envi_mac_set_remote_policy(h, 1);
        assert_eq!(
            envi_mac_focus_changed(h, c"com.carriez.rustdesk".as_ptr(), c"NSTextView".as_ptr()),
            3
        );
        assert_eq!(
            type_keys(h, "chaof ", 500),
            vec![
                passes(),
                passes(),
                passes(),
                passes(),
                insert("ào", 2),
                passes()
            ]
        );
        // Chế độ nhường máy từ xa (0, mặc định): không đụng phím nào, kể cả phím tạo dấu.
        envi_mac_set_remote_policy(h, 0);
        assert_eq!(
            envi_mac_focus_changed(h, c"com.carriez.rustdesk".as_ptr(), c"NSTextView".as_ptr()),
            4
        );
        assert_eq!(type_keys(h, "chaof ", 700), vec![passes(); 6]);
        envi_mac_free(h);
    }
}
