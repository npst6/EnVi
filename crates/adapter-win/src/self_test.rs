// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Tự kiểm của `EnVi.exe --self-test`: phát lại một từ qua đúng đường quyết định mà bản phát hành
//! dùng (bộ bắt phím `WH_KEYBOARD_LL` + `SendInput`, tức `tsf_available: false`).
//!
//! Rà soát 02/01/2027: bản cũ đặt `tsf_available: true` và chỉ đọc `TsfUpdateComposition`, một đường
//! không có trong bản phát hành, nên "PASS" không nói gì về thứ người dùng thật sự chạy.

use ime_protocol::{KeyModifiers, LayoutConfig, RemoteCommitPolicy};

use crate::{WinDirective, WinFocusInfo, WinKeyEvent, WinSession};

/// Kết quả phát lại: chữ hiện trên màn hình giả lập và số lần đi qua từng đường chèn.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Trace {
    pub screen: String,
    pub legacy_send_inputs: usize,
    pub safe_commits: usize,
}

/// Chạy ba ca của đường `SendInput`. Trả về dòng tóm tắt để in, hoặc mô tả ca hỏng.
pub fn run() -> Result<String, String> {
    const KEYS: &str = "vieetj ";
    const WORD: &str = "việt ";
    let check = |name: &str, trace: &Trace, screen: &str, right_path: bool| {
        if trace.screen == screen && right_path {
            Ok(())
        } else {
            Err(format!("{name}: mong {screen:?}, nhận {trace:?}"))
        }
    };
    let local = replay("notepad.exe", RemoteCommitPolicy::PassThroughToRemote, KEYS)?;
    check(
        "LegacySendInput",
        &local,
        WORD,
        local.legacy_send_inputs > 0 && local.safe_commits == 0,
    )?;
    let direct = replay("mstsc.exe", RemoteCommitPolicy::LocalSafeCommit, KEYS)?;
    check(
        "SafeCommitUnicode",
        &direct,
        WORD,
        direct.safe_commits > 0 && direct.legacy_send_inputs == 0,
    )?;
    let yielded = replay("mstsc.exe", RemoteCommitPolicy::PassThroughToRemote, KEYS)?;
    check(
        "PassThroughToRemote",
        &yielded,
        KEYS,
        yielded.safe_commits == 0 && yielded.legacy_send_inputs == 0,
    )?;
    Ok(format!(
        "LegacySendInput {KEYS:?} -> {:?}; SafeCommitUnicode {KEYS:?} -> {:?}; PassThroughToRemote {KEYS:?} -> {:?}",
        local.screen, direct.screen, yielded.screen
    ))
}

/// Gõ `keys` vào một app giả lập tên `process`, áp từng chỉ thị lên "màn hình" như tầng khay làm:
/// phím đi nguyên thì thêm chữ, `LegacySendInput` thì xóa lùi rồi chèn, `SafeCommitUnicode` thì chèn.
pub fn replay(process: &str, policy: RemoteCommitPolicy, keys: &str) -> Result<Trace, String> {
    let mut session = WinSession::new(LayoutConfig {
        remote_policy: policy,
        ..LayoutConfig::default()
    });
    let _ = session.on_focus_changed(&WinFocusInfo {
        hwnd: 1,
        process_name: process.to_owned(),
        class_name: "Edit".to_owned(),
        tsf_available: false,
    });
    let mut trace = Trace::default();
    for (index, ch) in keys.chars().enumerate() {
        let directive = session.handle_key(&WinKeyEvent {
            scan_code: 0,
            virtual_key: if ch == ' ' {
                crate::win_controller::VK_SPACE
            } else {
                0
            },
            unicode_char: Some(ch),
            modifiers: KeyModifiers::default(),
            timestamp_ms: (index as u64 + 1) * 10,
            rtt_ms: 2,
            is_synthetic: false,
        });
        match directive {
            WinDirective::PassThrough => trace.screen.push(ch),
            WinDirective::HandledNoOp => {}
            WinDirective::LegacySendInput {
                backspaces, text, ..
            } => {
                for _ in 0..backspaces {
                    if trace.screen.pop().is_none() {
                        return Err(format!(
                            "phím {ch:?}: xóa lùi quá số chữ đang có trên màn hình"
                        ));
                    }
                }
                trace.screen.push_str(&text);
                trace.legacy_send_inputs += 1;
            }
            WinDirective::SafeCommitUnicode { text, .. } => {
                trace.screen.push_str(&text);
                trace.safe_commits += 1;
            }
            other => {
                return Err(format!(
                    "phím {ch:?}: chỉ thị {other:?} không thuộc đường SendInput của bản phát hành"
                ));
            }
        }
    }
    Ok(trace)
}
