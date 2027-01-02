// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Giao diện dò hệ điều hành Windows (kiểm tra ô mật khẩu `ES_PASSWORD` qua `GetGUIThreadInfo`
//! và lấy `GetClipboardSequenceNumber`).

/// Quan hệ mức quyền (UIPI) giữa tiến trình `EnVi` và cửa sổ đang ở trước mặt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinElevationState {
    /// Cùng mức quyền (cho phép `SendInput` / TSF hoạt động bình thường).
    SameIntegrity,
    /// Cửa sổ đích chạy quyền cao hơn (Admin/UAC) trong khi hook chạy quyền thường.
    BlockedByUipi,
}

/// So mức toàn vẹn (RID cuối của nhãn bắt buộc: 0x1000 thấp, 0x2000 thường, 0x3000 cao, 0x4000 hệ thống)
/// của EnVi với cửa sổ đích. Chỉ báo bị chặn khi BIẾT CHẮC cửa sổ đích cao hơn; `None` là không đọc
/// được (hộp cát trình duyệt, tiến trình được bảo vệ) và không được đoán thành "bị chặn".
#[must_use]
pub fn elevation_from_integrity(own: Option<u32>, target: Option<u32>) -> WinElevationState {
    match (own, target) {
        (Some(own), Some(target)) if target > own => WinElevationState::BlockedByUipi,
        _ => WinElevationState::SameIntegrity,
    }
}

/// Giao diện trừu tượng dò OS giúp toàn bộ chính sách Windows kiểm thử đơn vị được trên mọi máy.
pub trait WinOsProbe: std::fmt::Debug {
    /// `WinSession` chỉ hỏi một lần mỗi khi đổi cửa sổ, không hỏi ở mỗi phím.
    fn elevation_state(&self, foreground_hwnd: u64) -> WinElevationState;
    fn clipboard_sequence_number(&self) -> u32;
    fn is_password_control(&self, foreground_hwnd: u64, class_name: &str) -> bool;
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code, clippy::upper_case_acronyms)]
mod win_probe_ffi {
    use std::ffi::c_void;
    use std::mem::size_of;

    #[repr(C)]
    struct GUITHREADINFO {
        cb_size: u32,
        flags: u32,
        hwnd_active: *mut c_void,
        hwnd_focus: *mut c_void,
        hwnd_capture: *mut c_void,
        hwnd_menu_owner: *mut c_void,
        hwnd_move_size: *mut c_void,
        hwnd_caret: *mut c_void,
        rc_caret: [i32; 4],
    }

