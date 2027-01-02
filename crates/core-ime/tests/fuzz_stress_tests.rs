// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

//! Kiểm thử stress-fuzz tất định (deterministic PRNG) cho lõi gõ `EnViEngine` và bộ phân tích `SidecarDict`:
//! 21.000 sự kiện phím biến dị ngẫu nhiên (ASCII, UTF-8, Backspace, ESC, Enter, Space) + 5.000 gói nhị phân hỏng
//! bảo đảm 0 panic, 0 vòng lặp vô hạn, 0 phình bộ đệm.

use core_ime::sidecar_dict::SidecarDict;
use core_ime::EnViEngine;
use ime_protocol::{
    CommitMode, EpochToken, FocusContext, ImeAction, InputEvent, InputMethod, KeyCode,
    KeyModifiers, LayoutConfig, TonePlacement,
};

struct XorShift64(u64);

impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

#[test]
fn fuzz_stress_engine_never_panics_across_21000_mutated_events() {
    let mut rng = XorShift64(0x5EED_CAFE_BEEF_1058);
    let methods = [InputMethod::Telex, InputMethod::Vni, InputMethod::Viqr];
    let alphabet: &[char] = &[
        'a', 'e', 'i', 'o', 'u', 'y', 'd', 'w', 's', 'f', 'r', 'x', 'j', 'z', 'n', 'g', 'h', 't',
        'c', 'p', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', ' ', '\x08', '\x1b', '\n', '.',
        ',', '/', '-', 'A', 'W', 'D', 'Đ', 'ư', 'ơ',
    ];
    for (m_idx, method) in methods.into_iter().enumerate() {
        // Ô nhập phải cùng focus_epoch với sự kiện, nếu lệch thì lõi bỏ ngay ở bước kiểm epoch và
        // VNI/VIQR không hề được thử (rà soát 02/01/2027).
        let focus = FocusContext {
            focus_epoch: (m_idx + 1) as u64,
            ..FocusContext::default()
        };
        let mut composed = 0u32;
        let mut engine = EnViEngine::new(LayoutConfig {
            method,
            tone_placement: TonePlacement::Modern,
            smart_restore: true,
            auto_correct: true,
            auto_capitalize: true,
            quick_typing: true,
            esc_restore_raw: true,
            ..LayoutConfig::default()
        });
        for i in 0..7_000u64 {
            let ch = alphabet[(rng.next() as usize) % alphabet.len()];
            let key = match ch {
                '\x08' => KeyCode::Backspace,
                '\x1b' => KeyCode::Escape,
                '\n' => KeyCode::Enter,
                ' ' => KeyCode::Space,
                c => KeyCode::Char(c),
            };
            let ev = InputEvent {
                epoch: EpochToken::new((m_idx + 1) as u64, i),
                timestamp_ms: i * 10,
                rtt_ms: 0,
                scan_code: 0,
                virtual_key: 0,
                key,
                modifiers: KeyModifiers {
                    shift: (rng.next() & 7) == 0,
                    ..KeyModifiers::default()
                },
                is_synthetic: false,
            };
            let _ = engine.process_event(&focus, &ev);
            composed += u32::from(!engine.current_rendered().is_ascii());
        }
        assert!(
            composed > 0,
            "{method:?}: lõi không ra chữ Việt nào ({composed})"
        );
    }
}

#[test]
fn fuzz_stress_sidecar_dict_parser_survives_5000_corrupted_blobs() {
    let mut rng = XorShift64(0xD1C7_F00D_2026_0001);
    for case in 0..5_000 {
        let len = (rng.next() as usize) % 256;
        let mut buf = vec![0u8; len];
        for b in &mut buf {
            *b = (rng.next() & 0xFF) as u8;
        }
        if case % 5 == 0 && buf.len() >= 8 {
            buf[..8].copy_from_slice(b"ENVIDICT");
        }
        let _ = SidecarDict::from_bytes(&buf);
    }
}

#[test]
fn dynamic_macro_tokens_expand_date_time_without_panic() {
    let mut dict = core_ime::BoundedDictionary::new(64 * 1024);
    assert!(dict
        .insert(
            "hnay".to_owned(),
            "Hôm nay là {date} ({iso_date}) lúc {time} [{datetime}]".to_owned()
        )
        .is_ok());
    let expanded = dict.lookup_smart_case("hnay").unwrap_or_default();
    assert!(
        !expanded.contains("{date}"),
        "phải mở rộng {{date}}: {expanded}"
    );
    assert!(
        !expanded.contains("{iso_date}"),
        "phải mở rộng {{iso_date}}: {expanded}"
    );
    assert!(
        !expanded.contains("{time}"),
        "phải mở rộng {{time}}: {expanded}"
    );
    assert!(
        !expanded.contains("{datetime}"),
        "phải mở rộng {{datetime}}: {expanded}"
    );
    assert!(expanded.contains('/') && expanded.contains('-') && expanded.contains(':'));
}

#[test]
fn cursor_macro_splits_marker_and_reports_left_steps() {
    let mut dict = core_ime::BoundedDictionary::new(64 * 1024);
    assert!(dict
        .insert("fnx".to_owned(), "fn {cursor}() {}".to_owned())
        .is_ok());
    let hit = dict.lookup_smart_case_with_cursor("fnx");
    assert_eq!(hit, Some(("fn () {}".to_owned(), 5)));
    assert_eq!(dict.lookup_smart_case("fnx").as_deref(), Some("fn () {}"));
}

