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

#[test]
fn rtf_non_ascii_fallback_after_unicode_escape_never_panics() {
    // #77: ký tự dự phòng sau `\uN` là UTF-8 nhiều byte (vd `é`, `ư`) không được làm panic slice.
    let rtf = r"{\rtf1\ansi\uc1 \u225 é\u273 ư text}";
    let out = core_ime::convert_rtf_charset(rtf, 1);
    assert!(out.contains("text"));
}

#[test]
fn hyphen_and_colon_never_let_tone_jump_backwards_and_macros_expand_before_dot() {
    // #80: `e-sim` không ra `e-ím`, VNI `U-23` không ra `Ủ-`.
    let mut telex = EnViEngine::new(LayoutConfig::default());
    assert_eq!(
        type_sequence(&mut telex, "e-sim ", CommitMode::LegacyInject),
        "e-sim "
    );
    let mut vni = EnViEngine::new(LayoutConfig {
        method: ime_protocol::InputMethod::Vni,
        ..LayoutConfig::default()
    });
    assert_eq!(
        type_sequence(&mut vni, "U-23 ", CommitMode::LegacyInject),
        "U-23 "
    );

    // #76: gõ tắt `vn` bung sạch kể cả khi theo sau là dấu `.` hoặc `:`.
    let mut macro_eng = EnViEngine::new(LayoutConfig::default());
    assert!(macro_eng
        .dictionary_mut()
        .insert("vn".to_owned(), "Việt Nam".to_owned())
        .is_ok());
    assert_eq!(
        type_sequence(&mut macro_eng, "vn. ", CommitMode::LegacyInject),
        "Việt Nam. "
    );
}

#[test]
fn long_token_over_64_chars_preserves_order_in_composition() {
    // #78: chuỗi 70 ký tự trong Composition không bị đảo ký tự thứ 65 lên trước 64 ký tự đầu.
    let long_url = "https://example.com/duong-dan/abcdefghijklmnopqrstuvwxyz0123456789/xyz ";
    let mut engine = EnViEngine::new(LayoutConfig::default());
    assert_eq!(
        type_sequence(&mut engine, long_url, CommitMode::Composition),
        long_url
    );
}

#[test]
fn dynamic_date_time_tokens_match_exact_utc_and_timezone_offsets() {
    // #42: 2026-12-28 00:00:00 UTC = 1798416000
    let mut dict = core_ime::BoundedDictionary::new(64 * 1024);
    assert!(dict
        .insert(
            "now".to_owned(),
            "{date}|{iso_date}|{time}|{datetime}".to_owned()
        )
        .is_ok());
    dict.set_now_unix_secs(1_798_416_000);
    dict.set_tz_offset_secs(7 * 3600);
    assert_eq!(
        dict.lookup_smart_case("now").as_deref(),
        Some("28/12/2026|2026-12-28|07:00|28/12/2026 07:00")
    );
    dict.set_tz_offset_secs(-5 * 3600);
    assert_eq!(
        dict.lookup_smart_case("now").as_deref(),
        Some("27/12/2026|2026-12-27|19:00|27/12/2026 19:00")
    );
}

#[test]
fn hotkey_revert_raw_respects_secure_input_and_cursor_left_handles_vni_charset() {
    // #131: HotkeyRevertRaw trong ô mật khẩu phải trả PassThrough, không bao giờ gửi Backspace.
    let mut engine = EnViEngine::new(LayoutConfig::default());
    let _ = type_sequence(&mut engine, "vieetj", CommitMode::LegacyInject);
    let pw_focus = FocusContext {
        focus_epoch: 2,
        is_secure_input: true,
        commit_mode: CommitMode::LegacyInject,
        ..FocusContext::default()
    };
    let ev = InputEvent {
        epoch: EpochToken::new(2, 99),
        timestamp_ms: 990,
        rtt_ms: 1,
        scan_code: 0,
        virtual_key: 0,
        key: KeyCode::HotkeyRevertRaw,
        modifiers: KeyModifiers::default(),
        is_synthetic: false,
    };
    assert!(matches!(
        engine.process_event(&pw_focus, &ev),
        ImeAction::PassThrough
    ));

    // #130: `{cursor}` sau chữ có dấu ở bảng mã VNI Windows phải tính đúng độ dài sau chuyển mã.
    let mut vni_eng = EnViEngine::new(LayoutConfig {
        output_charset: ime_protocol::OutputCharset::VniWindows,
        ..LayoutConfig::default()
    });
    assert!(vni_eng
        .dictionary_mut()
        .insert("tg".to_owned(), "{cursor}việt".to_owned())
        .is_ok());
    let _ = type_sequence(&mut vni_eng, "tg ", CommitMode::Composition);
    // "việt" trong VNI Windows là "vieät" (5 ký tự) + 1 dấu cách = 6 bước lùi (Unicode chỉ 4+1=5).
    assert_eq!(vni_eng.take_cursor_left(), 6);
}

