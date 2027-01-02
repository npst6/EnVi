// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Nạp cấu hình, chuyển mã Clipboard và tự cập nhật ngầm qua WinHTTP + chữ ký Ed25519.

struct LoadedWinConfig {
    cfg: LayoutConfig,
    toggle_hotkey: ToggleHotkey,
    fix_autocomplete: bool,
    macros_in_english: bool,
    macros: BTreeMap<String, String>,
    bypass_apps: Vec<String>,
    remote_hosts: Vec<String>,
    never_accent_words: Vec<String>,
    accent_color: u8,
    appearance: envi_runtime::Appearance,
}

fn win_config_path() -> Option<std::path::PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(std::path::Path::to_path_buf));
    let roaming = std::env::var_os("APPDATA").map(std::path::PathBuf::from);
    crate::win_os::resolve_config_path(exe_dir.as_deref(), roaming.as_deref())
}

/// Unified loader backed by `envi_runtime` for `%APPDATA%\EV\config.json` (with `.json.bak` recovery).
fn load_windows_config() -> LoadedWinConfig {
    let mut cfg = core_ime::HardwareTuning::detect().apply_to_config(LayoutConfig::default());
    let rt = win_config_path()
        .map(|p| win32_secret::load(&p))
        .unwrap_or_default();
    QUIT_RIVALS.store(rt.quit_rivals, Ordering::Relaxed);
    TOGGLE_SOUND.store(rt.toggle_sound, Ordering::Relaxed);
    settings::use_language(rt.ui_language);
    rt.apply_engine_settings(&mut cfg);
    LoadedWinConfig {
        cfg,
        toggle_hotkey: rt.toggle_hotkey,
        fix_autocomplete: rt.fix_autocomplete,
        macros_in_english: rt.expands_macros_in_english(),
        // Macros stay saved in `config.json` when disabled; only the engine dictionary is cleared.
        macros: if rt.macro_enabled {
            rt.macros
        } else {
            BTreeMap::new()
        },
        bypass_apps: rt.bypass_apps,
        remote_hosts: rt.remote_hosts,
        never_accent_words: rt.never_accent_words,
        accent_color: rt.accent_color,
        appearance: rt.appearance,
    }
}

