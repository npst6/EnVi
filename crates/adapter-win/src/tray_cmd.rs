// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

//! Mã lệnh `WM_COMMAND` của cửa sổ khay, ở một nơi duy nhất.
//!
//! Rà soát 02/01/2027: cửa sổ Cài đặt từng khai lại tám mã này bằng số trần (`settings/win/actions.rs`),
//! nên đổi một mã ở khay là nút trong Cài đặt lặng lẽ gọi nhầm lệnh. Mã 1009 (xuất chẩn đoán ra
//! Desktop) đã bỏ cùng đợt vì không có nút nào gọi; không dùng lại số đó cho lệnh khác.

pub(crate) const IDM_TOGGLE: usize = 1001;
pub(crate) const IDM_TELEX: usize = 1002;
pub(crate) const IDM_VNI: usize = 1003;
pub(crate) const IDM_VIQR: usize = 1004;
pub(crate) const IDM_SETTINGS: usize = 1005;
pub(crate) const IDM_EXIT: usize = 1006;
pub(crate) const IDM_ELEVATE: usize = 1007;
pub(crate) const IDM_RELOAD: usize = 1008;
pub(crate) const IDM_CLIP_TCVN3: usize = 1010;
pub(crate) const IDM_CLIP_TO_UNI: usize = 1011;
pub(crate) const IDM_CLIP_VNI: usize = 1012;
pub(crate) const IDM_UPDATE_NOW: usize = 1015;
pub(crate) const IDM_CHECK_UPDATE: usize = 1016;
pub(crate) const IDM_CLIP_VNI_TO_UNI: usize = 1017;
pub(crate) const IDM_CLIP_STRIP: usize = 1018;
pub(crate) const IDM_CLIP_UPPER: usize = 1019;
pub(crate) const IDM_CLIP_LOWER: usize = 1020;
pub(crate) const IDM_CLIP_TITLE: usize = 1021;
pub(crate) const IDM_CLIP_INVERT: usize = 1022;
pub(crate) const IDM_CLIP_AUTO_UNI: usize = 1023;
pub(crate) const IDM_TOGGLE_ALL: usize = 1025;
pub(crate) const IDM_SAVE_TYPING: usize = 1026;
/// Yêu cầu luồng cửa sổ cập nhật biểu tượng khay ngoài `WH_KEYBOARD_LL` (0 RPC trên đường nóng).
pub(crate) const IDM_SYNC_TRAY: usize = 1027;
/// Bật/tắt bỏ qua ứng dụng đang đứng trước ngay từ Menu nhanh ở khay hệ thống.
pub(crate) const IDM_TOGGLE_BYPASS_APP: usize = 1028;
/// Hiện huy hiệu nổi `V`/`E` thoáng qua 0,7 giây ngoài luồng `WH_KEYBOARD_LL`.
pub(crate) const IDM_HUD_FLASH: usize = 1029;
/// Luồng ghi cấu hình vừa ghi xong: cửa sổ Cài đặt (nếu đang mở) đọc lại để hiện đúng.
pub(crate) const IDM_CONFIG_SAVED: usize = 1030;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tray_command_has_its_own_number() {
        let all = [
            IDM_TOGGLE,
            IDM_TELEX,
            IDM_VNI,
            IDM_VIQR,
            IDM_SETTINGS,
            IDM_EXIT,
            IDM_ELEVATE,
            IDM_RELOAD,
            IDM_CLIP_TCVN3,
            IDM_CLIP_TO_UNI,
            IDM_CLIP_VNI,
            IDM_UPDATE_NOW,
            IDM_CHECK_UPDATE,
            IDM_CLIP_VNI_TO_UNI,
            IDM_CLIP_STRIP,
            IDM_CLIP_UPPER,
            IDM_CLIP_LOWER,
            IDM_CLIP_TITLE,
            IDM_CLIP_INVERT,
            IDM_CLIP_AUTO_UNI,
            IDM_TOGGLE_ALL,
            IDM_SAVE_TYPING,
            IDM_SYNC_TRAY,
            IDM_TOGGLE_BYPASS_APP,
            IDM_HUD_FLASH,
            IDM_CONFIG_SAVED,
        ];
        for (index, command) in all.iter().enumerate() {
            assert!(
                !all[..index].contains(command),
                "mã {command} bị dùng hai lần"
            );
            // 1009 từng là lệnh chẩn đoán ẩn: bản cũ đang chạy có thể còn gửi, không được gán lại.
            assert_ne!(*command, 1009);
        }
    }
}