#[test]
fn safe_commit_flushes_word_on_navigation_and_viqr_backslash_escapes_punctuation() {
    // #79: SafeCommit khi bấm mũi tên/Escape (không bật esc_restore_raw) phải chốt từ đang soạn.
    let mut eng = EnViEngine::new(LayoutConfig {
        esc_restore_raw: false,
        ..LayoutConfig::default()
    });
    let focus = FocusContext {
        focus_epoch: 1,
        commit_mode: CommitMode::SafeCommit,
        ..FocusContext::default()
    };
    let mut seq = 1u64;
    for ch in "vieetj".chars() {
        let ev = InputEvent {
            epoch: EpochToken::new(1, seq),
            timestamp_ms: seq * 10,
            rtt_ms: 1,
            scan_code: 0,
            virtual_key: 0,
            key: KeyCode::Char(ch),
            modifiers: KeyModifiers::default(),
            is_synthetic: false,
        };
        seq += 1;
        let _ = eng.process_event(&focus, &ev);
    }
    let nav = InputEvent {
        epoch: EpochToken::new(1, seq),
        timestamp_ms: seq * 10,
        rtt_ms: 1,
        scan_code: 0,
        virtual_key: 0,
        key: KeyCode::Navigation,
        modifiers: KeyModifiers::default(),
        is_synthetic: false,
    };
    assert_eq!(
        eng.process_event(&focus, &nav),
        ImeAction::SafeCommitText {
            text: "việt".to_owned(),
            epoch: nav.epoch,
        },
        "#79: SafeCommit không được bỏ mất từ đang soạn khi bấm phím điều hướng"
    );

    // #128: VIQR hỗ trợ phím thoát `\` để gõ dấu `?` và `.` cuối câu mà không bị nuốt thành dấu thanh.
    let mut viqr = EnViEngine::new(LayoutConfig {
        method: ime_protocol::InputMethod::Viqr,
        ..LayoutConfig::default()
    });
    assert_eq!(
        type_sequence(&mut viqr, r"sao\? ", CommitMode::LegacyInject),
        "sao? ",
        r"#128: VIQR `sao\? ` phải ra `sao? ` chứ không mất dấu hỏi"
    );
    assert_eq!(
        type_sequence(&mut viqr, r"to^i ddi\. ", CommitMode::LegacyInject),
        "tôi đi. ",
        r"#128: VIQR `to^i ddi\. ` phải ra `tôi đi. `"
    );
}

#[test]
fn vni_windows_backspace_deletes_full_two_char_accented_vowel() {
    // #75: Trong VNI Windows, `ệ` xuất ra 2 ký tự `eä`. Khi đang có `việ` (`vieä`) và bấm Backspace,
    // nếu trả PassThrough màn hình sẽ còn `vie` thay vì `vi`. Phải trả LegacyReplace xóa đủ 2 ký tự!
    let mut eng = EnViEngine::new(LayoutConfig {
        output_charset: ime_protocol::OutputCharset::VniWindows,
        ..LayoutConfig::default()
    });
    let focus = FocusContext {
        focus_epoch: 1,
        commit_mode: CommitMode::LegacyInject,
        ..FocusContext::default()
    };
    let mut seq = 1u64;
    let mut screen = String::new();
    let mut send = |screen: &mut String, key: KeyCode| {
        let ev = InputEvent {
            epoch: EpochToken::new(1, seq),
            timestamp_ms: seq * 10,
            rtt_ms: 1,
            scan_code: 0,
            virtual_key: 0,
            key,
            modifiers: KeyModifiers::default(),
            is_synthetic: false,
        };
        seq += 1;
        match eng.process_event(&focus, &ev) {
            ImeAction::LegacyReplace {
                backspaces, text, ..
            } => {
                for _ in 0..backspaces {
                    screen.pop();
                }
                screen.push_str(&text);
            }
            ImeAction::PassThrough => match key {
                KeyCode::Char(c) => screen.push(c),
                KeyCode::Backspace => {
                    screen.pop();
                }
                _ => {}
            },
            _ => {}
        }
    };
    for ch in "vieej".chars() {
        send(&mut screen, KeyCode::Char(ch));
    }
    assert_eq!(screen, "vieä");
    send(&mut screen, KeyCode::Backspace);
    assert_eq!(
        screen, "vi",
        "#75: xóa `ệ` (eä) trong VNI Windows phải xóa đủ 2 ký tự, còn `vi`"
    );

    // #4 (đợt mới): Chế độ Composition với VNI Windows khi bấm Backspace phải phát chuỗi đã encode (`vieä`),
    // tuyệt đối không phát Unicode thô (`việ`).
    let mut comp = EnViEngine::new(LayoutConfig {
        output_charset: ime_protocol::OutputCharset::VniWindows,
        ..LayoutConfig::default()
    });
    let comp_focus = FocusContext {
        focus_epoch: 1,
        commit_mode: CommitMode::Composition,
        ..FocusContext::default()
    };
    let mut cseq = 1u64;
    for ch in "vieetj".chars() {
        let ev = InputEvent {
            epoch: EpochToken::new(1, cseq),
            timestamp_ms: cseq * 10,
            rtt_ms: 1,
            scan_code: 0,
            virtual_key: 0,
            key: KeyCode::Char(ch),
            modifiers: KeyModifiers::default(),
            is_synthetic: false,
        };
        cseq += 1;
        let _ = comp.process_event(&comp_focus, &ev);
    }
    let bs = InputEvent {
        epoch: EpochToken::new(1, cseq),
        timestamp_ms: cseq * 10,
        rtt_ms: 1,
        scan_code: 0,
        virtual_key: 0,
        key: KeyCode::Backspace,
        modifiers: KeyModifiers::default(),
        is_synthetic: false,
    };
    assert_eq!(
        comp.process_event(&comp_focus, &bs),
        ImeAction::UpdatePreedit {
            text: "vieât".to_owned(),
            cursor_chars: 5,
            epoch: bs.epoch,
        },
        "xóa bước dấu `j` phải vẫn là chuỗi mã hóa VNI Windows (không ra Unicode thô)"
    );
}

