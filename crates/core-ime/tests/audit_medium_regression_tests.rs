// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

//! Kiểm thử hồi quy cho các mục mức trung bình và nhẹ của lõi gõ, đợt rà soát 02/01/2027.

use core_ime::EnViEngine;
use ime_protocol::{
    CommitMode, ConflictSignal, EpochToken, FocusContext, ImeAction, InputEvent, InputMethod,
    KeyCode, KeyModifiers, LayoutConfig,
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
fn auto_learn_counts_only_marks_the_user_took_back() {
    // Rà soát 02/01/2027: lần EnVi tự trả từ về tiếng Anh cũng bị đếm là "người dùng hoàn tác",
    // nên một từ chưa ai sửa tay vẫn lọt vào danh sách không bỏ dấu.
    let mut auto = EnViEngine::new(LayoutConfig::default());
    for _ in 0..4 {
        assert_eq!(
            type_sequence(&mut auto, "user_name ", CommitMode::LegacyInject),
            "user_name "
        );
        assert_eq!(
            type_sequence(&mut auto, "windows ", CommitMode::LegacyInject),
            "windows "
        );
    }
    assert!(
        auto.learned_never_accent_words().is_empty(),
        "tự học từ lần tự trả về: {:?}",
        auto.learned_never_accent_words()
    );

    let mut manual = EnViEngine::new(LayoutConfig::default());
    for _ in 0..3 {
        let _ = type_sequence(&mut manual, "tunss ", CommitMode::LegacyInject);
    }
    assert!(manual.learned_never_accent_words().contains("tuns"));
}

#[test]
fn auto_yield_list_is_bounded_and_can_be_cleared() {
    let mut engine = EnViEngine::new(LayoutConfig::default());
    let focus_for = |i: usize| FocusContext {
        focus_epoch: 1,
        app_id: format!("app-{i}"),
        ..FocusContext::default()
    };
    for i in 0..200 {
        let _ = engine.report_conflict(
            &focus_for(i),
            EpochToken::new(1, i as u64 + 1),
            ConflictSignal::DuplicateChar,
        );
    }
    assert!(engine.bypassed_app_count() <= EnViEngine::MAX_BYPASSED_APPS);
    // Ứng dụng nhường gần nhất còn được nhớ, ứng dụng cũ nhất đã bị đẩy ra.
    assert!(engine.is_app_bypassed(&focus_for(199)));
    assert!(!engine.is_app_bypassed(&focus_for(0)));
    assert!(engine.clear_app_bypass(&focus_for(199)));
    assert!(!engine.is_app_bypassed(&focus_for(199)));
    assert!(!engine.clear_app_bypass(&focus_for(199)));
}

#[test]
fn macro_key_written_with_vietnamese_marks_expands() {
    // Khóa gõ tắt có dấu ("đc") trước đây chỉ được so với phím thô "ddc" nên không bao giờ bung.
    let mut engine = EnViEngine::new(LayoutConfig::default());
    assert!(engine
        .dictionary_mut()
        .insert("đc".to_owned(), "địa chỉ".to_owned())
        .is_ok());
    assert_eq!(
        type_sequence(&mut engine, "ddc ", CommitMode::LegacyInject),
        "địa chỉ "
    );
    assert_eq!(
        type_sequence(&mut engine, "ddi ", CommitMode::LegacyInject),
        "đi "
    );
}

#[test]
fn viqr_dot_after_a_plain_word_is_the_heavy_tone_not_a_connector() {
    // Rà soát 02/01/2027: ở VIQR, "." sau từ chưa có dấu bị coi là dấu nối kiểu tên miền nên
    // "ho.c" không ra "học", và "chi. toi" còn bị viết hoa chữ "Toi" như sau một dấu chấm câu.
    let viqr = || {
        EnViEngine::new(LayoutConfig {
            method: InputMethod::Viqr,
            auto_capitalize: true,
            ..LayoutConfig::default()
        })
    };
    for (typed, want) in [
        ("ho.c ta^.p ", "học tập "),
        ("chi. toi ", "chị toi "),
        ("ma. toi ", "mạ toi "),
        // Tên miền, tên tệp và dấu chấm câu sau từ đã có dấu vẫn giữ nguyên.
        ("google.com ", "google.com "),
        ("file.txt ", "file.txt "),
        ("Xong\\. toi ", "Xong. Toi "),
        ("Vie^.t Nam ", "Việt Nam "),
    ] {
        assert_eq!(
            type_sequence(&mut viqr(), typed, CommitMode::LegacyInject),
            want,
            "{typed:?}"
        );
    }
}
