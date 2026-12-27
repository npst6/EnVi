// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

//! Kiểm thử hồi quy cho các mục High từ báo cáo rà soát 2026-12-28 (#10, #20, #21).

use core_ime::EnViEngine;
use ime_protocol::{
    CommitMode, EpochToken, FocusContext, ImeAction, InputEvent, KeyCode, KeyModifiers,
    LayoutConfig,
};

fn type_sequence(engine: &mut EnViEngine, seq: &str, mode: CommitMode) -> String {
    let focus = FocusContext {
        focus_epoch: 1,
        commit_mode: mode,
        ..FocusContext::default()
    };
    let mut screen = String::new();
    let mut preedit = String::new();
    for (i, ch) in seq.chars().enumerate() {
        let key = match ch {
            ' ' => KeyCode::Space,
            '\x08' => KeyCode::Backspace,
            '\n' => KeyCode::Enter,
            _ => KeyCode::Char(ch),
        };
        let ev = InputEvent {
            epoch: EpochToken::new(1, i as u64 + 1),
            timestamp_ms: (i as u64 + 1) * 20,
            rtt_ms: 1,
            scan_code: 0,
            virtual_key: 0,
            key,
            modifiers: KeyModifiers::default(),
            is_synthetic: false,
        };
        match engine.process_event(&focus, &ev) {
            ImeAction::PassThrough => match ch {
                '\x08' => {
                    screen.pop();
                }
                _ => screen.push(ch),
            },
            ImeAction::LegacyReplace {
                backspaces, text, ..
            } => {
                for _ in 0..backspaces {
                    screen.pop();
                }
                screen.push_str(&text);
            }
            ImeAction::UpdatePreedit { text, .. } => {
                preedit = text;
            }
            ImeAction::CommitComposition { text, .. } => {
                preedit.clear();
                screen.push_str(&text);
            }
            ImeAction::SafeCommitText { text, .. } => {
                screen.push_str(&text);
            }
            ImeAction::ResetWord { .. } => {
                preedit.clear();
            }
            ImeAction::NoOp | ImeAction::YieldToApp { .. } => {}
        }
    }
    screen.push_str(&preedit);
    screen
}

#[test]
fn diagnostics_redacts_vk_and_skips_secure_input() {
    let mut engine = EnViEngine::new(LayoutConfig::default());
    let pw_focus = FocusContext {
        focus_epoch: 1,
        is_secure_input: true,
        commit_mode: CommitMode::LegacyInject,
        ..FocusContext::default()
    };
    let ev = InputEvent {
        epoch: EpochToken::new(1, 1),
        timestamp_ms: 10,
        rtt_ms: 1,
        scan_code: 0x19,
        virtual_key: 0x50,
        key: KeyCode::Char('P'),
        modifiers: KeyModifiers::default(),
        is_synthetic: false,
    };
    assert!(matches!(
        engine.process_event(&pw_focus, &ev),
        ImeAction::PassThrough
    ));
    assert!(
        engine.diagnostic_snapshot().is_empty(),
        "ô mật khẩu tuyệt đối không được ghi bản ghi chẩn đoán"
    );

    let normal_focus = FocusContext {
        focus_epoch: 2,
        is_secure_input: false,
        commit_mode: CommitMode::LegacyInject,
        ..FocusContext::default()
    };
    let ev2 = InputEvent {
        epoch: EpochToken::new(2, 2),
        timestamp_ms: 20,
        rtt_ms: 1,
        scan_code: 0x1E,
        virtual_key: 0x41,
        key: KeyCode::Char('a'),
        modifiers: KeyModifiers::default(),
        is_synthetic: false,
    };
    let _ = engine.process_event(&normal_focus, &ev2);
    let snap = engine.diagnostic_snapshot();
    assert_eq!(snap.len(), 1);
    assert_eq!(snap[0].virtual_key, 0, "không được lưu virtual_key thật");
    assert_eq!(snap[0].scan_code, 0, "không được lưu scan_code thật");
    assert_eq!(snap[0].redacted_key, '*');
}

#[test]
fn standalone_w_restores_common_english_and_acronyms() {
    for mode in [CommitMode::LegacyInject, CommitMode::Composition] {
        for (typed, want) in [
            ("wifi ", "wifi "),
            ("Wifi ", "Wifi "),
            ("WiFi ", "WiFi "),
            ("WIFI ", "WIFI "),
            ("wi-fi ", "wi-fi "),
            ("BMW ", "BMW "),
            ("WC ", "WC "),
            ("PWA ", "PWA "),
            ("btw ", "btw "),
            ("wtf ", "wtf "),
        ] {
            let mut engine = EnViEngine::new(LayoutConfig::default());
            assert_eq!(
                type_sequence(&mut engine, typed, mode),
                want,
                "mode={mode:?} typed={typed:?}"
            );
        }
    }
}

#[test]
fn www_domain_preserves_all_three_ws() {
    for mode in [CommitMode::LegacyInject, CommitMode::Composition] {
        for (typed, want) in [
            ("www.google.com ", "www.google.com "),
            ("www.vnexpress.net ", "www.vnexpress.net "),
        ] {
            let mut engine = EnViEngine::new(LayoutConfig::default());
            assert_eq!(
                type_sequence(&mut engine, typed, mode),
                want,
                "mode={mode:?} typed={typed:?}"
            );
        }
    }
}