fn convert_clipboard_charset(hwnd: *mut c_void, mode: u8) {
    // SAFETY: Standard Win32 clipboard lock/unlock lifecycle guarded against null handles.
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return;
        }
        let h_data = GetClipboardData(CF_UNICODETEXT);
        let mut input_text = String::new();
        let mut too_large = false;
        const MAX_CLIP_U16: usize = 2_000_000;
        if !h_data.is_null() {
            let raw_bytes = GlobalSize(h_data);
            let max_u16 = (raw_bytes / size_of::<u16>()).min(MAX_CLIP_U16);
            let ptr_u16 = GlobalLock(h_data).cast::<u16>();
            if !ptr_u16.is_null() {
                let mut len = 0usize;
                while len < max_u16 && *ptr_u16.add(len) != 0 {
                    len += 1;
                }
                if len == MAX_CLIP_U16
                    && max_u16 == MAX_CLIP_U16
                    && raw_bytes / size_of::<u16>() > MAX_CLIP_U16
                    && *ptr_u16.add(len) != 0
                {
                    too_large = true;
                } else {
                    let slice = std::slice::from_raw_parts(ptr_u16, len);
                    input_text = String::from_utf16_lossy(slice);
                }
                let _ = GlobalUnlock(h_data);
            }
        }
        if too_large {
            let _ = CloseClipboard();
            tell(tr(
                "Văn bản trong Clipboard vượt quá 2 triệu ký tự, đã giữ nguyên.",
                "The copied text is over 2 million characters, so it was left unchanged.",
            ));
            return;
        }
        let mut converted_ok = false;
        // Đọc thêm định dạng `Rich Text Format` (Word / Excel) nếu có để giữ nguyên định dạng in đậm/nghiêng/bảng.
        let rtf_fmt = RegisterClipboardFormatW(to_wide_null("Rich Text Format").as_ptr());
        let mut rtf_input: Option<String> = None;
        if rtf_fmt != 0 {
            let h_rtf = GetClipboardData(rtf_fmt);
            if !h_rtf.is_null() {
                let bytes = GlobalSize(h_rtf);
                if bytes > 0 && bytes <= 4 * 1024 * 1024 {
                    let p = GlobalLock(h_rtf).cast::<u8>();
                    if !p.is_null() {
                        let raw = std::slice::from_raw_parts(p, bytes);
                        let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
                        rtf_input = Some(String::from_utf8_lossy(&raw[..end]).into_owned());
                        let _ = GlobalUnlock(h_rtf);
                    }
                }
            }
        }
        if !input_text.is_empty() {
            let converted = core_ime::transform_vietnamese_text(&input_text, mode);
            let wide: Vec<u16> = converted.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = wide.len() * size_of::<u16>();
            let h_mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if !h_mem.is_null() {
                let dst = GlobalLock(h_mem).cast::<u16>();
                if !dst.is_null() {
                    ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
                    let _ = GlobalUnlock(h_mem);
                    let _ = EmptyClipboard();
                    if SetClipboardData(CF_UNICODETEXT, h_mem).is_null() {
                        let _ = GlobalFree(h_mem);
                    } else {
                        if let Some(rtf_src) = rtf_input.as_deref() {
                            let rtf_out = core_ime::convert_rtf_charset(rtf_src, mode);
                            let mut rtf_bytes = rtf_out.into_bytes();
                            rtf_bytes.push(0);
                            let h_rtf_out = GlobalAlloc(GMEM_MOVEABLE, rtf_bytes.len());
                            if !h_rtf_out.is_null() {
                                let p_rtf = GlobalLock(h_rtf_out).cast::<u8>();
                                if !p_rtf.is_null() {
                                    ptr::copy_nonoverlapping(rtf_bytes.as_ptr(), p_rtf, rtf_bytes.len());
                                    let _ = GlobalUnlock(h_rtf_out);
                                    if SetClipboardData(rtf_fmt, h_rtf_out).is_null() {
                                        let _ = GlobalFree(h_rtf_out);
                                    }
                                } else {
                                    let _ = GlobalFree(h_rtf_out);
                                }
                            }
                        }
                        // Chỉ tắt lưu vào lịch sử Win+V và đồng bộ đám mây Microsoft; KHÔNG gắn
                        // `ExcludeClipboardContentFromMonitorProcessing` vì nó chặn Chrome Remote Desktop,
                        // RustDesk, RDP và AnyDesk đồng bộ ngược Clipboard sang máy điều khiển.
                        for fmt_name in [
                            "CanIncludeInClipboardHistory",
                            "CanUploadToCloudClipboard",
                        ] {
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
                        converted_ok = true;
                    }
                } else {
                    let _ = GlobalFree(h_mem);
                }
            }
        }
        let _ = CloseClipboard();
        tell(if converted_ok {
            tr(
                "Đã chuyển chữ đã chép. Bấm Ctrl + V để dán.",
                "Copied text converted. Press Ctrl + V to paste.",
            )
        } else {
            tr(
                "Clipboard không có chữ để chuyển",
                "Clipboard has no text to convert",
            )
        });
    }
}

// ---------------------------------------------------------------------------------------
// Quiet one-click updater: silent background check -> shows only the `⬆ Cập nhật` row in
// the tray menu (zero balloons, zero popups) -> clicking it downloads `EnVi-Setup.exe`,
// verifies SHA-256 against `SHA256SUMS.txt`, and runs the installer silently with admin
// rights (no prompt when EnVi already runs elevated via `EnVi-AutoStart`).
// ---------------------------------------------------------------------------------------

static TRAY_HWND_G: AtomicUsize = AtomicUsize::new(0);
static UPDATE_TAG: Mutex<String> = Mutex::new(String::new());
static UPDATE_BUSY: AtomicU32 = AtomicU32::new(0);

fn pending_update_tag() -> String {
    UPDATE_TAG.lock().map(|t| t.clone()).unwrap_or_default()
}