    #[link(name = "user32")]
    extern "system" {
        pub fn GetClipboardSequenceNumber() -> u32;
        fn GetWindowLongW(hwnd: *mut c_void, index: i32) -> i32;
        fn GetClassNameW(hwnd: *mut c_void, lp_class_name: *mut u16, n_max_count: i32) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, lpdw_process_id: *mut u32) -> u32;
        fn GetGUIThreadInfo(id_thread: u32, lpgui: *mut GUITHREADINFO) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit_handle: i32, pid: u32) -> *mut c_void;
        fn GetCurrentProcess() -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32;
        fn GetTokenInformation(
            token: *mut c_void,
            class: u32,
            info: *mut c_void,
            info_len: u32,
            needed: *mut u32,
        ) -> i32;
        fn GetSidSubAuthorityCount(sid: *mut c_void) -> *mut u8;
        fn GetSidSubAuthority(sid: *mut c_void, index: u32) -> *mut u32;
    }

    /// Mức toàn vẹn của một tiến trình: RID cuối trong SID nhãn bắt buộc của token.
    ///
    /// # Safety
    /// `process` là tay cầm tiến trình còn sống, có quyền `PROCESS_QUERY_LIMITED_INFORMATION`.
    unsafe fn integrity_of(process: *mut c_void) -> Option<u32> {
        const TOKEN_QUERY: u32 = 0x0008;
        const TOKEN_INTEGRITY_LEVEL: u32 = 25;
        let mut token = std::ptr::null_mut();
        // SAFETY: `token` là con trỏ ra hợp lệ; tay cầm trả về được đóng ngay dưới đây.
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 || token.is_null() {
            return None;
        }
        // `TOKEN_MANDATORY_LABEL` (con trỏ SID + cờ) và chính SID (tối đa 68 byte) nằm gọn trong 128 byte;
        // mảng `u64` để đầu bộ đệm căn đúng cho con trỏ.
        let mut label = [0u64; 16];
        let mut needed = 0u32;
        // SAFETY: bộ đệm ghi được đúng `size_of_val` byte; hàm không ghi quá cỡ đã khai.
        let read = GetTokenInformation(
            token,
            TOKEN_INTEGRITY_LEVEL,
            label.as_mut_ptr().cast(),
            std::mem::size_of_val(&label) as u32,
            &mut needed,
        );
        let _ = CloseHandle(token);
        if read == 0 {
            return None;
        }
        // SAFETY: khi thành công, trường đầu của bộ đệm là con trỏ tới SID nằm ngay trong bộ đệm ấy;
        // hai hàm SID trả con trỏ vào chính SID đó, còn sống vì `label` chưa rời phạm vi.
        let sid = *label.as_ptr().cast::<*mut c_void>();
        if sid.is_null() {
            return None;
        }
        let count = GetSidSubAuthorityCount(sid);
        if count.is_null() || *count == 0 {
            return None;
        }
        let rid = GetSidSubAuthority(sid, u32::from(*count) - 1);
        (!rid.is_null()).then(|| *rid)
    }

    /// Mức toàn vẹn của chính EnVi; không đổi suốt đời tiến trình nên chỉ đọc một lần.
    pub fn own_integrity() -> Option<u32> {
        static OWN: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
        // SAFETY: `GetCurrentProcess` trả tay cầm giả luôn hợp lệ, không cần đóng.
        *OWN.get_or_init(|| unsafe { integrity_of(GetCurrentProcess()) })
    }

    /// Mức toàn vẹn của tiến trình sở hữu cửa sổ; `None` khi Windows không cho đọc.
    pub fn window_integrity(hwnd: u64) -> Option<u32> {
        const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
        if hwnd == 0 {
            return None;
        }
        // SAFETY: `pid` là con trỏ ra hợp lệ; tay cầm tiến trình được kiểm rỗng và đóng trong hàm này.
        unsafe {
            let mut pid = 0u32;
            let _ = GetWindowThreadProcessId(hwnd as usize as *mut c_void, &mut pid);
            if pid == 0 {
                return None;
            }
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return None;
            }
            let level = integrity_of(process);
            let _ = CloseHandle(process);
            level
        }
    }

    pub fn probe_focused_password_style(foreground_hwnd: u64) -> bool {
        if foreground_hwnd == 0 {
            return false;
        }
        const GWL_STYLE: i32 = -16;
        const ES_PASSWORD: i32 = 0x0020;
        // SAFETY: Hỏi ô con đang tập trung (`hwndFocus`) của luồng cửa sổ trước mặt và chỉ kiểm `ES_PASSWORD`
        // khi tên lớp điều khiển thật sự là `Edit` / `RichEdit`.
        unsafe {
            let mut pid: u32 = 0;
            let tid = GetWindowThreadProcessId(foreground_hwnd as usize as *mut c_void, &mut pid);
            let mut gti = GUITHREADINFO {
                cb_size: size_of::<GUITHREADINFO>() as u32,
                flags: 0,
                hwnd_active: std::ptr::null_mut(),
                hwnd_focus: std::ptr::null_mut(),
                hwnd_capture: std::ptr::null_mut(),
                hwnd_menu_owner: std::ptr::null_mut(),
                hwnd_move_size: std::ptr::null_mut(),
                hwnd_caret: std::ptr::null_mut(),
                rc_caret: [0; 4],
            };
            let target =
                if tid != 0 && GetGUIThreadInfo(tid, &mut gti) != 0 && !gti.hwnd_focus.is_null() {
                    gti.hwnd_focus
                } else {
                    return false;
                };
            let mut cls_buf = [0u16; 64];
            let cls_len = GetClassNameW(target, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
            if cls_len <= 0 {
                return false;
            }
            let cls = String::from_utf16_lossy(&cls_buf[..cls_len as usize]);
            if !super::is_edit_class(&cls) {
                return false;
            }
            let style = GetWindowLongW(target, GWL_STYLE);
            (style & ES_PASSWORD) != 0
        }
    }
}

