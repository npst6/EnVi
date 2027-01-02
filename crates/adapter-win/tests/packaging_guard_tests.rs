// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Chốt tĩnh cho các tệp đóng gói Windows không biên dịch / chạy được trên máy phát triển
//! (Inno Setup, PowerShell): các lỗi của đợt rà soát 02/01/2027 không được quay lại.

use std::path::Path;

fn repo_file(relative: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    std::fs::read(&path).unwrap_or_default()
}

fn repo_text(relative: &str) -> String {
    String::from_utf8_lossy(&repo_file(relative)).into_owned()
}

/// Phần của tệp .iss từ đầu mục `[name]` tới mục kế tiếp.
fn iss_section<'a>(iss: &'a str, name: &str) -> &'a str {
    let Some(start) = iss.find(&format!("\n[{name}]")) else {
        return "";
    };
    let body = &iss[start + 1..];
    body[1..].find("\n[").map_or(body, |end| &body[..=end])
}

#[test]
fn uninstaller_removes_what_envi_creates_at_run_time() {
    let iss = repo_text("packaging/windows/EnVi.iss");
    let deleted = iss_section(&iss, "UninstallDelete");
    for leftover in [r"{app}\EnVi.exe.old", r"{app}\envi.dict", r"{app}\updates"] {
        assert!(deleted.contains(leftover), "bộ gỡ còn để lại {leftover}");
    }
    let run = iss_section(&iss, "UninstallRun");
    assert!(
        run.contains(r"CurrentVersion\Run") && run.contains("/v EnVi"),
        "bộ gỡ còn để lại mục tự khởi động HKCU Run"
    );
}

#[test]
fn installer_script_reports_a_failed_self_test_and_stays_bom_free() {
    let raw = repo_file("scripts/install-windows.ps1");
    assert!(!raw.is_empty());
    assert!(
        !raw.starts_with(&[0xEF, 0xBB, 0xBF]),
        "install-windows.ps1 không được có BOM"
    );
    let script = String::from_utf8_lossy(&raw);
    let after_self_test = script
        .split_once("& $ExePath --self-test")
        .map_or("", |(_, rest)| rest);
    let next_lines: String = after_self_test.lines().take(3).collect();
    assert!(
        next_lines.contains("$LASTEXITCODE -ne 0"),
        "mã thoát của tự kiểm phải được kiểm ngay sau khi chạy"
    );
    // Câu "đã cài và đang chạy" chỉ được in ở nhánh tự kiểm đạt.
    assert!(script.contains("if ($SelfTestFailed) {"));
}

#[test]
fn host_check_script_cannot_print_pass_without_a_passing_self_test() {
    let raw = repo_file("scripts/dev/test-windows-host.ps1");
    assert!(
        raw.starts_with(&[0xEF, 0xBB, 0xBF]),
        "tệp .ps1 chạy từ đĩa có chữ Việt phải giữ BOM"
    );
    let script = String::from_utf8_lossy(&raw);
    let (before_pass, _) = script.split_once("Write-Host \"PASS:").unwrap_or(("", ""));
    assert!(before_pass.contains("if (-not (Test-Path $evExe)) {"));
    assert!(before_pass.contains("if ($LASTEXITCODE -ne 0) {"));
    assert_eq!(before_pass.matches("exit 1").count(), 2);
    assert!(raw_bom_kept("scripts/verify.ps1"));
}

fn raw_bom_kept(relative: &str) -> bool {
    repo_file(relative).starts_with(&[0xEF, 0xBB, 0xBF])
}
