// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

//! Gõ tắt, danh sách ứng dụng và tên máy từ xa nằm trên đĩa ở dạng mã hóa, giống bản Mac.
//! Khóa là của Windows (DPAPI), gắn với tài khoản đăng nhập nên không bao giờ hiện hộp thoại.

use envi_runtime::{
    load_config_with_backup, parse_config_json, save_config_atomic, serialize_config,
    EnViRuntimeConfig,
};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

/// Một khóa cho mọi lần "đọc - sửa - ghi" cấu hình trong tiến trình (rà soát 02/01/2027): khay, cửa sổ
/// Cài đặt và luồng lưu từ vừa học từng tự đọc rồi ghi đè lên nhau, làm mất thay đổi của nhau.
static WRITE_LOCK: Mutex<()> = Mutex::new(());

/// Biến đổi có thể thất bại: khóa của tài khoản khác, hồ sơ người dùng hỏng.
type Cipher = fn(&[u8]) -> Option<Vec<u8>>;

#[cfg(target_os = "windows")]
fn is_winpe() -> bool {
    crate::win32_startup::is_winpe()
}

#[cfg(not(target_os = "windows"))]
const fn is_winpe() -> bool {
    false
}

/// Chế độ Portable USB: có `portable.flag` cùng thư mục với `config.json` → không khóa cứng DPAPI theo 1 máy.
fn is_portable(path: &Path) -> bool {
    path.parent()
        .is_some_and(|dir| dir.join("portable.flag").is_file())
}

pub fn load(path: &Path) -> EnViRuntimeConfig {
    if is_winpe() || is_portable(path) {
        return load_config_with_backup(path);
    }
    unseal(load_config_with_backup(path), dpapi::unprotect)
}

pub fn save(path: &Path, cfg: &EnViRuntimeConfig) -> std::io::Result<()> {
    // Chống symlink/reparse-point hijacking trước khi ghi cấu hình nhạy cảm.
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "refusing to overwrite symlink config file",
            ));
        }
    }
    if is_winpe() || is_portable(path) {
        return save_config_atomic(path, cfg);
    }
    save_config_atomic(path, &seal(cfg, dpapi::protect))
}

/// Đọc bản mới nhất trên đĩa, sửa, rồi ghi lại. Mọi nơi muốn đổi cấu hình (cửa sổ Cài đặt, khay,
/// luồng lưu từ vừa học) phải đi qua đây thay vì tự `load` rồi `save`.
pub fn save_change(
    path: &Path,
    edit: impl FnOnce(&mut EnViRuntimeConfig),
) -> std::io::Result<EnViRuntimeConfig> {
    save_change_if(path, |cfg| {
        edit(cfg);
        true
    })
}

/// Như `save_change`, nhưng `edit` trả về `false` khi không có gì đổi thì không ghi đĩa.
pub fn save_change_if(
    path: &Path,
    edit: impl FnOnce(&mut EnViRuntimeConfig) -> bool,
) -> std::io::Result<EnViRuntimeConfig> {
    // Khóa bị "nhiễm độc" chỉ nghĩa là một luồng khác panic giữa chừng; tệp vẫn ghi nguyên tử nên dùng tiếp.
    let _writing = WRITE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let mut cfg = load(path);
    if edit(&mut cfg) {
        save(path, &cfg)?;
    }
    Ok(cfg)
}

/// Thêm những từ chưa có (không phân biệt hoa thường). Trả về `true` nếu danh sách đổi.
pub fn add_new_words(list: &mut Vec<String>, words: impl IntoIterator<Item = String>) -> bool {
    let mut changed = false;
    for word in words {
        if !list.iter().any(|known| known.eq_ignore_ascii_case(&word)) {
            list.push(word);
            changed = true;
        }
    }
    changed
}

/// Đặt `name` có / không có trong danh sách (không phân biệt hoa thường). Ghi trạng thái đích chứ
/// không "đảo", để thay đổi xếp hàng chờ ghi vẫn đúng dù danh sách trên đĩa vừa bị nơi khác sửa.
pub fn set_listed(list: &mut Vec<String>, name: &str, listed: bool) -> bool {
    let before = list.len();
    list.retain(|entry| !entry.eq_ignore_ascii_case(name));
    let was_listed = list.len() != before;
    if listed {
        list.push(name.to_owned());
    }
    was_listed != listed
}

/// Tệp của bản cũ để chữ thường: mã hóa ngay khi mở app. Ghi hai lần để bản sao lưu cũng hết chữ thường.
pub fn seal_old_file(path: &Path) {
    if is_winpe() || is_portable(path) {
        return;
    }
    let _writing = WRITE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    if has_private(&load_config_with_backup(path)) {
        let cfg = load(path);
        let _ = save(path, &cfg).and_then(|()| save(path, &cfg));
    }
}