/// Ô chữ có nhiều tên lớp: `Edit`, `RichEdit50W`, `WindowsForms10.EDIT.app…` (.NET), `TEdit` (Delphi).
#[cfg(any(target_os = "windows", test))]
fn is_edit_class(class_name: &str) -> bool {
    class_name.to_ascii_lowercase().contains("edit")
}

/// Bộ dò `user32.dll` thật trên Windows; trả về mặc định an toàn trên hệ điều hành khác.
#[derive(Debug, Default, Clone, Copy)]
pub struct WinHostStubProbe;

impl WinOsProbe for WinHostStubProbe {
    /// Rà soát 02/01/2027: hàm này từng luôn trả `SameIntegrity` nên chốt UIPI là mã chết. Nay đọc
    /// mức toàn vẹn thật của hai tiến trình; không đọc được thì vẫn coi là cùng mức, vì đoán "bị chặn"
    /// qua việc `OpenProcess` thất bại từng làm mất tiếng Việt trong hộp cát trình duyệt.
    /// UNVERIFIED_ON_HOST: mới kiểm biên dịch cho Windows và hàm so mức `elevation_from_integrity`.
    fn elevation_state(&self, foreground_hwnd: u64) -> WinElevationState {
        #[cfg(target_os = "windows")]
        {
            elevation_from_integrity(
                win_probe_ffi::own_integrity(),
                win_probe_ffi::window_integrity(foreground_hwnd),
            )
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = foreground_hwnd;
            WinElevationState::SameIntegrity
        }
    }

    #[allow(unsafe_code)]
    fn clipboard_sequence_number(&self) -> u32 {
        #[cfg(target_os = "windows")]
        {
            // SAFETY: `GetClipboardSequenceNumber` là hàm Win32 không tác dụng phụ và an toàn đa luồng.
            unsafe { win_probe_ffi::GetClipboardSequenceNumber() }
        }
        #[cfg(not(target_os = "windows"))]
        {
            0
        }
    }

    fn is_password_control(&self, foreground_hwnd: u64, class_name: &str) -> bool {
        if class_name.eq_ignore_ascii_case("Credential Dialog Xaml Host") {
            return true;
        }
        #[cfg(target_os = "windows")]
        {
            win_probe_ffi::probe_focused_password_style(foreground_hwnd)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = foreground_hwnd;
            false
        }
    }
}

/// Loại ô đang gõ trong trình duyệt, dùng để quyết định có cần dọn gợi ý bôi đen trước khi xóa lùi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserSuggestionField {
    /// Chưa xác định được qua UIA.
    Unknown,
    /// Thanh địa chỉ (`CONTROL_EDIT` nằm ngoài `CONTROL_DOCUMENT`).
    AddressBar,
    /// Ô nhập / ô gợi ý nằm trong trang web (`CONTROL_EDIT` / `CONTROL_COMBOBOX`).
    /// Chỉ dọn khi thật sự có vùng chữ đang được bôi đen (`has_selection == true`).
    WebInput { has_selection: bool },
    /// Vùng soạn thảo trang (Google Docs, Notion, `contenteditable`...): không chèn khoảng trắng phụ.
    WebDocument,
}