/// Tải dữ liệu nhị phân HTTPS qua WinHTTP gốc (không gọi `powershell.exe`, không kéo CLR .NET,
/// tự theo chuyển hướng HTTPS 302 của GitHub Releases).
fn winhttp_get_bytes(host: &str, path: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    winhttp_get_bytes_with_headers(host, path, max_bytes, None)
}

fn winhttp_get_bytes_with_headers(
    host: &str,
    path: &str,
    max_bytes: usize,
    extra_headers: Option<&str>,
) -> Result<Vec<u8>, String> {
    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const INTERNET_DEFAULT_HTTPS_PORT: u16 = 443;
    let agent = to_wide_null("EnVi-Updater/1.0");
    let w_host = to_wide_null(host);
    let w_verb = to_wide_null("GET");
    let w_path = to_wide_null(path);
    // SAFETY: Mọi handle WinHTTP đều được kiểm tra khác null và đóng lại trước khi thoát hàm.
    unsafe {
        let h_sess = WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if h_sess.is_null() {
            return Err("WinHttpOpen failed".to_owned());
        }
        let _ = WinHttpSetTimeouts(h_sess, 10_000, 10_000, 15_000, 60_000);
        let h_conn = WinHttpConnect(h_sess, w_host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if h_conn.is_null() {
            let _ = WinHttpCloseHandle(h_sess);
            return Err("WinHttpConnect failed".to_owned());
        }
        let h_req = WinHttpOpenRequest(
            h_conn,
            w_verb.as_ptr(),
            w_path.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_req.is_null() {
            let _ = WinHttpCloseHandle(h_conn);
            let _ = WinHttpCloseHandle(h_sess);
            return Err("WinHttpOpenRequest failed".to_owned());
        }
        let wide_hdr = extra_headers.map(to_wide_null);
        let (hdr_ptr, hdr_len) = match wide_hdr.as_ref() {
            Some(w) => (w.as_ptr(), w.len().saturating_sub(1) as u32),
            None => (ptr::null(), 0),
        };
        let ok = WinHttpSendRequest(h_req, hdr_ptr, hdr_len, ptr::null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(h_req, ptr::null_mut()) != 0;
        // Kiểm tra mã trạng thái HTTP == 200 để không nhầm trang lỗi 403/404/502 thành JSON hoặc bộ cài hỏng chữ ký.
        const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
        const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
        let mut status_code: u32 = 0;
        let mut status_len: u32 = size_of::<u32>() as u32;
        let status_ok = ok
            && WinHttpQueryHeaders(
                h_req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                ptr::null(),
                (&mut status_code as *mut u32).cast::<c_void>(),
                &mut status_len,
                ptr::null_mut(),
            ) != 0
            && status_code == 200;
        let mut out = Vec::with_capacity(4096);
        let mut truncated = false;
        let mut read_failed = false;
        if status_ok {
            let mut chunk = [0u8; 8192];
            loop {
                let mut read: u32 = 0;
                if WinHttpReadData(
                    h_req,
                    chunk.as_mut_ptr().cast::<c_void>(),
                    chunk.len() as u32,
                    &mut read,
                ) == 0
                {
                    read_failed = true;
                    break;
                }
                if read == 0 {
                    break;
                }
                if out.len().saturating_add(read as usize) > max_bytes {
                    truncated = true;
                    break;
                }
                out.extend_from_slice(&chunk[..read as usize]);
            }
        }
        let _ = WinHttpCloseHandle(h_req);
        let _ = WinHttpCloseHandle(h_conn);
        let _ = WinHttpCloseHandle(h_sess);
        if !ok {
            return Err("WinHttp request failed".to_owned());
        }
        if !status_ok {
            return Err(format!("HTTP {status_code}"));
        }
        if read_failed {
            return Err("WinHttpReadData failed".to_owned());
        }
        if truncated {
            return Err("tệp tải về vượt quá giới hạn kích thước cho phép".to_owned());
        }
        Ok(out)
    }
}

/// Tải văn bản UTF-8 qua WinHTTP gốc (0 tiến trình phụ).
fn winhttp_get_https(host: &str, path: &str, max_bytes: usize) -> Result<String, String> {
    let bytes = winhttp_get_bytes(host, path, max_bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn extract_json_tag_name(body: &str) -> String {
    crate::win_os::extract_release_tag(body)
}

/// Query GitHub for the latest release via native `winhttp.dll` (zero `powershell.exe` spawn).
/// Dùng `github.com/npst6/EnVi/releases/latest` (Accept: application/json) thay cho `api.github.com`
/// để không bao giờ dính giới hạn 60 req/giờ trên IP văn phòng dùng chung.
static LAST_UPDATE_CHECK_SECS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static UPDATE_FAIL_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static LAST_UPDATE_FAIL_SECS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn now_unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn record_update_install_failure() {
    UPDATE_FAIL_COUNT.fetch_add(1, Ordering::Relaxed);
    LAST_UPDATE_FAIL_SECS.store(now_unix_secs(), Ordering::Relaxed);
}

fn can_attempt_auto_install() -> bool {
    let fails = UPDATE_FAIL_COUNT.load(Ordering::Relaxed);
    let last_fail = LAST_UPDATE_FAIL_SECS.load(Ordering::Relaxed);
    crate::win_os::should_attempt_auto_install(fails, now_unix_secs().saturating_sub(last_fail))
}

/// Hỏi GitHub thẻ mới nhất rồi xem đã đủ tệp băm + chữ ký để mời cập nhật chưa.
/// Trả về thẻ, kết luận, và lý do khi chưa kiểm được chữ ký; `Err` khi không hỏi được GitHub.
fn look_for_newer_release() -> Result<(String, crate::host_policy::UpdateVerdict, String), String> {
    let raw = winhttp_get_bytes_with_headers(
        "github.com",
        "/npst6/EnVi/releases/latest",
        64 * 1024,
        Some("Accept: application/json\r\n"),
    )?;
    let tag = extract_json_tag_name(&String::from_utf8_lossy(&raw));
    // Trang lỗi hay JSON lạ không có thẻ là "không kiểm được", không phải "đang ở bản mới nhất".
    if envi_runtime::parse_semver_tag(&tag).is_none() {
        return Err(format!("phản hồi không có thẻ phiên bản hợp lệ ({tag:?})"));
    }
    let newer = envi_runtime::is_newer_version(&tag, env!("CARGO_PKG_VERSION"));
    let (mut lists_installer, mut signature_len, mut why) = (None, None, String::new());
    if newer {
        // Chỉ mời cập nhật khi đã có đủ SHA256SUMS.txt chứa EnVi-Setup.exe và SHA256SUMS.sig (64 byte).
        let base = format!("/npst6/EnVi/releases/download/{tag}");
        match winhttp_get_https("github.com", &format!("{base}/SHA256SUMS.txt"), 64 * 1024) {
            Ok(sums) => lists_installer = Some(sums.contains("EnVi-Setup.exe")),
            Err(e) => why = format!("SHA256SUMS.txt: {e}"),
        }
        match winhttp_get_bytes("github.com", &format!("{base}/SHA256SUMS.sig"), 4 * 1024) {
            Ok(sig) => signature_len = Some(sig.len()),
            Err(e) => why = format!("{why} SHA256SUMS.sig: {e}"),
        }
        if why.is_empty() {
            why = "tệp băm chưa ghi bộ cài hoặc chữ ký sai cỡ".to_owned();
        }
    }
    let verdict = crate::host_policy::update_verdict(newer, lists_installer, signature_len);
    Ok((tag, verdict, why))
}

fn check_for_update(manual: bool) {
    use crate::host_policy::UpdateVerdict;
    LAST_UPDATE_CHECK_SECS.store(now_unix_secs(), Ordering::Relaxed);
    match look_for_newer_release() {
        Ok((tag, UpdateVerdict::Ready, _)) => {
            if let Ok(mut t) = UPDATE_TAG.lock() {
                if *t != tag {
                    UPDATE_FAIL_COUNT.store(0, Ordering::Relaxed);
                    LAST_UPDATE_FAIL_SECS.store(0, Ordering::Relaxed);
                }
                t.clone_from(&tag);
            }
            write_update_log(&format!("có bản mới {tag}"));
            if manual {
                start_update_install(false);
            }
        }
        Ok((_, UpdateVerdict::UpToDate, _)) => {
            write_update_log("đang ở bản mới nhất");
            if manual {
                tell(&format!(
                    "{} (v{})",
                    tr("Đang ở bản mới nhất", "Up to date"),
                    env!("CARGO_PKG_VERSION")
                ));
            }
        }
        // Rà soát 02/01/2027: nhánh này từng rơi vào "Đang ở bản mới nhất" dù đã thấy thẻ mới hơn.
        Ok((tag, UpdateVerdict::NewerButUnverified, why)) => {
            write_update_log(&format!("LỖI kiểm tra: có bản mới {tag} nhưng chưa kiểm được chữ ký ({why})"));
            if manual {
                tell(&format!(
                    "{} {tag}. {}",
                    tr("Có bản mới", "A newer version exists:"),
                    tr(
                        "Chưa tải được tệp chữ ký để kiểm, hãy thử lại sau.",
                        "Its signature files could not be fetched yet. Please try again later."
                    )
                ));
            }
        }
        Err(e) => {
            write_update_log(&format!("LỖI kiểm tra: {e}"));
            if manual {
                tell(tr(
                    "Không kiểm tra được bản mới. Hãy xem lại kết nối mạng.",
                    "Could not check for updates. Check your network connection.",
                ));
            }
        }
    }
}

fn spawn_update_checker() {
    // Dọn sạch thư mục cài đặt tạm và tệp `EnVi.exe.old` còn sót từ lần tự cập nhật trước.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let _ = std::fs::remove_file(dir.join("EnVi.exe.old"));
        }
    }
    for env_var in ["ProgramFiles", "LOCALAPPDATA"] {
        if let Ok(base) = std::env::var(env_var) {
            let upd_root = std::path::PathBuf::from(base).join("EnVi").join("updates");
            let _ = std::fs::remove_dir_all(upd_root);
        }
    }
    let _ = std::thread::Builder::new()
        .name("envi-update-check".to_owned())
        .spawn(|| {
            lower_background_thread_priority();
            std::thread::sleep(std::time::Duration::from_secs(3));
            let mut dict_synced = false;
            loop {
                let allow_auto = win_config_path()
                    .map(|p| envi_runtime::load_config_with_backup(&p).auto_update)
                    .unwrap_or(true);
                if allow_auto {
                    if !dict_synced {
                        dict_synced = ensure_sidecar_dict();
                    }
                    if UPDATE_BUSY.load(Ordering::Relaxed) == 0 {
                        check_for_update(false);
                    }
                    if !pending_update_tag().is_empty()
                        && (settings::is_admin() || portable_install_dir().is_some())
                        && can_attempt_auto_install()
                    {
                        while idle_ms() < 5_000 {
                            std::thread::sleep(std::time::Duration::from_secs(2));
                        }
                        start_update_install(true);
                    }
                }
                if crate::win_os::should_trim_working_set(idle_ms()) {
                    settings::trim_working_set();
                }
                // Nhịp kiểm nền là 30 phút (1 800 giây), không phải 6 giờ như chú thích cũ từng ghi.
                std::thread::sleep(std::time::Duration::from_secs(1_800));
            }
        });
}

/// Kiểm tra cập nhật ngầm ngay khi người dùng mở Cài đặt (giới hạn 1 lần/60 giây, tôn trọng `autoUpdate`).
fn spawn_quiet_check_if_stale() {
    let now_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let last = LAST_UPDATE_CHECK_SECS.load(Ordering::Relaxed);
    // Hàm này chạy trên luồng bắt phím (bấm vào khay): ở đây chỉ xét hai điều kiện có sẵn trong RAM,
    // còn đọc `autoUpdate` từ đĩa để luồng nền làm (rà soát 02/01/2027, mục 7).
    if !crate::win_os::should_check_update_on_open(
        true,
        UPDATE_BUSY.load(Ordering::Relaxed) != 0,
        now_s.saturating_sub(last),
    ) {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("envi-update-check-open".to_owned())
        .spawn(|| {
            let allow_auto = win_config_path()
                .map(|p| envi_runtime::load_config_with_backup(&p).auto_update)
                .unwrap_or(true);
            if !allow_auto {
                return;
            }
            check_for_update(false);
            if !pending_update_tag().is_empty()
                && (settings::is_admin() || portable_install_dir().is_some())
                && can_attempt_auto_install()
            {
                while idle_ms() < 5_000 {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
                start_update_install(true);
            }
        });
}

/// Trả về thư mục cài đặt nếu `EnVi.exe` đang chạy ở bản portable thuộc quyền ghi của user chuẩn
/// (ví dụ `%LOCALAPPDATA%\EnVi`), cho phép tự thay tệp không cần UAC.
fn portable_install_dir() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    let probe = dir.join(format!(".envi-write-test-{}", std::process::id()));
    std::fs::write(&probe, b"ok").ok()?;
    let _ = std::fs::remove_file(&probe);
    Some(dir)
}

/// Tự cập nhật ngầm cho bản portable không-Admin: tải `.zip` qua WinHTTP, kiểm chữ ký Ed25519 + SHA-256
/// trong RAM, giải nén bằng `tar.exe` có sẵn của Windows 10/11 (0 PowerShell), đổi tên `EnVi.exe` đang chạy
/// sang `.old` rồi đặt bản mới vào chỗ cũ.
fn download_and_apply_portable_zip(
    tag: &str,
    install_dir: &std::path::Path,
) -> Result<String, String> {
    #[cfg(target_arch = "aarch64")]
    let zip_name = "EnVi-windows-arm64.zip";
    #[cfg(target_arch = "x86")]
    let zip_name = "EnVi-windows-x86.zip";
    #[cfg(not(any(target_arch = "x86", target_arch = "aarch64")))]
    let zip_name = "EnVi-windows-x64.zip";

    let base = format!("/npst6/EnVi/releases/download/{tag}");
    let sums = winhttp_get_bytes("github.com", &format!("{base}/SHA256SUMS.txt"), 64 * 1024)?;
    let sig = winhttp_get_bytes("github.com", &format!("{base}/SHA256SUMS.sig"), 4 * 1024)?;
    let zip_bytes = winhttp_get_bytes("github.com", &format!("{base}/{zip_name}"), 32 * 1024 * 1024)?;
    if zip_bytes.len() < 4096 {
        return Err(tr("không tải được gói cập nhật", "update archive did not download").to_owned());
    }
    let sha_hex = envi_runtime::sha256_hex(&zip_bytes);
    if !envi_runtime::verify_update_trusted(tag, &sums, &sig, zip_name, &sha_hex) {
        return Err(tr("chữ ký không hợp lệ, không cài", "invalid signature, not installed").to_owned());
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let pf_env = std::env::var_os("ProgramFiles").map(std::path::PathBuf::from);
    let stage = crate::win_os::select_zip_stage_root(
        settings::is_admin(),
        pf_env.as_deref(),
        &std::env::temp_dir(),
    )
    .join(format!("p-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&stage)
        .map_err(|e| format!("không tạo được thư mục tạm: {e}"))?;
    let zip_path = stage.join(zip_name);
    std::fs::write(&zip_path, &zip_bytes).map_err(|e| format!("không ghi được zip: {e}"))?;
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_owned());
    let tar = std::path::PathBuf::from(root).join("System32").join("tar.exe");
    let status = crate::win32_spawn::quiet_command(tar)
        .args(["-xf"])
        .arg(&zip_path)
        .args(["-C"])
        .arg(&stage)
        .status()
        .map_err(|e| format!("không giải nén được zip bằng tar.exe: {e}"))?;
    if !status.success() || !stage.join("EnVi.exe").is_file() {
        let _ = std::fs::remove_dir_all(&stage);
        return Err("gói cập nhật thiếu EnVi.exe".to_owned());
    }
    let cur_exe = install_dir.join("EnVi.exe");
    let old_exe = install_dir.join("EnVi.exe.old");
    let _ = std::fs::remove_file(&old_exe);
    std::fs::rename(&cur_exe, &old_exe)
        .map_err(|e| format!("không đổi tên được EnVi.exe đang chạy: {e}"))?;
    if let Err(e) = std::fs::copy(stage.join("EnVi.exe"), &cur_exe) {
        // Hoàn nguyên ngay nếu chép lỗi để không mất bản đang dùng.
        let _ = std::fs::rename(&old_exe, &cur_exe);
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!("không ghi được EnVi.exe mới: {e}"));
    }
    // Cập nhật kèm từ điển mở rộng rời `envi.dict` nếu gói `.zip` có mang theo.
    if stage.join("envi.dict").is_file() {
        let _ = std::fs::copy(stage.join("envi.dict"), install_dir.join("envi.dict"));
    }
    // Dọn các tệp rời thừa từ bản cũ (EnVi.exe nay đã tự mang biểu tượng & lõi tất cả trong 1).
    let _ = std::fs::remove_file(install_dir.join("adapter_win.dll"));
    let _ = std::fs::remove_file(install_dir.join("EnVi.ico"));
    let _ = std::fs::remove_dir_all(&stage);
    Ok(cur_exe.to_string_lossy().into_owned())
}

fn spawn_manual_check() {
    let _ = std::thread::Builder::new()
        .name("envi-update-check-now".to_owned())
        .spawn(|| check_for_update(true));
}

/// Tải bộ cài + tệp băm + chữ ký Ed25519 bằng WinHTTP thuần (0 PowerShell), kiểm chữ ký
/// ngay trong RAM rồi mới ghi `EnVi-Setup.exe` ra đĩa.
fn download_and_verify_installer(tag: &str) -> Result<String, String> {
    let base = format!("/npst6/EnVi/releases/download/{tag}");
    let sums = winhttp_get_bytes("github.com", &format!("{base}/SHA256SUMS.txt"), 64 * 1024)?;
    let sig = winhttp_get_bytes("github.com", &format!("{base}/SHA256SUMS.sig"), 4 * 1024)?;
    let exe_bytes = winhttp_get_bytes(
        "github.com",
        &format!("{base}/EnVi-Setup.exe"),
        32 * 1024 * 1024,
    )?;
    if exe_bytes.len() < 4096 {
        return Err(tr("không tải được bộ cài", "the installer did not download").to_owned());
    }
    let sha_hex = envi_runtime::sha256_hex(&exe_bytes);
    if !envi_runtime::verify_update_trusted(tag, &sums, &sig, "EnVi-Setup.exe", &sha_hex) {
        return Err(tr(
            "chữ ký không hợp lệ, không cài",
            "invalid signature, not installed",
        )
        .to_owned());
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let unique = format!("{}-{stamp}", std::process::id());
    let dir = std::env::var("ProgramFiles")
        .ok()
        .map(|p| {
            std::path::PathBuf::from(p)
                .join("EnVi")
                .join("updates")
                .join(&unique)
        })
        .filter(|d| std::fs::create_dir_all(d).is_ok())
        .or_else(|| {
            std::env::var("LOCALAPPDATA")
                .ok()
                .map(|p| {
                    std::path::PathBuf::from(p)
                        .join("EnVi")
                        .join("updates")
                        .join(&unique)
                })
                .filter(|d| std::fs::create_dir_all(d).is_ok())
        })
        .ok_or_else(|| {
            tr("không tạo được thư mục tạm cập nhật", "could not create update folder").to_owned()
        })?;
    let exe_path = dir.join("EnVi-Setup.exe");
    std::fs::write(&exe_path, &exe_bytes)
        .map_err(|e| format!("{}: {e}", tr("không ghi được bộ cài", "could not save installer")))?;
    Ok(exe_path.to_string_lossy().into_owned())
}

/// Tải, kiểm chữ ký rồi chạy bộ cài. `quiet`: máy tự làm nên hỏng thì chỉ ghi nhật ký.
fn start_update_install(quiet: bool) {
    let tag = pending_update_tag();
    if envi_runtime::parse_semver_tag(&tag).is_none() {
        spawn_manual_check();
        return;
    }
    if UPDATE_BUSY.swap(1, Ordering::Relaxed) != 0 {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("envi-update-install".to_owned())
        .spawn(move || {
            let notify = |text: &str| {
                if !quiet {
                    notify(text);
                }
            };
            // Ưu tiên cập nhật tàng hình tại chỗ bằng `.zip` (577 KB, 0 nháy bảng, 0 Inno Setup, 0 PowerShell)
            // cho MỌI bản có quyền ghi vào thư mục cài đặt (gồm cả bản Admin ở Program Files lẫn bản Portable).
            // Chỉ fallback sang `EnVi-Setup.exe /VERYSILENT` khi không có quyền ghi vào thư mục cài đặt.
            if let Some(dir) = portable_install_dir() {
                match download_and_apply_portable_zip(&tag, &dir) {
                    Ok(new_exe) => {
                        write_update_log(&format!("đã cập nhật tàng hình {tag}, khởi động lại"));
                        // Nhả mutex trước khi mở: bản mới thấy còn mutex sẽ tưởng EnVi đang chạy
                        // và tự thoát, rồi bản cũ đóng theo nên không còn bộ gõ nào.
                        release_instance_lock();
                        if let Err(e) = crate::win32_spawn::quiet_command(&new_exe)
                            .current_dir(&dir)
                            .spawn()
                        {
                            // Tệp đã thay xong, lần mở sau dùng bản mới; nhả khóa cập nhật để không bị kẹt.
                            UPDATE_BUSY.store(0, Ordering::Relaxed);
                            write_update_log(&format!("LỖI mở lại sau cập nhật {tag}: {e}"));
                            return;
                        }
                        let tray = TRAY_HWND_G.load(Ordering::Acquire) as *mut c_void;
                        if !tray.is_null() {
                            // SAFETY: gửi WM_CLOSE đóng sạch phiên cũ để bản mới tiếp quản khay.
                            unsafe {
                                let _ = PostMessageW(tray, 0x0010, 0, 0);
                            }
                        }
                        return;
                    }
                    Err(e) => {
                        record_update_install_failure();
                        UPDATE_BUSY.store(0, Ordering::Relaxed);
                        write_update_log(&format!("LỖI cập nhật tàng hình {tag}: {e}"));
                        notify(&format!("{}: {e}.", tr("Chưa cập nhật được", "Update failed")));
                        return;
                    }
                }
            }
            let result = download_and_verify_installer(&tag);
            match result {
                Ok(exe) => {
                    write_update_log(&format!("đã tải & xác thực {tag}, chạy bộ cài"));
                    let verb = to_wide_null("runas");
                    let file = to_wide_null(&exe);
                    let params = to_wide_null("/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-");
                    // SAFETY: NUL-terminated wide strings live across `ShellExecuteW`.
                    // `runas` shows no prompt when EnVi already runs elevated.
                    let rc = unsafe {
                        ShellExecuteW(
                            ptr::null_mut(),
                            verb.as_ptr(),
                            file.as_ptr(),
                            params.as_ptr(),
                            ptr::null(),
                            0,
                        )
                    };
                    if rc <= 32 {
                        record_update_install_failure();
                        UPDATE_BUSY.store(0, Ordering::Relaxed);
                        write_update_log("người dùng hủy UAC hoặc không chạy được bộ cài");
                        notify(tr(
                            "Chưa cập nhật: bộ cài không được chạy.",
                            "Not updated: the installer was not started.",
                        ));
                    } else {
                        // Safety valve: if the external installer fails or is cancelled without
                        // replacing us, unlock `UPDATE_BUSY` after 60s so updates never stay wedged.
                        std::thread::sleep(std::time::Duration::from_secs(60));
                        UPDATE_BUSY.store(0, Ordering::Relaxed);
                    }
                }
                Err(e) => {
                    record_update_install_failure();
                    UPDATE_BUSY.store(0, Ordering::Relaxed);
                    write_update_log(&format!("LỖI cập nhật {tag}: {e}"));
                    notify(&format!("{}: {e}.", tr("Chưa cập nhật được", "Update failed")));
                }
            }
        });
}

