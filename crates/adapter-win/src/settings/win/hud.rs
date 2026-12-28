// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

//! Huy hiệu nổi `V` / `E` thoáng qua 0,7 giây ở mép dưới màn hình khi chuyển Việt – Anh.
//! Dùng `WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW` nên tuyệt đối
//! không cướp tiêu điểm bàn phím, không làm thu nhỏ game toàn màn hình và tự hủy sau 700 ms.

use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use envi_runtime::Appearance;

use super::canvas::{solid, Buffer, Canvas, Fonts};
use super::ffi::*;
use super::system;
use crate::settings::layout::{Align, Font, Rect};
use crate::settings::palette::{accent_rgb, palette_with_accent, Rgb};
use crate::settings::tr;

const CLASS: &str = "EnViModeHudClass";
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_TIMER: u32 = 0x0113;
const HUD_TIMER: usize = 91;
const HUD_MS: u32 = 700;
const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const SW_SHOWNOACTIVATE: i32 = 4;
const SPI_GETWORKAREA: u32 = 0x0030;
const HUD_W: f32 = 136.0;
const HUD_H: f32 = 40.0;

struct HudState {
    hwnd: Handle,
    enabled: bool,
    accent: u8,
    appearance: Appearance,
    scale: f32,
}

thread_local! {
    static HUD: RefCell<Option<HudState>> = const { RefCell::new(None) };
}

/// Hiện nhanh huy hiệu `V · Tiếng Việt` hoặc `E · Tiếng Anh` trong 700 ms (0 cướp tiêu điểm).
pub fn flash(enabled: bool, accent: u8, appearance: Appearance) {
    let existing = HUD.with(|cell| {
        cell.borrow_mut().as_mut().map(|st| {
            st.enabled = enabled;
            st.accent = accent;
            st.appearance = appearance;
            st.hwnd
        })
    });
    if let Some(hwnd) = existing.filter(|h| !h.is_null()) {
        // SAFETY: cửa sổ do chính luồng UI này tạo và còn sống.
        unsafe {
            let _ = SetTimer(hwnd, HUD_TIMER, HUD_MS, None);
            let _ = InvalidateRect(hwnd, ptr::null(), 0);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        return;
    }

    let class_w = wide(CLASS);
    let title_w = wide("EnVi");
    // SAFETY: đăng ký lớp và tạo cửa sổ popup không nhận tiêu điểm trên luồng UI.
    unsafe {
        let h_inst = GetModuleHandleW(ptr::null());
        let wc = WNDCLASSW {
            style: 0,
            proc: Some(hud_proc),
            class_extra: 0,
            window_extra: 0,
            instance: h_inst,
            icon: ptr::null_mut(),
            cursor: ptr::null_mut(),
            background: ptr::null_mut(),
            menu_name: ptr::null(),
            class_name: class_w.as_ptr(),
        };
        let _ = RegisterClassW(&wc);

        let mut wa = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut wa as *mut RECT).cast(), 0);
        let scale = system::scale_of(ptr::null_mut()).max(1.0);
        let px_w = (HUD_W * scale).round() as i32;
        let px_h = (HUD_H * scale).round() as i32;
        let x = wa.left + (wa.right - wa.left - px_w) / 2;
        let y = (wa.bottom - px_h - (28.0 * scale).round() as i32).max(wa.top + 16);

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_w.as_ptr(),
            title_w.as_ptr(),
            WS_POPUP,
            x,
            y,
            px_w,
            px_h,
            ptr::null_mut(),
            ptr::null_mut(),
            h_inst,
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        let dark = system::is_dark(appearance);
        system::dress_popup(hwnd, dark);

        HUD.with(|cell| {
            *cell.borrow_mut() = Some(HudState {
                hwnd,
                enabled,
                accent,
                appearance,
                scale,
            });
        });
        let _ = SetTimer(hwnd, HUD_TIMER, HUD_MS, None);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

unsafe extern "system" fn hud_proc(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize {
    catch_unwind(AssertUnwindSafe(|| match msg {
        WM_ERASEBKGND => 1,
        WM_TIMER if w == HUD_TIMER => {
            let _ = KillTimer(hwnd, HUD_TIMER);
            let _ = DestroyWindow(hwnd);
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            if !dc.is_null() {
                HUD.with(|cell| {
                    if let Some(st) = cell.borrow().as_ref() {
                        paint_hud(dc, &ps.rect, st);
                    }
                });
                let _ = EndPaint(hwnd, &ps);
            }
            0
        }
        WM_DESTROY => {
            HUD.with(|cell| {
                let _ = cell.borrow_mut().take();
            });
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }))
    .unwrap_or(0)
}

fn paint_hud(dc: Handle, dirty: &RECT, st: &HudState) {
    let px_w = (HUD_W * st.scale).round() as i32;
    let px_h = (HUD_H * st.scale).round() as i32;
    let Some(buf) = Buffer::new(px_w, px_h) else {
        return;
    };
    let fonts = Fonts::new(st.scale);
    let c = Canvas {
        buffer: &buf,
        fonts: &fonts,
        scale: st.scale,
        scrolled: 0,
    };
    let dark = system::is_dark(st.appearance);
    let p = palette_with_accent(dark, st.accent);
    let full = Rect::new(0.0, 0.0, HUD_W, HUD_H);
    c.round(full, 12.0, solid(p.card));
    c.outline(full, 12.0, 1.0, p.line);

    let badge_bg = if st.enabled {
        accent_rgb(st.accent, dark)
    } else {
        Rgb(0x32_7E_F5)
    };
    let badge = Rect::new(8.0, 7.0, 26.0, 26.0);
    c.round(badge, 8.0, solid(badge_bg));
    c.text(
        badge,
        if st.enabled { "V" } else { "E" },
        Font::Strong,
        Rgb::WHITE,
        Align::Center,
    );

    let label = if st.enabled {
        tr("Tiếng Việt", "Vietnamese")
    } else {
        tr("Tiếng Anh", "English")
    };
    c.text(
        Rect::new(42.0, 0.0, HUD_W - 50.0, HUD_H),
        label,
        Font::Strong,
        p.text.over(p.card),
        Align::Left,
    );

    let from = RECT {
        left: dirty.left,
        top: dirty.top,
        right: dirty.right.min(px_w),
        bottom: dirty.bottom.min(px_h),
    };
    buf.copy(dc, dirty.left, dirty.top, &from);
}
