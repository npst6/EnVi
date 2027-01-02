// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Ô đang nhận phím có phải ô mật khẩu không: ba câu trả lời "chưa biết", "không", "có".
//!
//! Rà soát 02/01/2027: trước đây chỉ có một cờ đúng/sai, mặc định là "không", và luồng UI Automation
//! trả lời trễ 30-150 ms sau khi đổi ô. Trong khoảng đó ký tự mật khẩu vẫn bị bỏ dấu và ghi vào đoạn
//! gõ. Nay "chưa biết" được xử lý như ô mật khẩu cho tới khi luồng dò trả lời.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// Điều đã biết về ô đang nhận phím.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldSecrecy {
    /// Vừa đổi ô, luồng dò chưa trả lời.
    Unknown,
    NotPassword,
    Password,
}

/// Việc bộ bắt phím phải làm với phím vừa tới.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyGate {
    /// Đã biết không phải ô mật khẩu: xử lý tiếng Việt bình thường.
    Compose,
    /// Để phím đi nguyên, không bỏ dấu, không ghi lại.
    PassThrough,
    /// Như `PassThrough`, và phím này tới từ cửa sổ chưa từng được dò: phải nhờ luồng dò xem ngay.
    PassThroughAndProbe,
}

/// Luồng dò treo theo app đích thì không được khóa tiếng Việt mãi: quá hạn này coi như không dò được
/// và quay về cách nhận ô mật khẩu Win32 (`ES_PASSWORD`) của `WinSession`.
pub const UNKNOWN_GRACE_MS: u32 = 1_500;

const STATE_BITS: u64 = 2;
const STATE_MASK: u64 = (1 << STATE_BITS) - 1;
const UNKNOWN: u64 = 0;
const NOT_PASSWORD: u64 = 1;
const PASSWORD: u64 = 2;

/// Quyết định thuần: phím có phải đi nguyên không.
#[must_use]
pub const fn must_pass_through(
    secrecy: FieldSecrecy,
    watcher_alive: bool,
    ms_since_focus_moved: u32,
) -> bool {
    match secrecy {
        FieldSecrecy::Password => true,
        FieldSecrecy::NotPassword => false,
        FieldSecrecy::Unknown => watcher_alive && ms_since_focus_moved <= UNKNOWN_GRACE_MS,
    }
}

/// Trạng thái dùng chung giữa bộ bắt phím (chỉ đọc, không chờ) và luồng dò UI Automation.
///
/// Mỗi lần đổi ô tăng một "đời"; câu trả lời của luồng dò chỉ được nhận khi còn đúng đời lúc nó bắt
/// đầu hỏi, để câu trả lời cho ô cũ không mở khóa ô mới.
#[derive(Debug)]
pub struct PasswordWatch {
    /// Đời (các bit cao) và trạng thái (2 bit thấp).
    word: AtomicU64,
    /// Cửa sổ đứng trước lúc đổi ô gần nhất.
    window: AtomicU64,
    /// `GetTickCount` lúc đổi ô gần nhất.
    moved_tick: AtomicU32,
    watcher_alive: AtomicBool,
}

impl Default for PasswordWatch {
    fn default() -> Self {
        Self::new()
    }
}

