// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Rà soát 02/01/2027 (mục 4): `EnVi.exe --self-test` từng đặt `tsf_available: true` và chỉ đọc
//! `TsfUpdateComposition`, tức kiểm một đường mà bản phát hành không bao giờ đi.

use std::process::Command;

fn self_test_output() -> (bool, String) {
    match Command::new(env!("CARGO_BIN_EXE_EnVi"))
        .arg("--self-test")
        .output()
    {
        Ok(out) => (
            out.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        ),
        Err(e) => (false, format!("không chạy được EnVi: {e}")),
    }
}

#[test]
fn self_test_binary_goes_through_the_send_input_path_the_tray_host_uses() {
    let (passed, text) = self_test_output();
    assert!(passed, "{text}");
    assert!(text.contains("LegacySendInput"), "{text}");
    assert!(text.contains("SafeCommitUnicode"), "{text}");
    assert!(text.contains("việt"), "{text}");
    assert!(!text.contains("Tsf"), "{text}");
}

#[test]
fn replay_types_the_word_with_backspaces_and_unicode_only() {
    let local = adapter_win::self_test::replay(
        "notepad.exe",
        ime_protocol::RemoteCommitPolicy::PassThroughToRemote,
        "vieetj ",
    );
    assert!(
        matches!(&local, Ok(trace) if trace.screen == "việt " && trace.legacy_send_inputs > 0),
        "{local:?}"
    );
    // Phiên điều khiển từ xa đặt "Gõ trực tiếp": chữ chỉ được chốt nguyên cụm, không xóa lùi sang máy kia.
    let remote = adapter_win::self_test::replay(
        "mstsc.exe",
        ime_protocol::RemoteCommitPolicy::LocalSafeCommit,
        "vieetj ",
    );
    assert!(
        matches!(&remote, Ok(trace) if trace.screen == "việt "
            && trace.safe_commits > 0
            && trace.legacy_send_inputs == 0),
        "{remote:?}"
    );
    // Phiên từ xa mặc định: nhường hết cho bộ gõ của máy kia.
    let yielded = adapter_win::self_test::replay(
        "mstsc.exe",
        ime_protocol::RemoteCommitPolicy::PassThroughToRemote,
        "vieetj ",
    );
    assert!(
        matches!(&yielded, Ok(trace) if trace.screen == "vieetj "
            && trace.safe_commits == 0
            && trace.legacy_send_inputs == 0),
        "{yielded:?}"
    );
}
