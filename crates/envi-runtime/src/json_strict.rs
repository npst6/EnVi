// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
//! Kiểm một chuỗi có đúng là JSON theo RFC 8259 hay không, không dựng cây giá trị.
//!
//! Phần Cài đặt (Swift, Python) đọc `config.json` bằng bộ đọc JSON chuẩn; bộ quét nhẹ của Rust thì
//! dễ dãi hơn. Tệp mà bên kia coi là hỏng thì bên này cũng phải coi là hỏng để cùng rơi về `.bak`
//! (rà soát 02/01/2027).

/// Trần độ sâu lồng nhau: cấu hình thật chỉ sâu 2–3 tầng, chặn tệp cố tình lồng sâu làm tràn ngăn xếp.
const MAX_DEPTH: usize = 32;

/// `true` khi cả chuỗi là đúng một đối tượng JSON hợp lệ (cho phép khoảng trắng hai đầu).
#[must_use]
pub fn is_strict_json_object(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    let start = skip_space(bytes, 0);
    if bytes.get(start) != Some(&b'{') {
        return false;
    }
    value_end(bytes, start, 0).is_some_and(|end| skip_space(bytes, end) == bytes.len())
}

fn skip_space(bytes: &[u8], mut i: usize) -> usize {
    while matches!(bytes.get(i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        i += 1;
    }
    i
}

/// Vị trí ngay sau giá trị bắt đầu tại `i`, hoặc `None` nếu giá trị sai cú pháp.
fn value_end(bytes: &[u8], i: usize, depth: usize) -> Option<usize> {
    if depth > MAX_DEPTH {
        return None;
    }
    match *bytes.get(i)? {
        b'{' => members_end(bytes, i + 1, depth, b'}', true),
        b'[' => members_end(bytes, i + 1, depth, b']', false),
        b'"' => string_end(bytes, i),
        b't' => literal_end(bytes, i, b"true"),
        b'f' => literal_end(bytes, i, b"false"),
        b'n' => literal_end(bytes, i, b"null"),
        _ => number_end(bytes, i),
    }
}

fn members_end(bytes: &[u8], start: usize, depth: usize, close: u8, keyed: bool) -> Option<usize> {
    let mut i = skip_space(bytes, start);
    if bytes.get(i) == Some(&close) {
        return Some(i + 1);
    }
    loop {
        if keyed {
            i = skip_space(bytes, string_end(bytes, i)?);
            if bytes.get(i) != Some(&b':') {
                return None;
            }
            i = skip_space(bytes, i + 1);
        }
        i = skip_space(bytes, value_end(bytes, i, depth + 1)?);
        match *bytes.get(i)? {
            b',' => i = skip_space(bytes, i + 1),
            b if b == close => return Some(i + 1),
            _ => return None,
        }
    }
}

fn string_end(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut i = start + 1;
    loop {
        match *bytes.get(i)? {
            b'"' => return Some(i + 1),
            b'\\' => match *bytes.get(i + 1)? {
                b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => i += 2,
                b'u' => {
                    let hex = bytes.get(i + 2..i + 6)?;
                    if !hex.iter().all(u8::is_ascii_hexdigit) {
                        return None;
                    }
                    i += 6;
                }
                _ => return None,
            },
            0x00..=0x1f => return None,
            _ => i += 1,
        }
    }
}

fn literal_end(bytes: &[u8], i: usize, word: &[u8]) -> Option<usize> {
    let end = i + word.len();
    (bytes.get(i..end)? == word).then_some(end)
}

fn digits_end(bytes: &[u8], mut i: usize) -> Option<usize> {
    let start = i;
    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
    }
    (i > start).then_some(i)
}

fn number_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    if bytes.get(i) == Some(&b'-') {
        i += 1;
    }
    // Số không được có số 0 đứng đầu ("02"), đúng như bộ đọc chuẩn từ chối.
    i = if bytes.get(i) == Some(&b'0') {
        i + 1
    } else {
        digits_end(bytes, i)?
    };
    if bytes.get(i) == Some(&b'.') {
        i = digits_end(bytes, i + 1)?;
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        i = digits_end(bytes, i)?;
    }
    Some(i)
}