impl PasswordWatch {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            word: AtomicU64::new(UNKNOWN),
            window: AtomicU64::new(0),
            moved_tick: AtomicU32::new(0),
            watcher_alive: AtomicBool::new(true),
        }
    }

    /// Ô nhận phím vừa đổi: quên câu trả lời cũ. Trả về đời mới.
    pub fn focus_moved(&self, window: u64, now_tick: u32) -> u64 {
        self.window.store(window, Ordering::Release);
        self.moved_tick.store(now_tick, Ordering::Release);
        let mut current = self.word.load(Ordering::Acquire);
        loop {
            let next = ((current >> STATE_BITS).wrapping_add(1) << STATE_BITS) | UNKNOWN;
            match self.word.compare_exchange_weak(
                current,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return next >> STATE_BITS,
                Err(seen) => current = seen,
            }
        }
    }

    /// Đời hiện tại; luồng dò đọc trước khi hỏi app đích.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.word.load(Ordering::Acquire) >> STATE_BITS
    }

    /// Luồng dò báo kết quả. Trả về `false` (và không ghi gì) nếu ô đã đổi từ lúc nó bắt đầu hỏi.
    pub fn answer(&self, generation: u64, is_password: bool) -> bool {
        let state = if is_password { PASSWORD } else { NOT_PASSWORD };
        let mut current = self.word.load(Ordering::Acquire);
        loop {
            if current >> STATE_BITS != generation {
                return false;
            }
            match self.word.compare_exchange_weak(
                current,
                (generation << STATE_BITS) | state,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return true,
                Err(seen) => current = seen,
            }
        }
    }

    #[must_use]
    pub fn secrecy(&self) -> FieldSecrecy {
        match self.word.load(Ordering::Acquire) & STATE_MASK {
            PASSWORD => FieldSecrecy::Password,
            NOT_PASSWORD => FieldSecrecy::NotPassword,
            _ => FieldSecrecy::Unknown,
        }
    }

    /// Luồng dò không chạy được (UI Automation hỏng): từ nay "chưa biết" không còn chặn gõ.
    pub fn watcher_failed(&self) {
        self.watcher_alive.store(false, Ordering::Release);
    }

    /// Gọi ở mỗi phím. `window` là cửa sổ đứng trước, `key_tick` là giờ của phím.
    pub fn gate(&self, window: u64, key_tick: u32) -> KeyGate {
        if self.window.load(Ordering::Acquire) != window {
            // Sự kiện đổi cửa sổ chưa tới kịp (hoặc bị bỏ qua): tự coi là vừa đổi ô.
            self.focus_moved(window, key_tick);
            return if self.watcher_alive.load(Ordering::Acquire) {
                KeyGate::PassThroughAndProbe
            } else {
                KeyGate::Compose
            };
        }
        let elapsed = key_tick.wrapping_sub(self.moved_tick.load(Ordering::Acquire));
        // Phím sinh ra trước lúc ghi nhận đổi ô vài ms cho hiệu âm (quay vòng thành số rất lớn).
        let elapsed = if elapsed >= 0x8000_0000 { 0 } else { elapsed };
        if must_pass_through(
            self.secrecy(),
            self.watcher_alive.load(Ordering::Acquire),
            elapsed,
        ) {
            KeyGate::PassThrough
        } else {
            KeyGate::Compose
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FieldSecrecy, KeyGate, PasswordWatch, UNKNOWN_GRACE_MS};

    const EDITOR: u64 = 0x1_0A2C;
    const BROWSER: u64 = 0x2_0B40;

    #[test]
    fn keys_right_after_a_focus_change_pass_through_until_the_probe_answers() {
        let watch = PasswordWatch::new();
        let generation = watch.focus_moved(BROWSER, 10_000);
        assert_eq!(watch.secrecy(), FieldSecrecy::Unknown);
        assert_eq!(watch.gate(BROWSER, 10_005), KeyGate::PassThrough);
        assert_eq!(watch.gate(BROWSER, 10_140), KeyGate::PassThrough);
        assert!(watch.answer(generation, false));
        assert_eq!(watch.gate(BROWSER, 10_150), KeyGate::Compose);
    }

    #[test]
    fn password_field_passes_through_for_as_long_as_it_has_focus() {
        let watch = PasswordWatch::new();
        let generation = watch.focus_moved(BROWSER, 500);
        assert!(watch.answer(generation, true));
        assert_eq!(watch.secrecy(), FieldSecrecy::Password);
        assert_eq!(
            watch.gate(BROWSER, 500 + 10 * UNKNOWN_GRACE_MS),
            KeyGate::PassThrough
        );
    }

    #[test]
    fn answer_about_the_previous_field_cannot_unlock_the_new_one() {
        let watch = PasswordWatch::new();
        let username = watch.focus_moved(BROWSER, 1_000);
        // Tab sang ô mật khẩu trong lúc luồng dò còn đang hỏi về ô tên đăng nhập.
        let password = watch.focus_moved(BROWSER, 1_020);
        assert!(!watch.answer(username, false));
        assert_eq!(watch.secrecy(), FieldSecrecy::Unknown);
        assert_eq!(watch.gate(BROWSER, 1_030), KeyGate::PassThrough);
        assert!(watch.answer(password, true));
        assert_eq!(watch.gate(BROWSER, 1_040), KeyGate::PassThrough);
    }

    #[test]
    fn key_in_a_window_never_probed_is_held_back_and_asks_for_a_probe() {
        let watch = PasswordWatch::new();
        let generation = watch.focus_moved(EDITOR, 100);
        assert!(watch.answer(generation, false));
        assert_eq!(watch.gate(EDITOR, 200), KeyGate::Compose);
        // Sự kiện đổi cửa sổ chưa tới mà phím đã tới.
        assert_eq!(watch.gate(BROWSER, 300), KeyGate::PassThroughAndProbe);
        assert_eq!(watch.gate(BROWSER, 310), KeyGate::PassThrough);
        // Câu trả lời cũ của cửa sổ trước không còn giá trị.
        assert!(!watch.answer(generation, false));
        assert!(watch.answer(watch.generation(), false));
        assert_eq!(watch.gate(BROWSER, 320), KeyGate::Compose);
    }

    #[test]
    fn hung_probe_stops_blocking_after_the_grace_period() {
        let watch = PasswordWatch::new();
        watch.focus_moved(EDITOR, 50_000);
        assert_eq!(
            watch.gate(EDITOR, 50_000 + UNKNOWN_GRACE_MS),
            KeyGate::PassThrough
        );
        assert_eq!(
            watch.gate(EDITOR, 50_001 + UNKNOWN_GRACE_MS),
            KeyGate::Compose
        );
        // Phím có giờ sớm hơn lúc ghi nhận đổi ô vẫn là "vừa đổi ô", kể cả khi tick quay vòng.
        assert_eq!(watch.gate(EDITOR, 49_990), KeyGate::PassThrough);
        watch.focus_moved(EDITOR, 5);
        assert_eq!(watch.gate(EDITOR, u32::MAX - 3), KeyGate::PassThrough);
    }

    #[test]
    fn without_ui_automation_unknown_falls_back_to_the_win32_password_check() {
        let watch = PasswordWatch::new();
        watch.watcher_failed();
        watch.focus_moved(EDITOR, 700);
        assert_eq!(watch.gate(EDITOR, 705), KeyGate::Compose);
        assert_eq!(watch.gate(BROWSER, 710), KeyGate::Compose);
        // Ô đã biết là mật khẩu thì vẫn giữ kín dù luồng dò đã chết sau đó.
        let late = PasswordWatch::new();
        let generation = late.focus_moved(EDITOR, 1);
        assert!(late.answer(generation, true));
        late.watcher_failed();
        assert_eq!(late.gate(EDITOR, 9), KeyGate::PassThrough);
    }
}