/// Quyết định có chèn cặp hủy gợi ý trước chuỗi xóa lùi khi gõ trong trình duyệt không.
pub fn should_clear_browser_suggestion(
    is_browser: bool,
    is_remote: bool,
    backspaces: usize,
    field: BrowserSuggestionField,
    fix_autocomplete: bool,
) -> bool {
    if !is_browser || is_remote || backspaces == 0 {
        return false;
    }
    match field {
        BrowserSuggestionField::AddressBar => true,
        BrowserSuggestionField::WebInput { has_selection } => has_selection,
        BrowserSuggestionField::WebDocument => false,
        BrowserSuggestionField::Unknown => fix_autocomplete,
    }
}

/// Phím nằm trong hàng đợi quá 800 ms lúc hệ thống đơ cứng thì không chèn xóa lùi trễ (tránh lệch chữ).
/// Xử lý đúng quay vòng `GetTickCount()` sau 49,7 ngày và trường hợp đồng hồ phím chạy nhỉnh hơn `now` vài ms.
pub fn is_stale_key_event(now_tick_ms: u32, key_time_ms: u32) -> bool {
    if key_time_ms == 0 {
        return false;
    }
    let elapsed = now_tick_ms.wrapping_sub(key_time_ms);
    elapsed > 800 && elapsed < 0x8000_0000
}

/// Kiểm tra tên tiến trình có phải trình duyệt phổ biến trên Windows không.
pub fn is_browser_exe(proc_name: &str) -> bool {
    let lower = proc_name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "chrome.exe"
            | "msedge.exe"
            | "brave.exe"
            | "firefox.exe"
            | "opera.exe"
            | "vivaldi.exe"
            | "arc.exe"
            | "coccoc.exe"
    )
}

/// Trích trường `"tag_name"` từ phản hồi JSON GitHub Releases (0 phụ thuộc serde).
pub fn extract_release_tag(body: &str) -> String {
    let Some(pos) = body.find("\"tag_name\"") else {
        return String::new();
    };
    let rest = &body[pos + "\"tag_name\"".len()..];
    let Some(colon) = rest.find(':') else {
        return String::new();
    };
    let after_colon = rest[colon + 1..].trim_start();
    let Some(stripped) = after_colon.strip_prefix('"') else {
        return String::new();
    };
    let Some(end) = stripped.find('"') else {
        return String::new();
    };
    stripped[..end].trim().to_owned()
}

/// Quyết định có được phép kiểm tra cập nhật nền khi mở Cài đặt hay không.
pub const fn should_check_update_on_open(auto_update: bool, busy: bool, elapsed_secs: u64) -> bool {
    auto_update && !busy && elapsed_secs >= 60
}

/// Ranh giới "đang dùng máy" / "máy rảnh". Hai hàm dưới đây dùng chung một mốc vì giữ ấm RAM và ép
/// trả RAM chống nhau: mốc lệch nhau thì có khoảng thời gian cả hai cùng chạy.
const IDLE_LIMIT_MS: u32 = 60_000;

/// Chỉ ép trả working set khi người dùng đã rảnh ít nhất 60 giây để tránh page fault lúc đang gõ.
pub const fn should_trim_working_set(idle_ms: u32) -> bool {
    idle_ms >= IDLE_LIMIT_MS
}

/// Ngủ các tác vụ bảo trì nền (giữ ấm RAM, quét bộ gõ đối thủ) khi máy đã rảnh >= 60 giây để tiết kiệm pin.
pub const fn should_run_background_maintenance(idle_ms: u32) -> bool {
    idle_ms < IDLE_LIMIT_MS
}

/// Lùi nhịp cài đặt tự động khi thất bại liên tiếp (10 phút -> 30 phút -> dừng ở lần thứ 3 cho tới khi đổi bản).
pub const fn should_attempt_auto_install(fail_count: u32, elapsed_since_fail_secs: u64) -> bool {
    match fail_count {
        0 => true,
        1 => elapsed_since_fail_secs >= 600,
        2 => elapsed_since_fail_secs >= 1_800,
        _ => false,
    }
}

