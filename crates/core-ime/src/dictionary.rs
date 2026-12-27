// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Bảng từ điển / gõ tắt offline có giới hạn RAM cứng.
//! Thiết kế để luôn nằm gọn dưới trần bộ nhớ của bàn phím iOS (30–50 MiB).

use std::collections::BTreeMap;

use crate::tables::{is_vn_alpha, is_vn_upper, vn_to_lower, vn_to_upper, vn_to_upper_char};

/// Lỗi khi thêm mục vào bảng gõ tắt có giới hạn dung lượng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictError {
    MemoryLimitExceeded,
    EmptyKey,
}

/// Bảng gõ tắt offline tuân thủ chặt trần byte RAM `max_bytes`.
#[derive(Debug, Clone)]
pub struct BoundedDictionary {
    entries: BTreeMap<String, String>,
    used_bytes: usize,
    max_bytes: usize,
    tz_offset_secs: i32,
    now_unix_secs: Option<u64>,
}

impl BoundedDictionary {
    /// Tạo bảng gõ tắt rỗng với hạn mức bộ nhớ tối đa `max_bytes`.
    #[must_use]
    pub const fn new(max_bytes: usize) -> Self {
        Self {
            entries: BTreeMap::new(),
            used_bytes: 0,
            max_bytes,
            tz_offset_secs: 7 * 3600,
            now_unix_secs: None,
        }
    }

    /// Đặt độ lệch múi giờ cục bộ (tính bằng giây so với UTC, mặc định UTC+7) cho `{date}`/`{time}`.
    pub const fn set_tz_offset_secs(&mut self, offset_secs: i32) {
        self.tz_offset_secs = offset_secs;
    }

    /// Đặt thời gian Unix (giây) từ bên ngoài (dùng cho WASM/trình duyệt nơi không có `SystemTime::now()`).
    pub const fn set_now_unix_secs(&mut self, unix_secs: u64) {
        self.now_unix_secs = Some(unix_secs);
    }

    /// Chi phí bộ nhớ ước tính thêm cho mỗi nút trong `BTreeMap`.
    const ENTRY_OVERHEAD: usize = 64;
    /// Trần độ dài khóa và giá trị để ngăn macro quá dài làm nghẽn hàng đợi phím OS.
    pub const MAX_KEY_CHARS: usize = 32;
    pub const MAX_VALUE_CHARS: usize = 2048;

    /// Thêm hoặc ghi đè một mục gõ tắt (chuẩn hóa NFC và hạ chữ thường khóa để khớp mọi cách gõ).
    /// Trả lỗi `MemoryLimitExceeded` nếu vượt trần `max_bytes`.
    pub fn insert(&mut self, key: String, value: String) -> Result<(), DictError> {
        let normalized_key = crate::charset::normalize_vietnamese_nfd_to_nfc(&key);
        let clean_key: String = vn_to_lower(&normalized_key)
            .chars()
            .filter(|c| !c.is_control())
            .take(Self::MAX_KEY_CHARS)
            .collect();
        if clean_key.is_empty() {
            return Err(DictError::EmptyKey);
        }
        let normalized_val = crate::charset::normalize_vietnamese_nfd_to_nfc(&value);
        let clean_val: String = normalized_val
            .chars()
            .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
            .take(Self::MAX_VALUE_CHARS)
            .collect();
        let new_cost = clean_key
            .len()
            .saturating_add(clean_val.len())
            .saturating_add(Self::ENTRY_OVERHEAD);
        let old_cost = self.entries.get(&clean_key).map_or(0, |v| {
            clean_key
                .len()
                .saturating_add(v.len())
                .saturating_add(Self::ENTRY_OVERHEAD)
        });

        let projected = self
            .used_bytes
            .saturating_sub(old_cost)
            .saturating_add(new_cost);
        if projected > self.max_bytes {
            return Err(DictError::MemoryLimitExceeded);
        }

        self.entries.insert(clean_key, clean_val);
        self.used_bytes = projected;
        Ok(())
    }

    /// Tra cứu chính xác trước, nếu không thấy thì tra không phân biệt hoa/thường (`Vn`/`VN` → `vn`).
    #[must_use]
    pub fn lookup(&self, key: &str) -> Option<&str> {
        if let Some(v) = self.entries.get(key) {
            return Some(v.as_str());
        }
        let lower = vn_to_lower(key);
        self.entries.get(&lower).map(String::as_str)
    }

    /// Tra cứu và tự giữ kiểu viết hoa theo từ tắt vừa gõ (`VN` → IN HOA, `Vn` → Viết Hoa Chữ Đầu),
    /// đồng thời hỗ trợ biến gõ tắt động `{date}`, `{iso_date}`, `{time}`, `{datetime}` và `{cursor}`.
    #[must_use]
    pub fn lookup_smart_case(&self, key: &str) -> Option<String> {
        self.lookup_smart_case_with_cursor(key)
            .map(|(text, _)| text)
    }

