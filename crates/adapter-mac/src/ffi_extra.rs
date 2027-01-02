// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Các hàm FFI bổ sung cho macOS (từ điển rời, RTF, con trỏ `{cursor}`, múi giờ, từ không bỏ dấu).

/// Nạp từ điển mở rộng `envi.dict` vào RAM.
///
/// # Safety
/// `data` có thể là NULL; nếu khác NULL phải trỏ tới vùng nhớ hợp lệ dài tối thiểu `len` byte.
#[no_mangle]
pub unsafe extern "C" fn envi_mac_load_sidecar_dict(data: *const u8, len: usize) -> u8 {
    if data.is_null() || len == 0 || len > 8 * 1024 * 1024 {
        return 0;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Đã kiểm `data` khác NULL và `len` nằm trong giới hạn 8 MiB.
        let slice = unsafe { std::slice::from_raw_parts(data, len) };
        u8::from(core_ime::sidecar_dict::load_sidecar_dict_bytes(slice))
    }));
    res.unwrap_or(0)
}

/// Chuyển mã chuỗi Rich Text Format (RTF) giữ nguyên toàn bộ định dạng Word/Pages/Excel.
/// Người gọi phải giải phóng chuỗi trả về bằng `envi_mac_free_string`.
///
/// # Safety
/// `rtf_utf8` có thể là NULL; nếu khác NULL phải là chuỗi C kết thúc bằng NUL hợp lệ.
#[no_mangle]
pub unsafe extern "C" fn envi_mac_convert_rtf(rtf_utf8: *const c_char, mode: u8) -> *mut c_char {
    if rtf_utf8.is_null() {
        return ptr::null_mut();
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `rtf_utf8` đã được kiểm tra khác NULL và là chuỗi C kết thúc NUL.
        let s = unsafe { CStr::from_ptr(rtf_utf8) }.to_string_lossy();
        let converted = core_ime::convert_rtf_charset(&s, mode);
        CString::new(converted)
            .map(CString::into_raw)
            .unwrap_or(ptr::null_mut())
    }));
    res.unwrap_or(ptr::null_mut())
}

/// Bật/tắt chế độ Telex mở rộng `w` đứng riêng → `ư`.
///
/// # Safety
/// `handle` phải là NULL hoặc con trỏ sống hợp lệ từ `envi_mac_new`.
#[no_mangle]
pub unsafe extern "C" fn envi_mac_set_w_standalone_u_horn(handle: *mut EnViMacHandle, enabled: u8) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Con trỏ đã kiểm khác NULL và được bảo vệ bằng Mutex bên trong.
        let h = unsafe { &*handle };
        h.with_session(|s| {
            let mut cfg = s.engine().config().clone();
            cfg.w_standalone_u_horn = enabled != 0;
            s.set_config(cfg);
        });
    }));
}

/// Lấy và xóa số bước mũi tên trái cần lùi sau khi bung gõ tắt `{cursor}`.
///
/// # Safety
/// `handle` phải là NULL hoặc con trỏ hợp lệ từ `envi_mac_new`.
#[no_mangle]
pub unsafe extern "C" fn envi_mac_take_cursor_left(handle: *mut EnViMacHandle) -> usize {
    if handle.is_null() {
        return 0;
    }
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `handle` đã kiểm khác NULL.
        unsafe { &*handle }.with_session(|s| s.engine_mut().take_cursor_left())
    }))
    .unwrap_or(0)
}

/// Đặt độ lệch múi giờ cục bộ (giây so với UTC) cho biến gõ tắt `{date}`/`{time}`.
///
/// # Safety
/// `handle` phải là NULL hoặc con trỏ hợp lệ từ `envi_mac_new`.
#[no_mangle]
pub unsafe extern "C" fn envi_mac_set_tz_offset_secs(handle: *mut EnViMacHandle, offset_secs: i32) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `handle` đã kiểm khác NULL.
        unsafe { &*handle }
            .with_session(|s| s.engine_mut().dictionary_mut().set_tz_offset_secs(offset_secs));
    }));
}

/// Nạp danh sách từ không bỏ dấu (mỗi từ một dòng UTF-8).
///
/// # Safety
/// `handle` và `lines_utf8` phải là NULL hoặc con trỏ hợp lệ.
#[no_mangle]
pub unsafe extern "C" fn envi_mac_set_never_accent_words(
    handle: *mut EnViMacHandle,
    lines_utf8: *const c_char,
) {
    if handle.is_null() || lines_utf8.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `handle` và `lines_utf8` đã kiểm khác NULL.
        let s = unsafe { CStr::from_ptr(lines_utf8) }.to_string_lossy();
        let words: Vec<String> = s
            .lines()
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect();
        unsafe { &*handle }.with_session(|sess| sess.engine_mut().set_never_accent_words(&words));
    }));
}

/// Lấy các từ bộ lõi vừa tự học là "không bỏ dấu" (mỗi từ một dòng), để app lưu vào
/// `neverAccentWords`. Trả NULL khi không có từ mới; mỗi từ chỉ được trả một lần. Trước 02/01/2027
/// chỉ bản Windows lưu, bản Mac quên hết khi thoát.
/// Người gọi phải giải phóng chuỗi trả về bằng `envi_mac_free_string`.
///
/// # Safety
/// `handle` phải là NULL hoặc con trỏ sống hợp lệ từ `envi_mac_new`.
#[no_mangle]
pub unsafe extern "C" fn envi_mac_take_learned_words(handle: *mut EnViMacHandle) -> *mut c_char {
    if handle.is_null() {
        return ptr::null_mut();
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `handle` đã kiểm khác NULL; phiên gõ được bảo vệ bằng Mutex bên trong.
        let words = unsafe { &*handle }
            .with_session(|sess| sess.engine_mut().take_newly_learned_never_accent());
        if words.is_empty() {
            return ptr::null_mut();
        }
        CString::new(words.join("\n"))
            .map(CString::into_raw)
            .unwrap_or(ptr::null_mut())
    }));
    res.unwrap_or(ptr::null_mut())
}

/// Xóa các tệp đoạn gõ `loi-<giây>.txt` đã lưu quá 7 ngày trong thư mục `dir_utf8`
/// (chủ dự án chốt 02/01/2027: tệp chứa chữ thật thì không để lại mãi). Trả về số tệp đã xóa.
///
/// # Safety
/// `dir_utf8` có thể là NULL; nếu khác NULL phải là chuỗi C kết thúc bằng NUL hợp lệ.
#[no_mangle]
pub unsafe extern "C" fn envi_mac_prune_typing_reports(dir_utf8: *const c_char) -> u32 {
    if dir_utf8.is_null() {
        return 0;
    }
    let res = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `dir_utf8` đã được kiểm tra khác NULL và là chuỗi C kết thúc NUL.
        let dir = unsafe { CStr::from_ptr(dir_utf8) }.to_string_lossy().into_owned();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        if now == 0 {
            return 0;
        }
        let removed = envi_runtime::prune_typing_reports(std::path::Path::new(&dir), now);
        u32::try_from(removed).unwrap_or(u32::MAX)
    }));
    res.unwrap_or(0)
}