/// Chọn thư mục giải nén `.zip` an toàn: khi đang chạy quyền quản trị, tuyệt đối không dùng `%TEMP%`
/// (người dùng thường ghi được -> TOCTOU leo quyền) mà dùng `%ProgramFiles%\EnVi\updates`.
pub fn select_zip_stage_root(
    is_admin: bool,
    program_files: Option<&std::path::Path>,
    temp_dir: &std::path::Path,
) -> std::path::PathBuf {
    if is_admin {
        if let Some(pf) = program_files {
            return pf.join("EnVi").join("updates");
        }
    }
    temp_dir.join("EnVi").join("updates")
}

/// Chọn đường dẫn `config.json` thống nhất cho cả khay hệ thống và cửa sổ Cài đặt:
/// nếu có `portable.flag` hoặc `config.json` ngay cạnh `EnVi.exe` thì dùng chế độ Portable USB.
pub fn resolve_config_path(
    exe_dir: Option<&std::path::Path>,
    appdata: Option<&std::path::Path>,
) -> Option<std::path::PathBuf> {
    if let Some(dir) = exe_dir {
        if dir.join("portable.flag").is_file() || dir.join("config.json").is_file() {
            return Some(dir.join("config.json"));
        }
    }
    appdata.map(|a| a.join("EV").join("config.json"))
}

/// Đường dẫn `config.json` của bản đang chạy. Khay và cửa sổ Cài đặt cùng gọi hàm này: trước đợt rà
/// soát 02/01/2027 mỗi bên tự ghép đường dẫn, lệch nhau là bên này ghi một tệp, bên kia đọc tệp khác.
#[must_use]
pub fn host_config_path() -> Option<std::path::PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(std::path::Path::to_path_buf));
    let roaming = std::env::var_os("APPDATA").map(std::path::PathBuf::from);
    resolve_config_path(exe_dir.as_deref(), roaming.as_deref())
}

/// Phím giữ lì thật chỉ tính khi phím đến từ bàn phím vật lý (`LLKHF_INJECTED == 0`) và không phải `VK_PACKET`.
/// Phím bơm qua mạng từ Chrome Remote Desktop / RustDesk / AnyDesk / RDP (`flags & 0x10 != 0`) thường thiếu
/// hoặc lệch thứ tự `WM_KEYUP`; tuyệt đối không coi là phím giữ lì hay `KeyPress::Slip` kẻo nuốt mất `ee/dd/oo/aa`.
#[must_use]
pub const fn is_physical_held_repeat(vk_code: u32, llkhf_flags: u32, was_down: bool) -> bool {
    const LLKHF_INJECTED: u32 = 0x0010;
    const VK_PACKET: u32 = 0xE7;
    was_down && vk_code != VK_PACKET && (llkhf_flags & LLKHF_INJECTED) == 0
}

/// Cửa sổ trước mặt là phiên điều khiển từ xa nếu là app native (`mstsc`, `rustdesk`, `anydesk`, `ultraviewer`...)
/// HOẶC là tab điều khiển từ xa trong trình duyệt.
#[must_use]
pub const fn is_remote_foreground(
    is_native_remote_proc: bool,
    is_remote_browser_tab: bool,
) -> bool {
    is_native_remote_proc || is_remote_browser_tab
}

/// Tên tiến trình đưa cho `WinSession` khi đổi cửa sổ. Tab điều khiển từ xa trong trình duyệt mang tên
/// tiến trình của trình duyệt (`chrome.exe`), nên phải đổi sang một tên mà `is_remote_win_process`
/// nhận ra, nếu không phiên sẽ coi là app thường và bỏ dấu chồng lên bộ gõ của máy kia.
#[must_use]
pub fn remote_session_process_name(proc_name: &str, is_remote_browser_tab: bool) -> &str {
    if is_remote_browser_tab {
        "chrome.remotedesktop.exe"
    } else {
        proc_name
    }
}

