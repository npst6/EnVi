// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Quyết định thuần của tầng khay Windows, tách khỏi lời gọi Win32 để kiểm được trên mọi máy:
//! có được mượn Clipboard để dán chữ sang máy từ xa không, kết luận của một lần kiểm cập nhật,
//! và cách ghi nhật ký sự kiện.

use std::path::Path;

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

/// Kết luận của một lần kiểm cập nhật.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateVerdict {
    /// Bản đang chạy là mới nhất.
    UpToDate,
    /// Có bản mới và đã thấy đủ tệp băm + chữ ký: được mời cập nhật.
    Ready,
    /// Có bản mới nhưng chưa lấy được tệp băm / chữ ký hợp lệ: KHÔNG được báo "đang ở bản mới nhất".
    NewerButUnverified,
}

/// `lists_installer`: `SHA256SUMS.txt` có ghi bộ cài không; `signature_len`: số byte của chữ ký.
/// `None` là tải tệp đó thất bại.
#[must_use]
pub const fn update_verdict(
    is_newer: bool,
    lists_installer: Option<bool>,
    signature_len: Option<usize>,
) -> UpdateVerdict {
    if !is_newer {
        UpdateVerdict::UpToDate
    } else if matches!(lists_installer, Some(true)) && matches!(signature_len, Some(64)) {
        UpdateVerdict::Ready
    } else {
        UpdateVerdict::NewerButUnverified
    }
}

/// Trần của tệp nhật ký sự kiện (`update.log`).
pub const EVENT_LOG_CAP_BYTES: u64 = 64 * 1024;

/// Thêm một dòng vào cuối nhật ký. Tệp sắp vượt `cap_bytes` thì bỏ nửa cũ, giữ nửa mới (cắt ở đầu dòng).
pub fn append_log_line(path: &Path, line: &str, cap_bytes: u64) -> std::io::Result<()> {
    use std::io::Write;
    let entry = format!("{line}\n");
    let current = std::fs::metadata(path).map_or(0, |m| m.len());
    if current.saturating_add(entry.len() as u64) <= cap_bytes {
        return std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?
            .write_all(entry.as_bytes());
    }
    let old = std::fs::read(path).unwrap_or_default();
    let budget = usize::try_from(cap_bytes / 2).unwrap_or(usize::MAX);
    let tail = &old[old.len().saturating_sub(budget)..];
    // Bỏ phần dòng bị cắt dở ở đầu, để tệp luôn bắt đầu ở đầu một dòng (và đầu một ký tự UTF-8).
    let whole_lines = tail
        .iter()
        .position(|&b| b == b'\n')
        .map_or(&[][..], |end| &tail[end + 1..]);
    let mut kept = whole_lines.to_vec();
    kept.extend_from_slice(entry.as_bytes());
    std::fs::write(path, kept)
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
    /// Rà soát 02/01/2027: có thẻ mới hơn nhưng tải SHA256SUMS thất bại thì từng báo "Đang ở bản mới nhất".
    #[test]
    fn a_newer_release_whose_signature_files_failed_is_never_reported_as_up_to_date() {
        assert_eq!(update_verdict(false, None, None), UpdateVerdict::UpToDate);
        assert_eq!(
            update_verdict(true, Some(true), Some(64)),
            UpdateVerdict::Ready
        );
        for (sums, sig) in [
            (None, None),
            (None, Some(64)),
            (Some(true), None),
            // Bản đang tải lên dở: chưa ghi bộ cài, hoặc chữ ký sai cỡ.
            (Some(false), Some(64)),
            (Some(true), Some(63)),
        ] {
            assert_eq!(
                update_verdict(true, sums, sig),
                UpdateVerdict::NewerButUnverified,
                "{sums:?} {sig:?}"
            );
        }
    }

    fn scratch_log(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("envi-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        dir.join("update.log")
    }

    /// Rà soát 02/01/2027: mỗi lần ghi từng đè cả tệp, nên lỗi cài đặt bị dòng "đang ở bản mới nhất" xóa mất.
    #[test]
    fn event_log_keeps_earlier_lines_and_stays_under_its_cap() {
        let path = scratch_log("log-append");
        assert!(append_log_line(&path, "LỖI cập nhật v9.9.9: chữ ký không hợp lệ", 4096).is_ok());
        assert!(append_log_line(&path, "đang ở bản mới nhất", 4096).is_ok());
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(
            text,
            "LỖI cập nhật v9.9.9: chữ ký không hợp lệ\nđang ở bản mới nhất\n"
        );

        const CAP: u64 = 1024;
        for i in 0..200 {
            assert!(append_log_line(&path, &format!("dòng số {i:03} của nhật ký"), CAP).is_ok());
        }
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(text.len() as u64 <= CAP, "{}", text.len());
        assert!(text.ends_with("dòng số 199 của nhật ký\n"));
        assert!(!text.contains("dòng số 000"));
        // Cắt ở ranh giới dòng: không để lại nửa dòng hay nửa ký tự UTF-8 ở đầu tệp.
        assert!(text
            .lines()
            .all(|l| l.starts_with("dòng số ") && l.ends_with(" của nhật ký")));
        assert!(text.lines().count() > 10);
        if let Some(dir) = path.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
