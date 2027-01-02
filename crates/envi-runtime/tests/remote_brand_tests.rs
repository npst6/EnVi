// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

//! Rà soát 02/01/2027: danh sách phần mềm điều khiển từ xa được chép tay ở bảy nơi và đã lệch, nên
//! cùng một phần mềm được nhường phím ở hệ này mà không ở hệ khác.

use std::path::Path;

/// Tệp chứa danh sách của từng nền tảng, tính từ thư mục gốc của kho.
const PLATFORM_LISTS: [&str; 7] = [
    "crates/adapter-win/src/win_controller.rs",
    "crates/adapter-mac/src/imk_controller.rs",
    "crates/adapter-linux/src/lib.rs",
    "macos/EnViMenuBarApp/Sources/EnViKeyInjector.swift",
    "packaging/linux/ibus-engine-ev",
    "packaging/linux/fcitx5/envi_fcitx5.cpp",
    "packaging/android/EnViInputMethodService.kt",
];

#[test]
fn every_platform_list_knows_the_shared_remote_brands() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut missing = Vec::new();
    for rel in PLATFORM_LISTS {
        let text = std::fs::read_to_string(root.join(rel)).unwrap_or_default();
        assert!(!text.is_empty(), "không đọc được {rel}");
        for brand in envi_runtime::REMOTE_APP_BRANDS {
            if !text.contains(&format!("\"{brand}")) {
                missing.push(format!("{rel}: {brand}"));
            }
        }
    }
    assert!(missing.is_empty(), "danh sách lệch nhau: {missing:#?}");
}