/// Khi máy điều khiển đã gửi sẵn ký tự Unicode có dấu qua `VK_PACKET` (`ế`, `đ`, `ư`...),
/// máy bị điều khiển phải cho đi thẳng không xử lý chồng dấu lần hai.
#[must_use]
pub const fn should_passthrough_unicode_packet(vk_code: u32, uni_char: Option<char>) -> bool {
    const VK_PACKET: u32 = 0xE7;
    if vk_code != VK_PACKET {
        return false;
    }
    match uni_char {
        Some(c) => !c.is_ascii(),
        None => false,
    }
}

/// Giữ fallback `key_is_down` cho phím bổ trợ trong tối đa 200 ms kể từ `WM_KEYDOWN` để thắng race
/// `SendInput([Ctrl, C])`, nhưng tự hết hạn sau 200 ms nếu Remote Desktop làm rớt `WM_KEYUP` (tránh kẹt Ctrl ma).
#[must_use]
pub const fn is_recent_mod_down(
    os_down: bool,
    tracked_down: bool,
    now_ms: u32,
    down_ms: u32,
) -> bool {
    if os_down {
        return true;
    }
    tracked_down && now_ms.wrapping_sub(down_ms) <= 200
}

#[cfg(test)]
mod tests {
    use super::{
        extract_release_tag, is_browser_exe, is_edit_class, is_stale_key_event,
        should_clear_browser_suggestion, BrowserSuggestionField,
    };

    #[test]
    fn dotnet_and_delphi_text_boxes_are_edit_controls() {
        for class in [
            "Edit",
            "RichEdit50W",
            "WindowsForms10.EDIT.app.0.141b42a_r6_ad1",
            "TEdit",
        ] {
            assert!(is_edit_class(class), "{class}");
        }
        assert!(!is_edit_class("Chrome_RenderWidgetHostHWND"));
    }

    #[test]
    fn stale_key_guard_catches_freeze_and_handles_tick_wraparound() {
        assert!(!is_stale_key_event(10_000, 0));
        assert!(!is_stale_key_event(10_000, 10_000));
        assert!(!is_stale_key_event(10_800, 10_000));
        assert!(is_stale_key_event(10_801, 10_000));
        // Đồng hồ phím nhỉnh hơn `GetTickCount()` vài ms không được coi là quá hạn.
        assert!(!is_stale_key_event(10_000, 10_005));
        // Quay vòng `u32::MAX` sau 49,7 ngày.
        assert!(!is_stale_key_event(50, u32::MAX - 10));
        assert!(is_stale_key_event(900, u32::MAX - 10));
    }

