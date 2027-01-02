// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Rà soát 02/01/2027 (mục 3): chốt UIPI từng là mã chết vì bộ dò thật luôn trả `SameIntegrity`.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use adapter_win::win_os::elevation_from_integrity;
use adapter_win::{
    WinDirective, WinElevationState, WinFocusInfo, WinKeyEvent, WinOsProbe, WinSession,
};
use ime_protocol::{KeyModifiers, LayoutConfig};

const LOW: u32 = 0x1000;
const MEDIUM: u32 = 0x2000;
const HIGH: u32 = 0x3000;
const SYSTEM: u32 = 0x4000;

#[test]
fn only_a_window_known_to_be_more_privileged_is_blocked() {
    assert_eq!(
        elevation_from_integrity(Some(MEDIUM), Some(HIGH)),
        WinElevationState::BlockedByUipi
    );
    assert_eq!(
        elevation_from_integrity(Some(MEDIUM), Some(SYSTEM)),
        WinElevationState::BlockedByUipi
    );
    // Cùng mức, hoặc EnVi chạy quyền cao hơn app (bộ cài đặt tác vụ quyền quản trị): gõ bình thường.
    for (own, target) in [
        (MEDIUM, MEDIUM),
        (HIGH, MEDIUM),
        (HIGH, HIGH),
        (MEDIUM, LOW),
    ] {
        assert_eq!(
            elevation_from_integrity(Some(own), Some(target)),
            WinElevationState::SameIntegrity,
            "{own:#x} -> {target:#x}"
        );
    }
    // Không đọc được mức quyền (hộp cát trình duyệt, tiến trình được bảo vệ) là "chưa biết",
    // không phải "bị chặn": không tự tắt tiếng Việt bằng cách đoán.
    for (own, target) in [(None, Some(HIGH)), (Some(MEDIUM), None), (None, None)] {
        assert_eq!(
            elevation_from_integrity(own, target),
            WinElevationState::SameIntegrity
        );
    }
}

#[derive(Debug)]
struct CountingProbe {
    asked: Arc<AtomicU32>,
    answer: WinElevationState,
}

impl WinOsProbe for CountingProbe {
    fn elevation_state(&self, _hwnd: u64) -> WinElevationState {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.answer
    }
    fn clipboard_sequence_number(&self) -> u32 {
        0
    }
    fn is_password_control(&self, _hwnd: u64, _class_name: &str) -> bool {
        false
    }
}

fn type_word(session: &mut WinSession<CountingProbe>, word: &str) -> Vec<WinDirective> {
    word.chars()
        .enumerate()
        .map(|(i, ch)| {
            session.handle_key(&WinKeyEvent {
                scan_code: 0,
                virtual_key: 0,
                unicode_char: Some(ch),
                modifiers: KeyModifiers::default(),
                timestamp_ms: (i as u64 + 1) * 10,
                rtt_ms: 2,
                is_synthetic: false,
            })
        })
        .collect()
}

fn focus(session: &mut WinSession<CountingProbe>, hwnd: u64) {
    let _ = session.on_focus_changed(&WinFocusInfo {
        hwnd,
        process_name: "notepad.exe".to_owned(),
        class_name: "Edit".to_owned(),
        tsf_available: false,
    });
}

/// Mức quyền của một cửa sổ không đổi khi đang gõ trong nó: hỏi hệ điều hành một lần lúc đổi cửa sổ,
/// không hỏi lại ở mỗi phím (mỗi lần hỏi là vài lời gọi hệ thống trên đường nóng của bộ bắt phím).
#[test]
fn elevation_is_asked_once_per_focus_change_not_once_per_key() {
    let asked = Arc::new(AtomicU32::new(0));
    let mut session = WinSession::with_probe(
        LayoutConfig::default(),
        CountingProbe {
            asked: Arc::clone(&asked),
            answer: WinElevationState::SameIntegrity,
        },
    );
    focus(&mut session, 100);
    let typed = type_word(&mut session, "vieetj");
    assert!(matches!(
        typed.last(),
        Some(WinDirective::LegacySendInput { text, .. }) if text.contains('ệ')
    ));
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    focus(&mut session, 200);
    let _ = type_word(&mut session, "ab");
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[test]
fn every_key_in_a_more_privileged_window_passes_through_untouched() {
    let asked = Arc::new(AtomicU32::new(0));
    let mut session = WinSession::with_probe(
        LayoutConfig::default(),
        CountingProbe {
            asked: Arc::clone(&asked),
            answer: WinElevationState::BlockedByUipi,
        },
    );
    focus(&mut session, 300);
    for directive in type_word(&mut session, "vieetj") {
        assert!(matches!(
            directive,
            WinDirective::UipiElevatedPassThrough { hwnd: 300, .. }
        ));
    }
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}
