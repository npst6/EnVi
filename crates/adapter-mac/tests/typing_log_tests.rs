//! Đoạn gõ lưu để tra lỗi: đúng phím, đúng chữ, và KHÔNG bao giờ giữ lại gì quanh ô mật khẩu.

use std::cell::Cell;
use std::rc::Rc;

use adapter_mac::imk_controller::{MacImkSession, MacKeyEvent, KVK_DELETE, KVK_SPACE};
use adapter_mac::secure_input::SecureInputDetector;
use ime_protocol::LayoutConfig;

#[derive(Debug, Clone, Default)]
struct Password(Rc<Cell<bool>>);

impl SecureInputDetector for Password {
    fn is_secure_input_enabled(&self) -> bool {
        self.0.get()
    }
}

fn press(s: &mut MacImkSession<Password>, keys: &str) {
    for ch in keys.chars() {
        let key_code = match ch {
            ' ' => KVK_SPACE,
            '<' => KVK_DELETE,
            _ => 0,
        };
        let _ = s.handle_key(&MacKeyEvent {
            key_code,
            modifier_flags: 0,
            unicode_char: (ch != '<').then_some(ch),
            timestamp_ms: 0,
            rtt_ms: 0,
            is_synthetic: false,
        });
    }
}

fn session(password: &Password) -> MacImkSession<Password> {
    let mut s = MacImkSession::with_detector(LayoutConfig::default(), password.clone());
    s.set_legacy_inject_mode(true);
    s
}

#[test]
fn log_replays_what_the_user_saw() {
    let mut s = session(&Password::default());
    press(&mut s, "tieengs vieetj<t ");
    assert_eq!(
        s.typing_report(),
        "phím: \"tieengs vieetj<t \"\nchữ:  \"tiếng việt \"\n"
    );
    s.clear_typing_log();
    assert_eq!(s.typing_report(), "");
}

#[test]
fn password_field_wipes_the_log_and_is_never_recorded() {
    let password = Password::default();
    let mut s = session(&password);
    press(&mut s, "chao ");
    password.0.set(true);
    press(&mut s, "matkhau");
    assert_eq!(s.typing_report(), "");
    password.0.set(false);
    press(&mut s, "a");
    assert_eq!(s.typing_report(), "phím: \"a\"\nchữ:  \"a\"\n");
}

/// Tiêu đề tab trình duyệt đổi giữa từ thì app Mac nạp lại đúng cấu hình cũ: từ đang gõ không được mất.
#[test]
fn reloading_the_same_config_keeps_the_word_being_typed() {
    let mut s = session(&Password::default());
    press(&mut s, "tieeng");
    let same = s.engine().config().clone();
    s.set_config(same);
    press(&mut s, "s ");
    assert!(
        s.typing_report().contains("chữ:  \"tiếng \""),
        "{}",
        s.typing_report()
    );
}

/// Tệp đoạn gõ chứa chữ thật: cửa FFI mà app Mac gọi phải xóa đúng tệp quá 7 ngày, chịu được NULL.
#[test]
#[allow(unsafe_code)]
fn ffi_prunes_only_expired_typing_reports() {
    use adapter_mac::ffi::envi_mac_prune_typing_reports;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let dir = std::env::temp_dir().join(format!("envi-mac-prune-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(&dir).is_ok());
    let old = dir.join(format!("loi-{}.txt", now - 8 * 24 * 3600));
    let fresh = dir.join(format!("loi-{}.txt", now - 3600));
    assert!(std::fs::write(&old, "x").is_ok() && std::fs::write(&fresh, "x").is_ok());
    let c_dir = std::ffi::CString::new(dir.to_string_lossy().as_bytes()).unwrap_or_default();
    // SAFETY: chuỗi C hợp lệ sống suốt lời gọi; NULL là đầu vào được phép.
    unsafe {
        assert_eq!(envi_mac_prune_typing_reports(std::ptr::null()), 0);
        assert_eq!(envi_mac_prune_typing_reports(c_dir.as_ptr()), 1);
    }
    assert!(!old.exists() && fresh.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Rà soát 02/01/2027: từ tự học chỉ Windows ghi xuống đĩa. Cửa FFI này để app Mac lấy các từ mới
/// học và lưu vào `neverAccentWords`; mỗi từ chỉ được trả ra một lần.
#[test]
#[allow(unsafe_code)]
fn ffi_hands_over_newly_learned_words_exactly_once() {
    use adapter_mac::ffi::{
        envi_mac_free, envi_mac_free_string, envi_mac_handle_key, envi_mac_new,
        envi_mac_set_legacy_mode, envi_mac_take_learned_words,
    };
    use std::ffi::CStr;
    let handle = envi_mac_new(0, 1);
    // SAFETY: tay cầm vừa tạo, dùng trên một luồng, chuỗi trả về được giải phóng đúng một lần.
    unsafe {
        envi_mac_set_legacy_mode(handle, 1);
        assert!(envi_mac_take_learned_words(handle).is_null());
        let mut t = 0u64;
        for _ in 0..3 {
            for ch in "tunss ".chars() {
                t += 20;
                let key_code = if ch == ' ' { KVK_SPACE } else { 0 };
                let res = envi_mac_handle_key(handle, key_code, 0, ch as u32, t, 1, 0);
                envi_mac_free_string(res.text_utf8);
            }
        }
        let words = envi_mac_take_learned_words(handle);
        assert!(!words.is_null());
        assert_eq!(CStr::from_ptr(words).to_string_lossy(), "tuns");
        envi_mac_free_string(words);
        assert!(envi_mac_take_learned_words(handle).is_null());
        assert!(envi_mac_take_learned_words(std::ptr::null_mut()).is_null());
        envi_mac_free(handle);
    }
}
