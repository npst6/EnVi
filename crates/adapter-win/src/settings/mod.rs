// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

//! Cửa sổ Cài đặt của `EnVi.exe`, theo `docs/guides/GIAO-DIEN.md`.
//!
//! Màu, chữ, danh sách hàng và bố cục không đụng tới Windows nên kiểm được trên mọi máy;
//! thư mục `win/` chỉ vẽ lại bố cục đó và chuyển thao tác thành lệnh.

#[cfg(test)]
mod ico;
mod layout;
mod macro_file;
mod model;
mod pages;
mod palette;
mod text;
pub(crate) mod tone;

#[cfg(target_os = "windows")]
#[allow(unsafe_code, clippy::upper_case_acronyms)]
mod win;

#[cfg(test)]
mod tests;

pub(crate) use text::{english, tr};
#[cfg(target_os = "windows")]
pub(crate) use win::{
    handle_message, hud, is_admin, open, quick_menu, reload, show_enabled, show_status,
    trim_working_set, use_language,
};