    #[test]
    fn browser_detection_and_release_tag_parser_cover_edge_cases() {
        for exe in ["chrome.exe", "MSEDGE.EXE", "brave.exe", "CocCoc.exe"] {
            assert!(is_browser_exe(exe), "{exe}");
        }
        for exe in ["notepad.exe", "WINWORD.EXE", "Zalo.exe", ""] {
            assert!(!is_browser_exe(exe), "{exe}");
        }
        assert_eq!(
            extract_release_tag(r#"{"id":1,"tag_name": "v1.0.42", "draft":false}"#),
            "v1.0.42"
        );
        assert_eq!(extract_release_tag(r#"{"name":"no tag"}"#), "");
        assert_eq!(extract_release_tag(r#"{"tag_name": 123}"#), "");
    }

    #[test]
    fn settings_open_update_and_elevated_zip_stage_guards() {
        assert!(!super::should_check_update_on_open(false, false, 120));
        assert!(!super::should_check_update_on_open(true, true, 120));
        assert!(!super::should_check_update_on_open(true, false, 30));
        assert!(super::should_check_update_on_open(true, false, 60));

        let pf = std::path::Path::new(r"C:\Program Files");
        let tmp = std::path::Path::new(r"C:\Users\u\AppData\Local\Temp");
        assert_eq!(
            super::select_zip_stage_root(true, Some(pf), tmp),
            pf.join("EnVi").join("updates")
        );
        assert_eq!(
            super::select_zip_stage_root(false, Some(pf), tmp),
            tmp.join("EnVi").join("updates")
        );

        let dir = std::env::temp_dir().join(format!("envi-portable-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let appdata = std::path::Path::new(r"C:\Users\u\AppData\Roaming");
        assert_eq!(
            super::resolve_config_path(Some(&dir), Some(appdata)),
            Some(appdata.join("EV").join("config.json"))
        );
        let _ = std::fs::write(dir.join("portable.flag"), b"1");
        assert_eq!(
            super::resolve_config_path(Some(&dir), Some(appdata)),
            Some(dir.join("config.json"))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn web_input_with_selection_clears_suggestion_but_docs_never_do() {
        for fix_ac in [false, true] {
            assert!(should_clear_browser_suggestion(
                true,
                false,
                1,
                BrowserSuggestionField::AddressBar,
                fix_ac,
            ));
            assert!(
                should_clear_browser_suggestion(
                    true,
                    false,
                    1,
                    BrowserSuggestionField::WebInput {
                        has_selection: true
                    },
                    fix_ac,
                ),
                "ô gợi ý trong trang có bôi đen phải được dọn (fix_ac={fix_ac})"
            );
            assert!(
                !should_clear_browser_suggestion(
                    true,
                    false,
                    1,
                    BrowserSuggestionField::WebInput {
                        has_selection: false
                    },
                    fix_ac,
                ),
                "ô nhập trong trang không có bôi đen không được chèn khoảng trắng phụ"
            );
            assert!(
                !should_clear_browser_suggestion(
                    true,
                    false,
                    1,
                    BrowserSuggestionField::WebDocument,
                    fix_ac,
                ),
                "Google Docs / Notion tuyệt đối không được chèn khoảng trắng phụ"
            );
        }
        assert!(!should_clear_browser_suggestion(
            true,
            false,
            0,
            BrowserSuggestionField::WebInput {
                has_selection: true
            },
            true,
        ));
        assert!(!should_clear_browser_suggestion(
            true,
            true,
            1,
            BrowserSuggestionField::WebInput {
                has_selection: true
            },
            true,
        ));
    }

    /// Rà soát 02/01/2027: hai ca cũ chỉ chép lại phép so `>= 60_000` của mã nguồn. Điều cần giữ là
    /// giữ ấm RAM và ép trả RAM không bao giờ cùng chạy, và lúc đang gõ thì không trả RAM.
    #[test]
    fn keeping_ram_warm_and_trimming_ram_never_happen_at_the_same_idle_time() {
        for idle_ms in [0, 1, 5_000, 59_999, 60_000, 60_001, 300_000, u32::MAX] {
            assert_ne!(
                super::should_run_background_maintenance(idle_ms),
                super::should_trim_working_set(idle_ms),
                "rảnh {idle_ms} ms"
            );
        }
        // Vừa bấm phím: giữ ấm, không trả RAM (phím kế không được dính page fault).
        assert!(super::should_run_background_maintenance(0));
        assert!(!super::should_trim_working_set(0));
        // Mốc chủ dự án chọn là đúng 60 giây rảnh: trước mốc còn giữ ấm, từ mốc trở đi thì trả RAM.
        assert!(super::should_run_background_maintenance(59_999));
        assert!(super::should_trim_working_set(60_000));
        // Rảnh lâu: ngừng việc nền để tiết kiệm pin và trả RAM.
        assert!(!super::should_run_background_maintenance(600_000));
        assert!(super::should_trim_working_set(600_000));
    }

    #[test]
    fn update_install_backoff_caps_and_delays_retries() {
        assert!(super::should_attempt_auto_install(0, 0));
        assert!(!super::should_attempt_auto_install(1, 300));
        assert!(super::should_attempt_auto_install(1, 600));
        assert!(!super::should_attempt_auto_install(2, 1_799));
        assert!(super::should_attempt_auto_install(2, 1_800));
        assert!(!super::should_attempt_auto_install(3, 999_999));
    }

    #[test]
    fn remote_injected_keys_never_trigger_physical_held_repeat() {
        // Phím thật giữ lì (LLKHF_INJECTED = 0) thì báo held repeat;
        // phím bơm từ Remote Desktop (LLKHF_INJECTED = 0x10) tuyệt đối không bị nuốt chữ đúp `ee/dd/oo/aa`.
        assert!(super::is_physical_held_repeat(0x45, 0x00, true));
        assert!(!super::is_physical_held_repeat(0x45, 0x00, false));
        assert!(!super::is_physical_held_repeat(0x45, 0x10, true));
        assert!(!super::is_physical_held_repeat(0xE7, 0x00, true));
    }

    /// Rà soát 02/01/2027: ca cũ chỉ kiểm `a || b`. Điều cần giữ: cửa sổ nào bộ bắt phím coi là phiên từ
    /// xa thì `WinSession` cũng phải coi là phiên từ xa (mặc định nhường hết cho bộ gõ máy kia), kể cả
    /// tab điều khiển từ xa nằm trong một trình duyệt có tên tiến trình bình thường.
    #[test]
    fn what_the_hook_calls_a_remote_window_the_session_also_treats_as_remote() {
        use ime_protocol::{CommitMode, LayoutConfig};
        for (proc_name, remote_tab) in [
            ("mstsc.exe", false),
            ("rustdesk-1.3.exe", false),
            ("chrome.exe", true),
            ("msedge.exe", true),
            ("chrome.exe", false),
            ("notepad.exe", false),
        ] {
            let hook_says_remote =
                super::is_remote_foreground(crate::is_remote_win_process(proc_name), remote_tab);
            let mut session = crate::WinSession::new(LayoutConfig::default());
            let _ = session.on_focus_changed(&crate::WinFocusInfo {
                hwnd: 1,
                process_name: super::remote_session_process_name(proc_name, remote_tab).to_owned(),
                class_name: "Chrome_WidgetWin_1".to_owned(),
                tsf_available: false,
            });
            let expected = if hook_says_remote {
                CommitMode::PassThrough
            } else {
                CommitMode::LegacyInject
            };
            assert_eq!(
                session.active_commit_mode(),
                expected,
                "{proc_name} tab từ xa={remote_tab}"
            );
        }
    }

    #[test]
    fn non_ascii_vk_packet_passes_through_untouched() {
        assert!(super::should_passthrough_unicode_packet(0xE7, Some('ế')));
        assert!(super::should_passthrough_unicode_packet(0xE7, Some('đ')));
        assert!(!super::should_passthrough_unicode_packet(0xE7, Some('e')));
        assert!(!super::should_passthrough_unicode_packet(0x45, Some('ế')));
    }

    #[test]
    fn tracked_modifier_expires_after_200ms_if_remote_drops_keyup() {
        // OS báo đang giữ -> luôn true.
        assert!(super::is_recent_mod_down(true, false, 10_000, 0));
        // OS chưa cập nhật kịp (<200ms sau KEYDOWN SendInput([Ctrl, C])) -> vẫn true để thắng race.
        assert!(super::is_recent_mod_down(false, true, 1_150, 1_000));
        // Sau 200ms mà OS báo đã nhả (Remote Desktop làm rớt WM_KEYUP) -> tự nhả, không kẹt phím ma!
        assert!(!super::is_recent_mod_down(false, true, 1_250, 1_000));
        assert!(!super::is_recent_mod_down(false, false, 1_050, 1_000));
    }
}
