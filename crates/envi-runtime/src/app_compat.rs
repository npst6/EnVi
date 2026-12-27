// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

//! Hồ sơ tương thích ứng dụng thực chiến tại Việt Nam (thuần Rust, 0 `unsafe`, 0 cấp phát).
//!
//! - Tự động nhường phím (`PassThrough`) trong các tựa game phổ biến để không kẹt WASD
//!   và không xung đột với hệ thống chống gian lận (Vanguard, EAC, BattlEye).
//! - Nhận diện phần mềm kế toán/thuế/ERP Việt Nam và ứng dụng đồ họa/CAD chuyên dụng.

/// Trả về `true` nếu tiến trình / bundle ID là cửa sổ trận đấu game cần tự động nhường phím.
///
/// Cố tình KHÔNG liệt kê client sảnh chờ (như `LeagueClientUx.exe`, `RiotClientUx.exe`, `Steam.exe`)
/// để người dùng vẫn chat tiếng Việt bình thường ngoài sảnh và chỉ nhường phím khi vào trận thật.
#[must_use]
pub fn is_auto_bypass_game(process_or_bundle: &str) -> bool {
    let raw = process_or_bundle.trim();
    if raw.is_empty() {
        return false;
    }
    let name = raw
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(raw)
        .to_ascii_lowercase();
    matches!(
        name.as_str(),
        // Windows games (phổ biến tại Việt Nam)
        "league of legends.exe"
            | "valorant-win64-shipping.exe"
            | "cs2.exe"
            | "csgo.exe"
            | "dota2.exe"
            | "tslgame.exe"
            | "pubglite.exe"
            | "genshinimpact.exe"
            | "starrail.exe"
            | "zenlesszonezero.exe"
            | "wutheringwaves.exe"
            | "client-win64-shipping.exe"
            | "robloxplayerbeta.exe"
            | "minecraft.windows.exe"
            | "gta5.exe"
            | "fc24.exe"
            | "fc25.exe"
            | "fco.exe"
            | "fo4zf.exe"
            | "crossfire.exe"
            | "audition.exe"
            | "naraka.exe"
            | "eldenring.exe"
            | "b1-win64-shipping.exe"
            | "r5apex.exe"
            | "overwatch.exe"
            | "fortniteclient-win64-shipping.exe"
            // macOS game bundle IDs
            | "com.riotgames.league.gameclient"
            | "com.roblox.robloxplayer"
            | "com.valvesoftware.source2"
            | "com.blizzard.overwatch"
            | "com.mihoyo.genshinimpact"
            | "com.epicgames.fortnite"
            | "com.mojang.minecraft"
    )
}

/// Trả về `true` nếu tiến trình / bundle ID là phần mềm kế toán/thuế/ERP Việt Nam
/// hoặc ứng dụng đồ họa/CAD/bảng tính dễ nhạy cảm với thao tác xóa lùi nhanh.
#[must_use]
pub fn is_legacy_vn_or_cad_app(process_or_bundle: &str) -> bool {
    let raw = process_or_bundle.trim();
    if raw.is_empty() {
        return false;
    }
    let name = raw
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(raw)
        .to_ascii_lowercase();
    if matches!(
        name.as_str(),
        "htkk.exe"
            | "excel.exe"
            | "acad.exe"
            | "photoshop.exe"
            | "illustrator.exe"
            | "indesign.exe"
            | "afterfx.exe"
            | "blender.exe"
            | "com.adobe.photoshop"
            | "com.adobe.illustrator"
            | "com.autodesk.autocad"
            | "com.microsoft.excel"
    ) {
        return true;
    }
    name.starts_with("misa")
        || name.starts_with("sme")
        || name.starts_with("amis")
        || name.starts_with("bravo")
        || name.starts_with("fastaccounting")
        || name.starts_with("premiere")
}

#[cfg(test)]
mod tests {
    use super::{is_auto_bypass_game, is_legacy_vn_or_cad_app};

    #[test]
    fn bypasses_popular_vn_games_but_keeps_lobby_and_normal_apps_active() {
        for game in [
            "League of Legends.exe",
            "C:\\Riot Games\\VALORANT\\VALORANT-Win64-Shipping.exe",
            "cs2.exe",
            "GenshinImpact.exe",
            "RobloxPlayerBeta.exe",
            "fo4zf.exe",
            "com.riotgames.League.GameClient",
        ] {
            assert!(is_auto_bypass_game(game), "expected game bypass: {game}");
        }
        for normal in [
            "",
            "LeagueClientUx.exe",
            "Steam.exe",
            "chrome.exe",
            "notepad.exe",
            "Code.exe",
            "com.google.Chrome",
        ] {
            assert!(
                !is_auto_bypass_game(normal),
                "must not auto-bypass non-game: {normal}"
            );
        }
    }

    #[test]
    fn recognizes_vietnamese_accounting_and_cad_apps() {
        for app in [
            "HTKK.exe",
            "MISASME.exe",
            "Bravo8R2.exe",
            "EXCEL.EXE",
            "acad.exe",
            "Photoshop.exe",
            "com.adobe.Photoshop",
        ] {
            assert!(is_legacy_vn_or_cad_app(app), "expected compat app: {app}");
        }
        assert!(!is_legacy_vn_or_cad_app("notepad.exe"));
        assert!(!is_legacy_vn_or_cad_app(""));
    }
}