fn has_private(cfg: &EnViRuntimeConfig) -> bool {
    !(cfg.macros.is_empty()
        && cfg.bypass_apps.is_empty()
        && cfg.remote_hosts.is_empty()
        && cfg.never_accent_words.is_empty())
}

fn seal(cfg: &EnViRuntimeConfig, protect: Cipher) -> EnViRuntimeConfig {
    let mut out = cfg.clone();
    // Còn phần chưa mở được thì giữ nguyên nó; mục mới thêm để chữ thường còn hơn mất cái nào.
    if !cfg.sealed.is_empty() || !has_private(cfg) {
        return out;
    }
    let private = EnViRuntimeConfig {
        macros: cfg.macros.clone(),
        bypass_apps: cfg.bypass_apps.clone(),
        remote_hosts: cfg.remote_hosts.clone(),
        never_accent_words: cfg.never_accent_words.clone(),
        ..EnViRuntimeConfig::default()
    };
    let mut plain_bytes = serialize_config(&private, None).into_bytes();
    let sealed = protect(&plain_bytes);
    plain_bytes.fill(0);
    if let Some(bytes) = sealed {
        out.sealed = bytes.iter().map(|b| format!("{b:02x}")).collect();
        out.macros.clear();
        out.bypass_apps.clear();
        out.remote_hosts.clear();
        out.never_accent_words.clear();
    }
    out
}

