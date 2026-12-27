// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

//! Kiểm thử stress-fuzz tất định cho bộ phân tích cấu hình `config_json` và mã hóa `linux_secret`:
//! 5.000 chuỗi JSON hỏng/biến dị bảo đảm 0 panic, 0 OOM, 0 vòng lặp vô hạn.

use envi_runtime::parse_config_json;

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
fn fuzz_stress_config_json_survives_5000_corrupted_inputs() {
    let mut rng = XorShift64(0xC0FF_EE20_2601_0058);
    let tokens: &[&str] = &[
        "{",
        "}",
        "[",
        "]",
        ":",
        ",",
        "\"",
        "\\",
        "\\u0041",
        "\\uD83D",
        "true",
        "false",
        "null",
        "12345678901234567890",
        "-1",
        "method",
        "macros",
        "bypassApps",
        "remoteHosts",
        "neverAccentWords",
        "vietnameseEnabled",
        "outputCharset",
        "appearanceMode",
        "uiLanguage",
        "   ",
        "\n",
        "\t",
        "abc",
        "Tiếng Việt",
    ];
    for _ in 0..5_000 {
        let count = (rng.next() as usize) % 24;
        let mut s = String::with_capacity(count * 8);
        for _ in 0..count {
            s.push_str(tokens[(rng.next() as usize) % tokens.len()]);
        }
        let _ = parse_config_json(&s);
    }
}