    /// Giống `lookup_smart_case`, nhưng trả thêm số ký tự cần lùi con trỏ sang trái nếu mẫu chứa `{cursor}`.
    #[must_use]
    pub fn lookup_smart_case_with_cursor(&self, key: &str) -> Option<(String, usize)> {
        let (val, all_upper, first_upper) = if let Some(exact) = self.entries.get(key) {
            (exact.as_str(), false, false)
        } else {
            let lower = vn_to_lower(key);
            let val = self.entries.get(&lower)?;
            let mut chars = key.chars();
            let first = chars.next().is_some_and(is_vn_upper);
            let all = first
                && key.chars().filter(|&c| is_vn_alpha(c)).count() >= 2
                && key.chars().filter(|&c| is_vn_alpha(c)).all(is_vn_upper);
            (val.as_str(), all, first)
        };
        // Tách `{cursor}` và mở rộng biến động TRƯỚC khi đổi chữ hoa để không phá `{date}`/`{cursor}`.
        let (raw_before, raw_after) = split_cursor_parts(val);
        let mut before =
            expand_dynamic_tokens(&raw_before, self.tz_offset_secs, self.now_unix_secs);
        let mut after =
            raw_after.map(|s| expand_dynamic_tokens(&s, self.tz_offset_secs, self.now_unix_secs));
        if all_upper {
            before = vn_to_upper(&before);
            if let Some(ref mut a) = after {
                *a = vn_to_upper(a);
            }
        } else if first_upper {
            if !before.is_empty() {
                before = capitalize_first(&before);
            } else if let Some(ref mut a) = after {
                *a = capitalize_first(a);
            }
        }
        match after {
            Some(a) => {
                let back = a.chars().count();
                before.push_str(&a);
                Some((before, back))
            }
            None => Some((before, 0)),
        }
    }

    /// Xóa một mục gõ tắt (chuẩn hóa NFC + chữ thường giống `insert`) và trừ lại dung lượng đã tính.
    pub fn remove(&mut self, key: &str) -> bool {
        let normalized_key = crate::charset::normalize_vietnamese_nfd_to_nfc(key);
        let clean_key: String = vn_to_lower(&normalized_key)
            .chars()
            .filter(|c| !c.is_control())
            .take(Self::MAX_KEY_CHARS)
            .collect();
        if let Some(old_val) = self.entries.remove(&clean_key) {
            let cost = clean_key
                .len()
                .saturating_add(old_val.len())
                .saturating_add(Self::ENTRY_OVERHEAD);
            self.used_bytes = self.used_bytes.saturating_sub(cost);
            true
        } else {
            false
        }
    }

    /// Xóa toàn bộ danh sách gõ tắt và đưa bộ đếm dung lượng về 0.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.used_bytes = 0;
    }

    /// Dung lượng bộ nhớ ước tính đang sử dụng (byte).
    #[must_use]
    pub const fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    /// Giới hạn bộ nhớ tối đa cho phép (byte).
    #[must_use]
    pub const fn max_bytes(&self) -> usize {
        self.max_bytes
    }

    /// Số lượng từ gõ tắt hiện có.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Trả về `true` nếu bảng gõ tắt đang trống.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn capitalize_first(val: &str) -> String {
    let mut vchars = val.chars();
    match vchars.next() {
        Some(first) => {
            let mut out = String::with_capacity(val.len());
            out.push(vn_to_upper_char(first));
            out.push_str(vchars.as_str());
            out
        }
        None => String::new(),
    }
}

/// Mở rộng các biến gõ tắt động `{date}`, `{iso_date}`, `{time}`, `{datetime}` (0 crate ngoài).
/// Chi phí bằng 0 cho mọi từ gõ tắt tĩnh không chứa dấu `{`.
fn expand_dynamic_tokens(text: &str, tz_offset_secs: i32, now_override: Option<u64>) -> String {
    if !text.contains('{') {
        return text.to_owned();
    }
    let Some((y, m, d, hh, mm)) = current_local_ymd_hm(tz_offset_secs, now_override) else {
        return text.to_owned();
    };
    let date = format!("{d:02}/{m:02}/{y:04}");
    let iso = format!("{y:04}-{m:02}-{d:02}");
    let time = format!("{hh:02}:{mm:02}");
    let dt = format!("{date} {time}");
    text.replace("{datetime}", &dt)
        .replace("{date}", &date)
        .replace("{iso_date}", &iso)
        .replace("{time}", &time)
}

/// Tách thẻ `{cursor}` (nếu có) thành phần trước và sau vị trí đặt con trỏ.
fn split_cursor_parts(text: &str) -> (String, Option<String>) {
    const MARKER: &str = "{cursor}";
    let Some((before, after)) = text.split_once(MARKER) else {
        return (text.to_owned(), None);
    };
    (before.to_owned(), Some(after.replace(MARKER, "")))
}

fn unix_secs_to_ymd_hm(utc_secs: u64, tz_offset_secs: i32) -> (i64, u32, u32, u32, u32) {
    // Dùng thuật toán Howard Hinnant không cần crate `chrono`.
    let secs = (utc_secs as i64)
        .saturating_add(i64::from(tz_offset_secs))
        .max(0) as u64;
    let days = (secs / 86_400) as i64;
    let rem = (secs % 86_400) as u32;
    let hh = rem / 3_600;
    let mm = (rem % 3_600) / 60;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = y + i64::from(m <= 2);
    (year, m, d, hh, mm)
}

#[cfg(not(target_arch = "wasm32"))]
fn current_local_ymd_hm(
    tz_offset_secs: i32,
    now_override: Option<u64>,
) -> Option<(i64, u32, u32, u32, u32)> {
    let utc = match now_override {
        Some(s) => s,
        None => std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs(),
    };
    Some(unix_secs_to_ymd_hm(utc, tz_offset_secs))
}

#[cfg(target_arch = "wasm32")]
fn current_local_ymd_hm(
    tz_offset_secs: i32,
    now_override: Option<u64>,
) -> Option<(i64, u32, u32, u32, u32)> {
    now_override.map(|utc| unix_secs_to_ymd_hm(utc, tz_offset_secs))
}
