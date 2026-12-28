// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

//! Kiểm thử hồi quy cho đợt nâng cấp toàn bộ từ điển Tiếng Việt – Tiếng Anh:
//! - Âm tiết tiếng Việt mới (`quoăng`, địa danh Tây Nguyên, vần hiếm `oong/ooc/ươu/ưu`).
//! - Tuyệt đối không gây va chạm làm mất dấu các từ tiếng Việt phổ biến.
//! - Nhận diện chuẩn các thuật ngữ AI/Cloud/Dev/Ngân hàng Việt Nam hiện đại trong Telex.
//! - Câu song ngữ và chuỗi nhiều từ tiếng Anh liên tiếp (`ENGLISH_AFTER_ENGLISH` + `MID_SENTENCE_PROPER_NAMES`).

use core_ime::en_dict_generated::is_common_english_exception;
use core_ime::smart_restore::{is_english_after_english, is_mid_sentence_proper_name};
use core_ime::vn_dict_generated::is_valid_vietnamese_syllable;
use core_ime::EnViEngine;
use ime_protocol::{
    CommitMode, EpochToken, FocusContext, ImeAction, InputEvent, InputMethod, KeyCode,
    KeyModifiers, LayoutConfig,
};

fn type_sentence(raw: &str) -> String {
    let mut eng = EnViEngine::new(LayoutConfig {
        method: InputMethod::Telex,
        smart_restore: true,
        auto_correct: true,
        ..LayoutConfig::default()
    });
    let focus = FocusContext {
        focus_epoch: 1,
        commit_mode: CommitMode::LegacyInject,
        ..FocusContext::default()
    };
    let mut screen = String::new();
    for (idx, ch) in raw.chars().enumerate() {
        let key = match ch {
            ' ' => KeyCode::Space,
            c => KeyCode::Char(c),
        };
        let ev = InputEvent {
            epoch: EpochToken::new(1, (idx + 1) as u64),
            timestamp_ms: ((idx + 1) * 120) as u64,
            rtt_ms: 2,
            scan_code: 0,
            virtual_key: 0,
            key,
            modifiers: KeyModifiers::default(),
            is_synthetic: false,
        };
        match eng.process_event(&focus, &ev) {
            ImeAction::PassThrough => screen.push(ch),
            ImeAction::LegacyReplace {
                backspaces, text, ..
            } => {
                for _ in 0..backspaces {
                    screen.pop();
                }
                screen.push_str(&text);
            }
            _ => {}
        }
    }
    screen
}

#[test]
fn upgraded_vietnamese_dictionary_covers_rare_and_highland_syllables() {
    for syl in [
        "quoăng", "loăng", "đắk", "lắk", "krông", "xoong", "boong", "goòng", "soóc", "quốc", "quơ",
        "giữa", "người", "hươu", "rượu", "ưu", "lưu", "cứu", "khuỵu", "quỵu", "ngoặc", "hoặc",
        "xoắn",
    ] {
        assert!(
            is_valid_vietnamese_syllable(syl),
            "Thiếu âm tiết tiếng Việt hợp lệ: {syl}"
        );
    }
}

#[test]
fn upgraded_english_dictionary_never_breaks_common_vietnamese_words() {
    assert_eq!(
        type_sentence("cacs banj cos theer lamf dduowcj "),
        "các bạn có thể làm được "
    );
    assert_eq!(
        type_sentence("tieengs vieetj raats ddepj vaf muowtj "),
        "tiếng việt rất đẹp và mượt "
    );
    assert_eq!(
        type_sentence("loawng quoawng ngoawnf ngoeof "),
        "loăng quoăng ngoằn ngoèo "
    );
}

#[test]
fn modern_ai_dev_and_vn_brand_terms_stay_clean_in_telex() {
    for term in [
        "Claude",
        "Gemini",
        "Deepseek",
        "Ollama",
        "Cursor",
        "Rust",
        "Docker",
        "Postgres",
        "Supabase",
        "Cloudflare",
        "Tailwind",
        "Raycast",
        "Zalo",
        "Shopee",
        "Vietcombank",
        "Techcombank",
        "Kubernetes",
        "Typescript",
    ] {
        assert_eq!(
            type_sentence(&format!("dungf {term} ")),
            format!("dùng {term} "),
            "Thuật ngữ/tên riêng hiện đại bị biến dấu: {term}"
        );
    }
}

#[test]
fn upgraded_english_after_english_and_proper_name_lists_work() {
    // Các từ đơn âm tiết / ngắn không có >=2 cụm nguyên âm phải nằm trực tiếp trong `en_dict.bin`.
    assert!(is_common_english_exception("json"));
    assert!(is_common_english_exception("wasm"));
    assert!(is_common_english_exception("curl"));
    assert!(is_common_english_exception("tmux"));
    assert!(is_english_after_english("first"));
    assert!(is_english_after_english("task"));
    assert!(is_english_after_english("work"));
    assert!(is_english_after_english("your"));
    assert!(is_mid_sentence_proper_name("Cursor"));
    assert!(is_mid_sentence_proper_name("Supabase"));
    assert!(is_mid_sentence_proper_name("Tailwind"));
    assert!(is_mid_sentence_proper_name("Zalo"));
    assert_eq!(
        type_sentence("I think this has low cost and smart work "),
        "I think this has low cost and smart work "
    );
}
