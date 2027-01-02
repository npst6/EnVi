// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Chuyển đổi bảng mã trực tiếp trên định dạng Rich Text Format (RTF) cho Word / Excel / LibreOffice,
//! giữ nguyên toàn bộ định dạng (in đậm, in nghiêng, cỡ chữ, màu sắc, bảng biểu).

use crate::charset::transform_vietnamese_text;

/// Chuyển đổi chuỗi RTF (Word / Excel Clipboard `Rich Text Format`) theo `mode` của
/// `transform_vietnamese_text`, giữ nguyên toàn bộ thẻ định dạng RTF và tự đổi phông
/// `.Vn*` / `VNI-*` sang `Times New Roman` / `Arial` khi chuyển sang Unicode.
#[must_use]
pub fn convert_rtf_charset(rtf: &str, mode: u8) -> String {
    if !rtf.trim_start().starts_with("{\\rtf") {
        return transform_vietnamese_text(rtf, mode);
    }
    let to_unicode = matches!(mode, 1 | 3 | 4 | 5 | 6 | 7 | 8 | 9);
    let bytes = rtf.as_bytes();
    let mut out = String::with_capacity(rtf.len() + 64);
    let mut text_buf = String::new();
    let mut i = 0usize;
    let mut depth: usize = 0;
    let mut skip_depth: Option<usize> = None;
    let mut fonttbl_depth: Option<usize> = None;
    let mut uc_skip: usize = 1;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'{' {
            flush_rtf_text(&mut text_buf, &mut out, mode, to_unicode);
            depth += 1;
            out.push('{');
            i += 1;
            continue;
        }
        if b == b'}' {
            flush_rtf_text(&mut text_buf, &mut out, mode, to_unicode);
            if skip_depth == Some(depth) {
                skip_depth = None;
            }
            if fonttbl_depth == Some(depth) {
                fonttbl_depth = None;
            }
            depth = depth.saturating_sub(1);
            out.push('}');
            i += 1;
            continue;
        }
        if b == b'\\' && i + 1 < bytes.len() {
            let next = bytes[i + 1];
            // Mã thoát byte hex `\'xx` (TCVN3 / VNI dùng rất nhiều trong Word)
            if next == b'\''
                && i + 3 < bytes.len()
                && skip_depth.is_none()
                && fonttbl_depth.is_none()
            {
                if let Some(val) = parse_hex_byte(bytes[i + 2], bytes[i + 3]) {
                    text_buf.push(char::from(val));
                    i += 4;
                    continue;
                }
            }
            // Ký tự thoát đặc biệt `\\`, `\{`, `\}`
            if matches!(next, b'\\' | b'{' | b'}') {
                if skip_depth.is_none() && fonttbl_depth.is_none() {
                    text_buf.push(char::from(next));
                } else {
                    out.push('\\');
                    out.push(char::from(next));
                }
                i += 2;
                continue;
            }
            // Đọc control word `\word[-123][ ]`
            if next.is_ascii_alphabetic() {
                let start = i;
                let mut j = i + 1;
                while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                    j += 1;
                }
                let word = &rtf[i + 1..j];
                let num_start = j;
                if j < bytes.len() && (bytes[j] == b'-' || bytes[j].is_ascii_digit()) {
                    j += 1;
                    while j < bytes.len() && bytes[j].is_ascii_digit() {
                        j += 1;
                    }
                }
                let num_str = &rtf[num_start..j];
                if j < bytes.len() && bytes[j] == b' ' {
                    j += 1;
                }
                if word == "uc" {
                    if let Ok(n) = num_str.parse::<usize>() {
                        uc_skip = n.min(8);
                    }
                }
                // Mã Unicode `\uN?` trong nội dung văn bản
                if word == "u" && skip_depth.is_none() && fonttbl_depth.is_none() {
                    if let Ok(code) = num_str.parse::<i32>() {
                        let u16_val = if code < 0 {
                            (code + 65536) as u32
                        } else {
                            code as u32
                        };
                        if let Some(ch) = char::from_u32(u16_val) {
                            text_buf.push(ch);
                        }
                        // Bỏ qua `uc_skip` ký tự dự phòng sau `\uN` (thường là `?` hoặc `\'xx`)
                        let mut skipped = 0usize;
                        while skipped < uc_skip && j < bytes.len() {
                            // Chỉ nhảy 4 byte khi đúng dạng nháy thoát + hai chữ số hex; nếu sau nó là
                            // chữ nhiều byte thì nhảy cố định sẽ cắt giữa ký tự UTF-8 (02/01/2027).
                            if bytes[j] == b'\\'
                                && j + 3 < bytes.len()
                                && bytes[j + 1] == b'\''
                                && bytes[j + 2].is_ascii_hexdigit()
                                && bytes[j + 3].is_ascii_hexdigit()
                            {
                                j += 4;
                            } else if bytes[j] == b'{' || bytes[j] == b'}' {
                                break;
                            } else if let Some(ch) = rtf.get(j..).and_then(|s| s.chars().next()) {
                                j += ch.len_utf8();
                            } else {
                                break;
                            }
                            skipped += 1;
                        }
                        i = j;
                        continue;
                    }
                }
                flush_rtf_text(&mut text_buf, &mut out, mode, to_unicode);
                if matches!(
                    word,
                    "colortbl"
                        | "stylesheet"
                        | "info"
                        | "pict"
                        | "object"
                        | "themedata"
                        | "datastore"
                ) && skip_depth.is_none()
                {
                    skip_depth = Some(depth);
                } else if word == "fonttbl" && fonttbl_depth.is_none() {
                    fonttbl_depth = Some(depth);
                }
                out.push_str(&rtf[start..j]);
                i = j;
                continue;
            }
            // Control symbol khác (vd `\*`, `\~`, `\_`)
            flush_rtf_text(&mut text_buf, &mut out, mode, to_unicode);
            if next == b'*' && skip_depth.is_none() {
                skip_depth = Some(depth);
            }
            out.push('\\');
            out.push(char::from(next));
            i += 2;
            continue;
        }
        // Dòng mới thô trong nguồn RTF là khoảng trắng cú pháp, không phải nội dung.
        if b == b'\r' || b == b'\n' {
            flush_rtf_text(&mut text_buf, &mut out, mode, to_unicode);
            out.push(char::from(b));
            i += 1;
            continue;
        }
        if skip_depth.is_some() || fonttbl_depth.is_some() {
            let ch = rtf[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
        } else {
            let ch = rtf[i..].chars().next().unwrap_or(' ');
            text_buf.push(ch);
            i += ch.len_utf8();
        }
    }
    flush_rtf_text(&mut text_buf, &mut out, mode, to_unicode);
    if to_unicode {
        replace_legacy_font_names(&out)
    } else {
        out
    }
}

