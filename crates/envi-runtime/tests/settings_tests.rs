// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
//! Lưu cài đặt không được làm hỏng gõ tắt; nhận đúng bộ gõ khác trên Windows.

use envi_runtime::{
    format_macro_lines, is_rival_ime_exe, is_vietnamese_layout, merge_macro_lines,
    pick_replacement_layout, prune_typing_reports, typing_report_expired,
    TYPING_REPORT_MAX_AGE_SECS,
};
use std::collections::BTreeMap;

#[test]
fn saving_untouched_macros_keeps_line_breaks() {
    let old = BTreeMap::from([
        ("dc".to_owned(), "Số 1\r\nHà Nội".to_owned()),
        ("ko".to_owned(), "không".to_owned()),
    ]);
    assert_eq!(merge_macro_lines(&format_macro_lines(&old), &old), old);
    let edited = merge_macro_lines("dc = Huế\r\nko = không", &old);
    assert_eq!(edited["dc"], "Huế");
}

#[test]
fn only_known_input_methods_are_rivals() {
    assert!(is_rival_ime_exe("VnKey.exe"));
    assert!(is_rival_ime_exe("VNKEY64.EXE"));
    assert!(is_rival_ime_exe("VnKeyArm64.exe"));
    for safe in [
        "EnVi.exe",
        "explorer.exe",
        "VietBank.exe",
        "keyboard.exe",
        "",
    ] {
        assert!(!is_rival_ime_exe(safe), "{safe}");
    }
}

/// Chủ dự án chốt 02/01/2027: tắt cả bộ gõ tiếng Việt có sẵn của Windows, nhưng vẫn nhường Trung/Nhật/Hàn.
#[test]
fn windows_vietnamese_layout_is_replaced_by_a_latin_one() {
    const VI: usize = 0x042A_042A;
    const EN: usize = 0x0409_0409;
    const FR: usize = 0x040C_040C;
    const JA: usize = 0x0411_0411;
    assert!(is_vietnamese_layout(VI));
    assert!(!is_vietnamese_layout(EN));
    assert!(!is_vietnamese_layout(JA));
    assert_eq!(pick_replacement_layout(&[VI, FR, EN]), Some(EN));
    assert_eq!(pick_replacement_layout(&[VI, FR]), Some(FR));
    assert_eq!(pick_replacement_layout(&[VI, JA]), None);
    assert_eq!(pick_replacement_layout(&[VI, 0]), None);
    assert_eq!(pick_replacement_layout(&[]), None);
}

/// Tệp đoạn gõ chứa chữ thật: chỉ giữ 7 ngày, và chỉ xóa đúng tệp do EnVi tạo.
#[test]
fn saved_typing_reports_expire_after_seven_days() {
    let now = 2_000_000_000_u64;
    let old = now - TYPING_REPORT_MAX_AGE_SECS - 1;
    let fresh = now - TYPING_REPORT_MAX_AGE_SECS;
    assert!(typing_report_expired(&format!("loi-{old}.txt"), now));
    assert!(!typing_report_expired(&format!("loi-{fresh}.txt"), now));
    assert!(!typing_report_expired(
        &format!("loi-{}.txt", now + 60),
        now
    ));
    for other in [
        "config.json",
        "loi-.txt",
        "loi-abc.txt",
        "loi-1.log",
        "x-loi-1.txt",
    ] {
        assert!(!typing_report_expired(other, now), "{other}");
    }

    let dir = std::env::temp_dir().join(format!("envi-prune-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(dir.join(format!("loi-{old}.txt.d"))).is_ok());
    let keep = [format!("loi-{fresh}.txt"), "ghi-chu.txt".to_owned()];
    let gone = format!("loi-{old}.txt");
    for name in keep.iter().chain([&gone]) {
        assert!(std::fs::write(dir.join(name), "x").is_ok());
    }
    assert_eq!(prune_typing_reports(&dir, now), 1);
    assert!(!dir.join(&gone).exists());
    assert!(keep.iter().all(|name| dir.join(name).exists()));
    assert_eq!(prune_typing_reports(&dir.join("khong-co"), now), 0);
    let _ = std::fs::remove_dir_all(&dir);
}
