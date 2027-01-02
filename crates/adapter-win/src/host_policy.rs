// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Quyết định thuần của tầng khay Windows, tách khỏi lời gọi Win32 để kiểm được trên mọi máy:
//! có được mượn Clipboard để dán chữ sang máy từ xa không, kết luận của một lần kiểm cập nhật,
//! và cách ghi nhật ký sự kiện.

/// Một định dạng đang nằm trên Clipboard. `bytes` là cỡ khối nhớ nếu đọc được, `None` nếu Windows
/// không đưa ra khối nhớ nào (định dạng không phải khối nhớ, hoặc app chủ không dựng được dữ liệu).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipboardFormat {
    pub id: u32,
    pub bytes: Option<usize>,
}

/// Vì sao một định dạng không giữ lại được.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupGap {
    /// Không phải khối nhớ chép được theo byte (ảnh GDI, metafile, định dạng riêng của app).
    NotMemory,
    /// Là khối nhớ nhưng không đọc được lúc này.
    Unreadable,
    /// Vượt trần một định dạng hoặc trần tổng.
    TooLarge,
    /// Quá nhiều định dạng.
    TooMany,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardBackupPlan {
    /// Giữ lại được trọn vẹn: chép các định dạng này (đúng thứ tự) rồi mới được ghi đè Clipboard.
    Complete { copy: Vec<u32> },
    /// Có thứ không giữ lại được: KHÔNG đụng vào Clipboard, chèn chữ bằng đường khác.
    Incomplete { format: u32, gap: BackupGap },
}

pub const MAX_BACKUP_FORMATS: usize = 32;
pub const MAX_BACKUP_FORMAT_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_BACKUP_TOTAL_BYTES: usize = 8 * 1024 * 1024;

const CF_BITMAP: u32 = 2;
const CF_DIB: u32 = 8;
const CF_PALETTE: u32 = 9;
const CF_DIBV5: u32 = 17;

/// Định dạng mà dữ liệu là một khối nhớ `HGLOBAL` chép được theo byte: chữ, SYLK, DIF, TIFF, DIB,
/// âm thanh, danh sách tệp, locale, và mọi định dạng đăng ký tên (`0xC000..=0xFFFF`: HTML, RTF...).
#[must_use]
pub const fn is_memory_clipboard_format(id: u32) -> bool {
    matches!(id, 1 | 4 | 5 | 6 | 7 | 8 | 10 | 11 | 12 | 13 | 15 | 16 | 17)
        || (id >= 0xC000 && id <= 0xFFFF)
}

/// Ảnh `CF_BITMAP` và bảng màu `CF_PALETTE` là tay cầm GDI, nhưng Windows tự dựng lại chúng khi
/// Clipboard có `CF_DIB` / `CF_DIBV5`; giữ được DIB là đủ.
const fn rebuilt_from_dib(id: u32) -> bool {
    matches!(id, CF_BITMAP | CF_PALETTE)
}

