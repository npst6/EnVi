// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

//! Bảng màu trong `docs/guides/GIAO-DIEN.md`. Đổi ở tài liệu trước rồi mới đổi ở đây.

use super::model::Page;

/// `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u32);

impl Rgb {
    pub const WHITE: Self = Self(0xFF_FFFF);
    pub const BLACK: Self = Self(0);

    pub const fn channels(self) -> [u32; 3] {
        [(self.0 >> 16) & 0xFF, (self.0 >> 8) & 0xFF, self.0 & 0xFF]
    }

    /// Trộn `top` lên màu này; `amount` từ 0 tới 1.
    pub fn mix(self, top: Self, amount: f32) -> Self {
        let (a, b) = (self.channels(), top.channels());
        let amount = amount.clamp(0.0, 1.0);
        let one = |i: usize| {
            let (from, to) = (a[i] as f32, b[i] as f32);
            (from + (to - from) * amount).round() as u32
        };
        Self(one(0) << 16 | one(1) << 8 | one(2))
    }
}

/// Màu phủ có độ trong; giữ nguyên dạng trong tài liệu để dễ đối chiếu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shade {
    pub color: Rgb,
    pub alpha: f32,
}

impl Shade {
    pub fn over(self, base: Rgb) -> Rgb {
        base.mix(self.color, self.alpha)
    }
}

const fn black(alpha: f32) -> Shade {
    Shade {
        color: Rgb::BLACK,
        alpha,
    }
}

const fn white(alpha: f32) -> Shade {
    Shade {
        color: Rgb::WHITE,
        alpha,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub window: Rgb,
    pub sidebar: Rgb,
    pub card: Rgb,
    pub line: Shade,
    pub text: Shade,
    pub muted: Shade,
    pub hover: Shade,
    pub button: Shade,
    pub switch_off: Shade,
    pub accent: Rgb,
}

pub const LIGHT: Palette = Palette {
    // Khớp chuẩn Apple System Settings / Raycast: sidebar xám dịu, thẻ trắng tinh nổi trên nền #F5F5F7.
    window: Rgb(0xF5_F5F7),
    sidebar: Rgb(0xEC_ECEF),
    card: Rgb(0xFF_FFFF),
    line: black(0.075),
    text: black(0.90),
    muted: black(0.66),
    hover: black(0.03),
    button: black(0.06),
    switch_off: black(0.12),
    accent: Rgb(0x0A_66D6),
};

pub const DARK: Palette = Palette {
    window: Rgb(0x1E_1E1E),
    sidebar: Rgb(0x25_2527),
    card: Rgb(0x2B_2B2E),
    line: white(0.12),
    text: white(0.92),
    muted: white(0.70),
    hover: white(0.045),
    button: white(0.10),
    switch_off: white(0.18),
    accent: Rgb(0x3B_82F6),
};

pub const fn palette(dark: bool) -> Palette {
    if dark {
        DARK
    } else {
        LIGHT
    }
}

/// 5 màu nhấn chuẩn Apple HIG (0=Xanh, 1=Tím, 2=Xanh lá, 3=Cam, 4=Hồng).
pub const fn accent_rgb(index: u8, dark: bool) -> Rgb {
    let (light, night) = match index {
        1 => (0x61_55F5, 0x7C_6FFF),
        2 => (0x28_A745, 0x30_D158),
        3 => (0xE6_7700, 0xFF_9F0A),
        4 => (0xD6_336C, 0xFF_375F),
        _ => (0x0A_66D6, 0x3B_82F6),
    };
    Rgb(if dark { night } else { light })
}

pub const fn palette_with_accent(dark: bool, accent: u8) -> Palette {
    let mut p = palette(dark);
    p.accent = accent_rgb(accent, dark);
    p
}

/// Màu ô biểu tượng của từng trang.
pub const fn tile(page: Page, dark: bool) -> Rgb {
    let (light, night) = match page {
        Page::Typing => (0x0A_66D6, 0x3B_82F6),
        Page::Macros => (0x61_55F5, 0x6D_7CFF),
        Page::Apps => (0x34_C759, 0x30_D158),
        Page::System => (0x8E_8E93, 0x98_989D),
        Page::About => (0x00_C3D0, 0x00_D2E0),
    };
    Rgb(if dark { night } else { light })
}

/// Đỉnh ô biểu tượng pha 22% trắng, đáy giữ nguyên màu.
pub fn tile_top(color: Rgb) -> Rgb {
    color.mix(Rgb::WHITE, 0.22)
}
