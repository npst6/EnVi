// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! `adapter-win`: Tầng kết nối Windows (`WH_KEYBOARD_LL` + `SendInput` có kiểm soát + bảo vệ UIPI và chuỗi Clipboard).
//!
//! Đường đang phát hành (sửa lời mô tả ngày 02/01/2027, trước đó ghi "ưu tiên TSF"): tiến trình khay
//! `EnVi.exe` bắt phím bằng `WH_KEYBOARD_LL` và gửi chữ bằng `SendInput`; nó luôn báo
//! `tsf_available: false`. Nhánh TSF (`WinDirective::Tsf*`, `ffi`, `include/envi_win.h`,
//! `packaging/windows/EnViTsfDll.cpp`) là bản thử nghiệm: không được build vào bộ cài, không được đăng ký
//! với Windows, chưa từng chạy trên máy người dùng.
//!
//! - `win_controller` (`#[forbid(unsafe_code)]`): điều phối chế độ `LegacyInject` (và TSF thử nghiệm), kiểm tra quyền UIPI,
//!   chốt kép `focus_epoch` + `max_backspaces_cap`, tự nhận diện ứng dụng điều khiển từ xa (`mstsc`, `RustDesk`, ...)
//!   và dự phòng Clipboard có kiểm tra `GetClipboardSequenceNumber`.
//! - `win_os`: giao diện dò hệ thống (`WinOsProbe`) kiểm tra ô mật khẩu và số thứ tự Clipboard.
//! - `ffi`: cầu nối C-ABI chống panic (`catch_unwind` + kiểm NULL) cho TSF COM DLL thử nghiệm (chưa phát hành).

pub mod ffi;
pub mod host_policy;
pub mod password_state;
pub mod self_test;
#[cfg_attr(not(target_os = "windows"), allow(dead_code, unused_imports))]
mod settings;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
mod tray_cmd;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod win32_focus;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
mod win32_secret;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod win32_sound;
#[cfg(target_os = "windows")]
pub mod win32_spawn;
#[cfg(target_os = "windows")]
mod win32_startup;
pub mod win32_tray;
pub mod win_controller;
pub mod win_os;

pub use win_controller::{
    is_remote_win_process, ClipboardFallbackPlan, WinDirective, WinFocusInfo, WinKeyEvent,
    WinSession,
};
pub use win_os::{WinElevationState, WinHostStubProbe, WinOsProbe};