fn unseal(mut cfg: EnViRuntimeConfig, unprotect: Cipher) -> EnViRuntimeConfig {
    let mut raw = match from_hex(&cfg.sealed).and_then(|bytes| unprotect(&bytes)) {
        Some(b) => b,
        None => return cfg,
    };
    let parsed = std::str::from_utf8(&raw).ok().map(parse_config_json);
    raw.fill(0);
    let Some(private) = parsed else {
        return cfg;
    };
    for (key, value) in private.macros {
        cfg.macros.entry(key).or_insert(value);
    }
    for (mine, theirs) in [
        (&mut cfg.bypass_apps, private.bypass_apps),
        (&mut cfg.remote_hosts, private.remote_hosts),
        (&mut cfg.never_accent_words, private.never_accent_words),
    ] {
        for item in theirs {
            if !mine.contains(&item) {
                mine.push(item);
            }
        }
    }
    cfg.sealed.clear();
    cfg
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    if text.is_empty() || text.len() % 2 != 0 || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

#[cfg(not(target_os = "windows"))]
mod dpapi {
    pub fn protect(_: &[u8]) -> Option<Vec<u8>> {
        None
    }
    pub fn unprotect(_: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod dpapi {
    use std::ffi::c_void;
    use std::ptr;

    /// Không bao giờ hiện hộp thoại.
    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    #[repr(C)]
    struct Blob {
        len: u32,
        data: *mut u8,
    }

    type Transform = unsafe extern "system" fn(
        *const Blob,
        *const c_void,
        *const Blob,
        *const c_void,
        *const c_void,
        u32,
        *mut Blob,
    ) -> i32;

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            input: *const Blob,
            description: *const c_void,
            entropy: *const Blob,
            reserved: *const c_void,
            prompt: *const c_void,
            flags: u32,
            output: *mut Blob,
        ) -> i32;
        fn CryptUnprotectData(
            input: *const Blob,
            description: *const c_void,
            entropy: *const Blob,
            reserved: *const c_void,
            prompt: *const c_void,
            flags: u32,
            output: *mut Blob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
    }

    pub fn protect(bytes: &[u8]) -> Option<Vec<u8>> {
        run(CryptProtectData, bytes)
    }

    pub fn unprotect(bytes: &[u8]) -> Option<Vec<u8>> {
        run(CryptUnprotectData, bytes)
    }

    fn run(transform: Transform, bytes: &[u8]) -> Option<Vec<u8>> {
        let input = Blob {
            len: u32::try_from(bytes.len()).ok()?,
            data: bytes.as_ptr().cast_mut(),
        };
        let mut output = Blob {
            len: 0,
            data: ptr::null_mut(),
        };
        // SAFETY: `input` trỏ vào `bytes` còn sống suốt lời gọi và hàm chỉ đọc nó. Khi thành công, `output`
        // là vùng nhớ `len` byte do Windows cấp, được chép ra rồi trả lại đúng một lần bằng `LocalFree`.
        unsafe {
            let ok = transform(
                &input,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            );
            if ok == 0 || output.data.is_null() {
                return None;
            }
            let copy = std::slice::from_raw_parts(output.data, output.len as usize).to_vec();
            let _ = LocalFree(output.data.cast());
            Some(copy)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flip(bytes: &[u8]) -> Option<Vec<u8>> {
        Some(bytes.iter().map(|b| b ^ 0x5A).collect())
    }
    fn refuse(_: &[u8]) -> Option<Vec<u8>> {
        None
    }
    fn sample() -> EnViRuntimeConfig {
        EnViRuntimeConfig {
            macros: [("dc".to_owned(), "Số 1\nHà Nội".to_owned())].into(),
            bypass_apps: vec!["code.exe".to_owned()],
            ..EnViRuntimeConfig::default()
        }
    }

    #[test]
    fn private_part_is_hidden_on_disk_and_comes_back_whole() {
        let on_disk = serialize_config(&seal(&sample(), flip), None);
        assert!(!on_disk.contains("Hà Nội") && !on_disk.contains("code.exe"));
        assert_eq!(unseal(parse_config_json(&on_disk), flip), sample());
    }

    #[test]
    fn unreadable_part_is_kept_and_new_entries_are_not_lost() {
        let sealed = seal(&sample(), flip);
        let mut locked = unseal(sealed.clone(), refuse);
        assert_eq!(locked.sealed, sealed.sealed);
        locked.macros.insert("moi".to_owned(), "Từ mới".to_owned());
        let back = unseal(seal(&locked, flip), flip);
        assert_eq!(back.macros.len(), 2);
        assert_eq!(back.sealed, "");
    }

    #[test]
    fn no_key_keeps_plain_text_and_garbage_is_ignored() {
        assert_eq!(seal(&sample(), refuse), sample());
        for junk in ["abc", "zz", "ếế"] {
            let mut cfg = sample();
            cfg.sealed = junk.to_owned();
            assert_eq!(unseal(cfg.clone(), flip), cfg);
        }
    }

    fn scratch_config(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("envi-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        dir.join("config.json")
    }

    /// Rà soát 02/01/2027: khay, cửa sổ Cài đặt và luồng lưu từ vừa học cùng "đọc - sửa - ghi" một
    /// tệp mà không có khóa, nên thay đổi của luồng này bị luồng kia ghi đè mất.
    #[test]
    fn changes_from_several_threads_are_all_kept() {
        const THREADS: usize = 6;
        const PER_THREAD: usize = 8;
        let path = scratch_config("config-lock");
        let workers: Vec<_> = (0..THREADS)
            .map(|t| {
                let path = path.clone();
                std::thread::spawn(move || {
                    for i in 0..PER_THREAD {
                        let word = format!("tu{t}x{i}");
                        let saved = save_change_if(&path, |cfg| {
                            add_new_words(&mut cfg.never_accent_words, [word])
                        });
                        assert!(saved.is_ok(), "{saved:?}");
                    }
                })
            })
            .collect();
        // Cùng lúc đó người dùng đổi một công tắc ở cửa sổ Cài đặt.
        let toggled = save_change(&path, |cfg| cfg.auto_update = false);
        assert!(toggled.is_ok());
        for worker in workers {
            assert!(worker.join().is_ok());
        }
        let on_disk = load(&path);
        assert_eq!(on_disk.never_accent_words.len(), THREADS * PER_THREAD);
        assert!(!on_disk.auto_update);
        if let Some(dir) = path.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn learned_words_merge_without_duplicates_and_report_whether_anything_changed() {
        let mut list = vec!["Email".to_owned()];
        assert!(!add_new_words(&mut list, ["email".to_owned()]));
        assert!(add_new_words(
            &mut list,
            ["EMAIL".to_owned(), "wifi".to_owned(), "WiFi".to_owned()]
        ));
        assert_eq!(list, ["Email", "wifi"]);
    }

    #[test]
    fn bypass_switch_writes_the_target_state_so_a_replayed_change_is_harmless() {
        let mut list = vec!["Code.exe".to_owned(), "game.exe".to_owned()];
        assert!(set_listed(&mut list, "code.exe", false));
        assert_eq!(list, ["game.exe"]);
        // Ghi lại lần nữa (thay đổi xếp hàng sau khi nơi khác đã bỏ app này) không bật ngược lại.
        assert!(!set_listed(&mut list, "CODE.EXE", false));
        assert_eq!(list, ["game.exe"]);
        assert!(set_listed(&mut list, "code.exe", true));
        assert!(!set_listed(&mut list, "Code.exe", true));
        assert_eq!(list, ["game.exe", "Code.exe"]);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_key_round_trips() {
        let cfg = seal(&sample(), dpapi::protect);
        assert!(!cfg.sealed.is_empty());
        assert_eq!(unseal(cfg, dpapi::unprotect), sample());
    }
}