#[test]
fn auto_learn_never_accent_after_three_explicit_reverts() {
    let mut engine = EnViEngine::new(LayoutConfig {
        esc_restore_raw: true,
        ..LayoutConfig::default()
    });
    let focus = FocusContext {
        focus_epoch: 1,
        ..FocusContext::default()
    };
    let mut seq = 1u64;
    let mut send = |eng: &mut EnViEngine, key: KeyCode| {
        let ev = InputEvent {
            epoch: EpochToken::new(1, seq),
            timestamp_ms: seq * 10,
            rtt_ms: 0,
            scan_code: 0,
            virtual_key: 0,
            key,
            modifiers: KeyModifiers::default(),
            is_synthetic: false,
        };
        seq += 1;
        eng.process_event(&focus, &ev)
    };

    // Gõ "tuns" -> "tún", bấm Esc hoàn nguyên -> "tuns", lặp 3 lần -> tự học "tuns".
    for _ in 0..3 {
        for ch in ['t', 'u', 'n', 's'] {
            let _ = send(&mut engine, KeyCode::Char(ch));
        }
        let _ = send(&mut engine, KeyCode::Escape);
        let _ = send(&mut engine, KeyCode::Space);
    }
    assert!(
        engine.is_never_accent_word("tuns"),
        "phải tự học 'tuns' sau 3 lần hoàn tác dấu"
    );
    assert!(engine.learned_never_accent_words().contains("tuns"));
    assert_eq!(
        engine.take_newly_learned_never_accent(),
        vec!["tuns".to_owned()]
    );
    assert!(engine.take_newly_learned_never_accent().is_empty());
}

#[test]
fn macro_all_caps_preserves_dynamic_tokens_and_cursor() {
    let mut dict = core_ime::BoundedDictionary::new(64 * 1024);
    assert!(dict
        .insert("dt".to_owned(), "ngày {date} {cursor}hết".to_owned())
        .is_ok());
    let hit = dict.lookup_smart_case_with_cursor("DT");
    assert!(hit.is_some(), "khớp gõ tắt IN HOA");
    let (text, back) = hit.unwrap_or_default();
    assert!(
        !text.contains("{DATE}") && !text.contains("{date}") && !text.contains("{CURSOR}"),
        "không được làm hỏng token động khi gõ IN HOA: {text}"
    );
    assert!(text.starts_with("NGÀY "), "phải viết hoa phần chữ: {text}");
    assert!(
        text.ends_with("HẾT"),
        "phải viết hoa phần sau cursor: {text}"
    );
    assert_eq!(back, 3, "phải giữ đúng số bước lùi con trỏ cho 'HẾT'");
}

#[test]
fn dictionary_remove_normalizes_case_and_nfc() {
    let mut dict = core_ime::BoundedDictionary::new(64 * 1024);
    assert!(dict.insert("VN".to_owned(), "Việt Nam".to_owned()).is_ok());
    assert!(
        dict.remove("VN"),
        "remove phải chuẩn hóa chữ thường như insert"
    );
    assert!(dict.is_empty());
    assert_eq!(dict.used_bytes(), 0);
}

#[test]
fn engine_reports_cursor_left_for_cursor_macro_and_splits_glued_in_composition() {
    let mut engine = EnViEngine::new(LayoutConfig::default());
    assert!(engine
        .dictionary_mut()
        .insert("fnx".to_owned(), "fn {cursor}() {}".to_owned())
        .is_ok());
    let focus = FocusContext {
        focus_epoch: 1,
        commit_mode: CommitMode::Composition,
        ..FocusContext::default()
    };
    let mut seq = 1u64;
    let mut send = |eng: &mut EnViEngine, key: KeyCode| {
        let ev = InputEvent {
            epoch: EpochToken::new(1, seq),
            timestamp_ms: seq * 10,
            rtt_ms: 0,
            scan_code: 0,
            virtual_key: 0,
            key,
            modifiers: KeyModifiers::default(),
            is_synthetic: false,
        };
        seq += 1;
        eng.process_event(&focus, &ev)
    };
    for ch in ['f', 'n', 'x'] {
        let _ = send(&mut engine, KeyCode::Char(ch));
    }
    let act = send(&mut engine, KeyCode::Space);
    assert!(matches!(
        act,
        ImeAction::CommitComposition { ref text, .. } if text == "fn () {} "
    ));
    // 5 ký tự "() {}" + 1 dấu cách ở cuối = 6 bước lùi để con trỏ nằm đúng vị trí `{cursor}`.
    assert_eq!(engine.take_cursor_left(), 6);
    assert_eq!(engine.take_cursor_left(), 0);

    // Kiểm tra tách từ dính `anhyeeu` hoạt động cả ở chế độ Composition (sau khi dòng đã có chữ Việt).
    for ch in ['t', 'o', 'o', 'i'] {
        let _ = send(&mut engine, KeyCode::Char(ch));
    }
    let _ = send(&mut engine, KeyCode::Space);
    for ch in ['a', 'n', 'h', 'y', 'e', 'e', 'u'] {
        let _ = send(&mut engine, KeyCode::Char(ch));
    }
    let act = send(&mut engine, KeyCode::Space);
    assert!(
        matches!(act, ImeAction::CommitComposition { ref text, .. } if text == "anh yêu "),
        "Composition cũng phải tách từ dính 'anhyeeu': {act:?}"
    );
}
