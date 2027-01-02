// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Đồng bộ ngầm từ điển mở rộng `envi.dict` cho Windows (tách từ `updater.rs` để giữ tệp gọn).

/// Nạp từ điển mở rộng từ đĩa: ưu tiên bản mới nhất trong `%APPDATA%\EV\envi.dict`, rồi tới bản cũ nằm
/// cạnh `EnVi.exe`. Dùng chung cho lúc mở app và lúc nạp lại cấu hình (từng chép hai lần trong window.rs).
fn load_sidecar_dict_from_disk() {
    for candidate in [
        win_config_path().and_then(|p| p.parent().map(|d| d.join("envi.dict"))),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("envi.dict"))),
    ]
    .into_iter()
    .flatten()
    {
        // Từ chối symlink và tệp quá 8 MB trước khi đọc vào RAM.
        if std::fs::symlink_metadata(&candidate)
            .is_ok_and(|m| m.file_type().is_file() && m.len() <= 8 * 1024 * 1024)
        {
            if let Ok(bytes) = std::fs::read(&candidate) {
                if core_ime::load_sidecar_dict_bytes(&bytes) {
                    break;
                }
            }
        }
    }
}

/// Tự tải & đồng bộ ngầm từ điển mở rộng `envi.dict` (182k+ từ, ~284 KB) theo SHA-256 trong `SHA256SUMS.txt`:
/// - Nếu bản trên đĩa đã khớp SHA-256 của bản phát hành hiện tại → 0 byte tải thừa.
/// - Nếu thiếu file hoặc tác giả vừa nâng cấp data ngôn ngữ mới → tải bản mới, xác thực Ed25519 + SHA-256 và nạp nóng ngay.
fn ensure_sidecar_dict() -> bool {
    let target_dir = win_config_path().and_then(|p| p.parent().map(std::path::Path::to_path_buf));
    let Some(dir) = target_dir else {
        return false;
    };
    let dict_path = dir.join("envi.dict");
    let tag = format!("v{}", env!("CARGO_PKG_VERSION"));
    let base = format!("/npst6/EnVi/releases/download/{tag}");
    let (Ok(sums), Ok(sig)) = (
        winhttp_get_bytes("github.com", &format!("{base}/SHA256SUMS.txt"), 64 * 1024),
        winhttp_get_bytes("github.com", &format!("{base}/SHA256SUMS.sig"), 4 * 1024),
    ) else {
        return false;
    };
    if let Ok(local_bytes) = std::fs::read(&dict_path) {
        let local_sha = envi_runtime::sha256_hex(&local_bytes);
        if envi_runtime::verify_update_trusted(&tag, &sums, &sig, "envi.dict", &local_sha) {
            return true;
        }
    }
    let Ok(dict_bytes) =
        winhttp_get_bytes("github.com", &format!("{base}/envi.dict"), 8 * 1024 * 1024)
    else {
        return false;
    };
    let sha_hex = envi_runtime::sha256_hex(&dict_bytes);
    if !envi_runtime::verify_update_trusted(&tag, &sums, &sig, "envi.dict", &sha_hex) {
        return false;
    }
    if core_ime::load_sidecar_dict_bytes(&dict_bytes) {
        let _ = std::fs::create_dir_all(&dir);
        let tmp = dir.join(format!(".envi.dict.{}.tmp", std::process::id()));
        if std::fs::write(&tmp, &dict_bytes).is_ok() {
            let _ = std::fs::rename(&tmp, &dict_path);
        }
        return true;
    }
    false
}