/// Quyết định có được mượn Clipboard hay không, từ danh sách định dạng đang có trên đó.
#[must_use]
pub fn plan_clipboard_backup(formats: &[ClipboardFormat]) -> ClipboardBackupPlan {
    let keeps_a_dib = formats
        .iter()
        .any(|f| matches!(f.id, CF_DIB | CF_DIBV5) && f.bytes.is_some_and(|n| n > 0));
    let mut copy = Vec::with_capacity(formats.len());
    let mut total = 0usize;
    for (index, format) in formats.iter().enumerate() {
        let gap = |gap| ClipboardBackupPlan::Incomplete {
            format: format.id,
            gap,
        };
        if index >= MAX_BACKUP_FORMATS {
            return gap(BackupGap::TooMany);
        }
        if !is_memory_clipboard_format(format.id) {
            if rebuilt_from_dib(format.id) && keeps_a_dib {
                continue;
            }
            return gap(BackupGap::NotMemory);
        }
        let Some(bytes) = format.bytes.filter(|&n| n > 0) else {
            return gap(BackupGap::Unreadable);
        };
        total = total.saturating_add(bytes);
        if bytes > MAX_BACKUP_FORMAT_BYTES || total > MAX_BACKUP_TOTAL_BYTES {
            return gap(BackupGap::TooLarge);
        }
        copy.push(format.id);
    }
    ClipboardBackupPlan::Complete { copy }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HTML: u32 = 0xC0A1;
    const CF_ENHMETAFILE: u32 = 14;

    fn seen(id: u32, bytes: usize) -> ClipboardFormat {
        ClipboardFormat {
            id,
            bytes: Some(bytes),
        }
    }
    fn opaque(id: u32) -> ClipboardFormat {
        ClipboardFormat { id, bytes: None }
    }
    fn gap_of(formats: &[ClipboardFormat]) -> Option<(u32, BackupGap)> {
        match plan_clipboard_backup(formats) {
            ClipboardBackupPlan::Incomplete { format, gap } => Some((format, gap)),
            ClipboardBackupPlan::Complete { .. } => None,
        }
    }

    #[test]
    fn copied_text_with_its_companion_formats_is_kept_whole() {
        let formats = [
            seen(13, 40),
            seen(16, 4),
            seen(1, 20),
            seen(7, 20),
            seen(HTML, 900),
        ];
        assert_eq!(
            plan_clipboard_backup(&formats),
            ClipboardBackupPlan::Complete {
                copy: vec![13, 16, 1, 7, HTML]
            }
        );
        assert_eq!(
            plan_clipboard_backup(&[]),
            ClipboardBackupPlan::Complete { copy: vec![] }
        );
    }

    #[test]
    fn copied_image_is_kept_through_its_dib_because_windows_rebuilds_the_bitmap() {
        let formats = [
            seen(CF_DIB, 1_000_000),
            opaque(CF_BITMAP),
            seen(CF_DIBV5, 1_000_100),
        ];
        assert_eq!(
            plan_clipboard_backup(&formats),
            ClipboardBackupPlan::Complete {
                copy: vec![CF_DIB, CF_DIBV5]
            }
        );
        // Không có DIB nào giữ được thì ảnh GDI sẽ mất: không mượn Clipboard.
        assert_eq!(
            gap_of(&[opaque(CF_BITMAP)]),
            Some((CF_BITMAP, BackupGap::NotMemory))
        );
    }

    /// Rà soát 02/01/2027: định dạng không chép được từng bị lặng lẽ bỏ qua rồi Clipboard vẫn bị
    /// ghi đè, nên ảnh vector, dữ liệu riêng của app và nội dung quá 4 MB của người dùng bị mất.
    #[test]
    fn anything_that_cannot_be_kept_forbids_borrowing_the_clipboard() {
        assert_eq!(
            gap_of(&[seen(13, 40), opaque(CF_ENHMETAFILE)]),
            Some((CF_ENHMETAFILE, BackupGap::NotMemory))
        );
        for private in [0x80, 0x200, 0x2FF, 0x300] {
            assert_eq!(
                gap_of(&[seen(private, 64)]),
                Some((private, BackupGap::NotMemory)),
                "{private:#x}"
            );
        }
        // App chủ không dựng được dữ liệu đã hứa (dựng trễ), hoặc khối nhớ rỗng.
        assert_eq!(gap_of(&[opaque(HTML)]), Some((HTML, BackupGap::Unreadable)));
        assert_eq!(gap_of(&[seen(13, 0)]), Some((13, BackupGap::Unreadable)));
        assert_eq!(
            gap_of(&[seen(13, MAX_BACKUP_FORMAT_BYTES + 1)]),
            Some((13, BackupGap::TooLarge))
        );
        assert_eq!(gap_of(&[seen(13, MAX_BACKUP_FORMAT_BYTES)]), None);
        let three_big = [
            seen(13, 3 << 20),
            seen(HTML, 3 << 20),
            seen(HTML + 1, 3 << 20),
        ];
        assert_eq!(gap_of(&three_big), Some((HTML + 1, BackupGap::TooLarge)));
        let many: Vec<_> = (0..=MAX_BACKUP_FORMATS as u32)
            .map(|i| seen(0xC000 + i, 8))
            .collect();
        assert_eq!(
            gap_of(&many),
            Some((0xC000 + MAX_BACKUP_FORMATS as u32, BackupGap::TooMany))
        );
        assert_eq!(gap_of(&many[..MAX_BACKUP_FORMATS]), None);
    }
}