#[test]
fn rtf_hex_fallback_followed_by_multibyte_text_never_panics() {
    // Rà soát 02/01/2027: sau dấu nháy thoát là chữ nhiều byte chứ không phải hai chữ số hex
    // thì bước nhảy cố định 4 byte cắt giữa một ký tự UTF-8 và làm panic khi cắt chuỗi.
    let with_text = [
        r"{\rtf1\ansi\uc1 \u7871\'ế text}",
        r"{\rtf1\ansi\uc2 \u7871\'ư\'ơ text}",
    ];
    for rtf in with_text {
        assert!(
            core_ime::convert_rtf_charset(rtf, 1).contains("text"),
            "{rtf}"
        );
    }
    let _ = core_ime::convert_rtf_charset(r"{\rtf1\uc1 \u225\'", 1);
    let _ = core_ime::convert_rtf_charset(r"{\rtf1\uc1 \u225\'é", 1);
}

#[test]
fn uppercase_vietnamese_heading_keeps_single_vowel_words() {
    // Rà soát 02/01/2027: dòng tiêu đề toàn chữ hoa tiếng Việt thì "AS" là "Á" chứ không phải từ tiếng Anh.
    for (typed, want) in [
        ("CHAAU AS ", "CHÂU Á "),
        ("DDOONG NAM AS ", "ĐÔNG NAM Á "),
        ("dufng US ", "dùng US "),
        ("US ", "US "),
        ("heej ddieeuf hafnh OS ", "hệ điều hành OS "),
    ] {
        let mut engine = EnViEngine::new(LayoutConfig::default());
        assert_eq!(
            type_sequence(&mut engine, typed, CommitMode::LegacyInject),
            want,
            "{typed:?}"
        );
    }
}

#[test]
fn vietnamese_words_joined_by_slash_hyphen_or_abbreviation_dot_get_their_marks() {
    // Rà soát 02/01/2027: dấu nối sau một từ không dấu khóa cả cụm về chữ thô, nên "anh/chij"
    // không bao giờ ra "anh/chị". URL, email, mã và từ tiếng Anh có gạch nối phải giữ nguyên.
    let marked = [
        ("anh/chij ", "anh/chị "),
        ("nam/nuwx ", "nam/nữ "),
        ("con/chasu ", "con/cháu "),
        ("Anh-Vieetj ", "Anh-Việt "),
        ("TP.DDaf ", "TP.Đà "),
        ("Q.Taan ", "Q.Tân "),
        ("anh/chij/em ", "anh/chị/em "),
    ];
    let untouched = [
        "e-sim ",
        "e-test ",
        "check-in ",
        "km/h ",
        "and/or ",
        "src/main.rs ",
        "https://a.vn/chij ",
        "a@b.vn ",
        "user_name ",
        "file.txt ",
        "google.com/nuwx ",
        "v.v. ",
        "3g/4g ",
    ];
    for mode in [CommitMode::LegacyInject, CommitMode::Composition] {
        for (typed, want) in marked {
            let mut engine = EnViEngine::new(LayoutConfig::default());
            assert_eq!(
                type_sequence(&mut engine, typed, mode),
                want,
                "mode={mode:?} typed={typed:?}"
            );
        }
        for typed in untouched {
            let mut engine = EnViEngine::new(LayoutConfig::default());
            assert_eq!(
                type_sequence(&mut engine, typed, mode),
                typed,
                "mode={mode:?} typed={typed:?}"
            );
        }
    }
}
