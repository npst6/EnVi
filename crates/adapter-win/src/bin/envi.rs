// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! `EnVi.exe`: bộ gõ chạy ở khay hệ thống Windows (`WH_KEYBOARD_LL` + `SendInput`) và lệnh tự kiểm.
//!
//! Usage:
//! - `EnVi.exe --version`   -> prints version & license
//! - `EnVi.exe --self-test` -> phát lại "vieetj " qua đường `LegacySendInput` / `SafeCommitUnicode` /
//!   nhường phiên từ xa; thoát mã 1 nếu một ca hỏng

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!(
            "EnVi v{} (MIT OR Apache-2.0) — https://npst6.github.io/EnVi/",
            env!("CARGO_PKG_VERSION")
        );
        return;
    }

    if !args.iter().any(|a| a == "--self-test") {
        adapter_win::win32_tray::run_windows_tray_ime();
        return;
    }

    // Rà soát 02/01/2027: tự kiểm đúng đường bản phát hành dùng (bộ bắt phím + SendInput), và thoát
    // mã khác 0 khi hỏng để bộ cài và CI nhìn thấy.
    match adapter_win::self_test::run() {
        Ok(summary) => println!(
            "EnVi v{} self-test: PASS (WH_KEYBOARD_LL + SendInput, 100% offline core) [{summary}]",
            env!("CARGO_PKG_VERSION")
        ),
        Err(why) => {
            eprintln!(
                "EnVi v{} self-test: FAILED [{why}]",
                env!("CARGO_PKG_VERSION")
            );
            std::process::exit(1);
        }
    }
}