fn parse_hex_byte(hi: u8, lo: u8) -> Option<u8> {
    let h = hex_val(hi)?;
    let l = hex_val(lo)?;
    Some((h << 4) | l)
}

const fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn flush_rtf_text(buf: &mut String, out: &mut String, mode: u8, to_unicode: bool) {
    if buf.is_empty() {
        return;
    }
    let converted = transform_vietnamese_text(buf, mode);
    buf.clear();
    for ch in converted.chars() {
        match ch {
            '\\' | '{' | '}' => {
                out.push('\\');
                out.push(ch);
            }
            c if c.is_ascii() => out.push(c),
            c if !to_unicode && (c as u32) <= 0xFF => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\'{:02x}", c as u32);
            }
            c => {
                use std::fmt::Write as _;
                let mut u16_buf = [0u16; 2];
                for unit in c.encode_utf16(&mut u16_buf) {
                    let signed = *unit as i16;
                    let _ = write!(out, "\\u{signed}?");
                }
            }
        }
    }
}

fn replace_legacy_font_names(rtf: &str) -> String {
    let mut out = rtf.to_owned();
    for (legacy, modern) in [
        (".VnTimeH", "Times New Roman"),
        (".VnTime", "Times New Roman"),
        (".VnArialH", "Arial"),
        (".VnArial", "Arial"),
        (".VnAvant", "Arial"),
        ("VNI-Times", "Times New Roman"),
        ("VNI-Helve", "Arial"),
        ("VNI-Aptima", "Arial"),
    ] {
        if out.contains(legacy) {
            out = out.replace(legacy, modern);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::convert_rtf_charset;

    #[test]
    fn converts_tcvn3_rtf_to_unicode_preserving_bold_and_replacing_font() {
        // TCVN3: "TiÕng ViÖt" -> "Tiếng Việt" (Õ = 0xD5 = ế, Ö = 0xD6 = ệ)
        let rtf = r"{\rtf1\ansi{\fonttbl{\f0 .VnTime;}}{\colortbl;\red0\green0\blue0;}\b Ti\'d5ng Vi\'d6t\b0}";
        let out = convert_rtf_charset(rtf, 1);
        assert!(out.contains(r"\b "), "must preserve bold tag: {out}");
        assert!(out.contains(r"\b0"), "must preserve bold end tag: {out}");
        assert!(
            out.contains("Times New Roman"),
            "must upgrade .VnTime font: {out}"
        );
        assert!(
            out.contains(r"\u7871?"),
            "must contain Unicode ế (U+1EBF=7871): {out}"
        );
        assert!(
            out.contains(r"\u7879?"),
            "must contain Unicode ệ (U+1EC7=7879): {out}"
        );
    }

    #[test]
    fn converts_unicode_rtf_strip_diacritics_preserving_italic() {
        // Unicode RTF: \i Ti\u7871?ng Vi\u7879?t\i0 -> \i Tieng Viet\i0
        let rtf = r"{\rtf1\ansi\uc1 \i Ti\u7871?ng Vi\u7879?t\i0}";
        let out = convert_rtf_charset(rtf, 4);
        assert!(
            out.contains(r"\i Tieng Viet\i0"),
            "unexpected RTF output: {out}"
        );
    }
}
