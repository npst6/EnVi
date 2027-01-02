// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

//! Rà soát 02/01/2027: bộ đọc `config.json` của Rust phải hiểu tệp giống bộ đọc JSON chuẩn của
//! phần Cài đặt (Swift, Python), nếu không hai bên thấy hai cấu hình khác nhau từ cùng một tệp.

use envi_runtime::{load_config_with_backup, parse_json_string, parse_json_string_map};
use ime_protocol::InputMethod;

#[test]
fn backspace_and_form_feed_escapes_are_control_characters() {
    let raw = r#"{"note":"a\bb\fc"}"#;
    assert_eq!(
        parse_json_string(raw, "note").as_deref(),
        Some("a\x08b\x0cc")
    );
}

#[test]
fn one_macro_that_is_not_text_does_not_drop_the_macros_after_it() {
    let raw = r#"{"macros":{"a":"một","b":2,"c":{"x":"y"},"d":"bốn"}}"#;
    let macros = parse_json_string_map(raw, "macros");
    assert_eq!(macros.get("a").map(String::as_str), Some("một"));
    assert_eq!(macros.get("d").map(String::as_str), Some("bốn"));
    assert_eq!(macros.len(), 2);
}

#[test]
fn a_config_with_junk_after_a_value_falls_back_to_the_backup() {
    let dir = std::env::temp_dir().join(format!("envi-strict-json-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(&dir).is_ok());
    let config = dir.join("config.json");
    let backup = dir.join("config.json.bak");
    assert!(std::fs::write(&backup, r#"{"method":1}"#).is_ok());
    for broken in [
        r#"{"method":2 junk}"#,
        r#"{"method":2,}"#,
        r#"{"method":2 "modernTone":1}"#,
        r#"{"method":2,"macros":{"a":"b"]}"#,
        r#"{"method":02}"#,
    ] {
        assert!(std::fs::write(&config, broken).is_ok());
        assert_eq!(
            load_config_with_backup(&config).engine.method,
            InputMethod::Vni,
            "tệp hỏng vẫn được tin: {broken}"
        );
    }
    assert!(std::fs::write(
        &config,
        r#" { "method" : 2 , "macros" : { "a" : "b" } , "x" : [1, -2.5e3, true, null] } "#
    )
    .is_ok());
    assert_eq!(
        load_config_with_backup(&config).engine.method,
        InputMethod::Viqr
    );
    let _ = std::fs::remove_dir_all(&dir);
}
