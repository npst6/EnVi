// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! `ev-ime-daemon`: Tiến trình nền giao thức dòng offline cho cầu nối IBus / fcitx5 trên Linux.
//!
//! Giao thức (`stdin -> stdout`, mỗi dòng một lệnh):
//! - `FOCUS <app_id> <is_password:0|1> <is_remote:0|1>` -> `EPOCH|<n>`
//! - `CHAR <single_utf8_char>` -> `PREEDIT|<text>` | `COMMIT|<text>` | `PASS` | `NOOP` | `HIDE`
//! - `SPACE` / `BACKSPACE` / `RESET` / `QUIT`
//! - Lệnh có thể mang mã yêu cầu ở đầu: `#<số> <lệnh>` -> `#<số> <trả lời>` (không bắt buộc).
//! - Tham số dòng lệnh `--frontend=fcitx5` cho biết khung bộ gõ đang gọi (mặc định IBus).

use std::collections::BTreeMap;
use std::io::{self, BufRead, Read, Write};

use adapter_linux::{
    detect_display_server, LinuxDirective, LinuxDisplayServer, LinuxImeFrontend, LinuxKeyEvent,
    LinuxSession, XKB_KEY_BACKSPACE, XKB_KEY_ESCAPE, XKB_KEY_SPACE,
};
use envi_runtime::{load_config_with_backup, load_linux_secret_key, unseal_linux_private};
use ime_protocol::{KeyModifiers, LayoutConfig};

struct LoadedLinuxConfig {
    cfg: LayoutConfig,
    enabled: bool,
    macro_in_english: bool,
    macros: BTreeMap<String, String>,
    bypass_apps: Vec<String>,
    never_accent_words: Vec<String>,
}

/// Mã hóa chuỗi IPC 1 dòng để gõ tắt nhiều dòng (`\n`, `\r`, `\`) không làm lệch ống dẫn.
fn escape_ipc_text(text: &str) -> String {
    if !text.contains(['\\', '\n', '\r']) {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len() + 8);
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn load_linux_sidecar_dict() {
    let sidecar_paths = [
        std::env::var("HOME")
            .ok()
            .map(|h| std::path::PathBuf::from(h).join(".config/ev/envi.dict")),
        Some(std::path::PathBuf::from("/usr/share/envi/envi.dict")),
    ];
    for candidate in sidecar_paths.into_iter().flatten() {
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

/// Nạp cấu hình `~/.config/ev/config.json` không phụ thuộc ngoài qua `envi_runtime`
/// (tự phục hồi `.json.bak`, giải mã khối `sealed` bằng `~/.local/share/ev/secret.key`
/// và giải mã đầy đủ `\uXXXX` theo RFC-8259).
fn load_linux_config() -> LoadedLinuxConfig {
    match std::env::var("HOME") {
        Ok(home) => load_linux_config_from(std::path::Path::new(&home)),
        Err(_) => {
            let cfg = core_ime::HardwareTuning::detect().apply_to_config(LayoutConfig::default());
            LoadedLinuxConfig {
                cfg,
                enabled: true,
                macro_in_english: false,
                macros: BTreeMap::new(),
                bypass_apps: Vec::new(),
                never_accent_words: Vec::new(),
            }
        }
    }
}

/// Nạp cấu hình Linux ứng với thư mục `home` chỉ định (tách riêng để kiểm thử độc lập).
fn load_linux_config_from(home: &std::path::Path) -> LoadedLinuxConfig {
    let mut cfg = core_ime::HardwareTuning::detect().apply_to_config(LayoutConfig::default());
    let rt = load_config_with_backup(&home.join(".config").join("ev").join("config.json"));
    rt.apply_engine_settings(&mut cfg);
    // Ưu tiên giải mã `sealed` (định dạng `v1:...` trên Linux); cấu hình cũ bản rõ vẫn hoạt động.
    let (macros, bypass_apps) = if !rt.sealed.is_empty() {
        load_linux_secret_key(home)
            .and_then(|key| unseal_linux_private(&key, &rt.sealed))
            .unwrap_or((rt.macros, rt.bypass_apps))
    } else {
        (rt.macros, rt.bypass_apps)
    };
    LoadedLinuxConfig {
        cfg,
        enabled: rt.vietnamese_enabled,
        macro_in_english: rt.macro_in_english && rt.macro_enabled,
        macros: if rt.macro_enabled {
            macros
        } else {
            BTreeMap::new()
        },
        bypass_apps,
        never_accent_words: rt.never_accent_words,
    }
}

fn apply_linux_macros(session: &mut LinuxSession, macros: &BTreeMap<String, String>) {
    let dict = session.engine_mut().dictionary_mut();
    dict.clear();
    for (k, v) in macros {
        let _ = dict.insert(k.clone(), v.clone());
    }
}

#[cfg(test)]
fn verify_update_files(
    public_key: &[u8; 32],
    tag: &str,
    sums_path: &str,
    sig_path: &str,
    asset: &str,
    actual_sha: &str,
) -> bool {
    let (Ok(sums), Ok(sig)) = (std::fs::read(sums_path), std::fs::read(sig_path)) else {
        return false;
    };
    envi_runtime::verify_update(public_key, tag, &sums, &sig, asset, actual_sha)
}

fn verify_update_trusted_files(
    tag: &str,
    sums_path: &str,
    sig_path: &str,
    asset: &str,
    actual_sha: &str,
) -> bool {
    let (Ok(sums), Ok(sig)) = (std::fs::read(sums_path), std::fs::read(sig_path)) else {
        return false;
    };
    envi_runtime::verify_update_trusted(tag, &sums, &sig, asset, actual_sha)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--verify-update") {
        let ok = matches!(
            args.as_slice(),
            [_, _, tag, sums, sig, asset, sha]
                if verify_update_trusted_files(tag, sums, sig, asset, sha)
        );
        std::process::exit(if ok { 0 } else { 1 });
    }
    if matches!(
        args.get(1).map(String::as_str),
        Some("--convert-text" | "--convert-rtf")
    ) {
        let is_rtf = args.get(1).map(String::as_str) == Some("--convert-rtf");
        let mode: u8 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut buf = Vec::new();
        let ok = io::stdin()
            .take(4 * 1024 * 1024)
            .read_to_end(&mut buf)
            .is_ok();
        if !ok {
            std::process::exit(1);
        }
        let input = String::from_utf8_lossy(&buf);
        let converted = if is_rtf {
            core_ime::convert_rtf_charset(&input, mode)
        } else {
            core_ime::transform_vietnamese_text(&input, mode)
        };
        let mut out = io::stdout().lock();
        let wrote = out.write_all(converted.as_bytes()).is_ok() && out.flush().is_ok();
        std::process::exit(if wrote { 0 } else { 1 });
    }
    let loaded = load_linux_config();
    load_linux_sidecar_dict();
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let host = (
        LinuxImeFrontend::from_daemon_args(&args),
        detect_display_server(
            std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
            std::env::var("XDG_SESSION_TYPE").ok().as_deref(),
        ),
    );
    run_ipc_loop(&mut reader, &mut out, loaded, host);
}

/// Vòng lặp giao thức dòng IPC của `ev-ime-daemon` (tách riêng để kiểm thử đơn vị phủ kín mọi lệnh).
/// Số chữ số tối đa của một mã yêu cầu (vừa một số `u64`).
const MAX_REQUEST_TAG_DIGITS: usize = 20;

/// Tách mã yêu cầu `#<số> ` đứng đầu dòng lệnh.
///
/// Quyết định 02/01/2027: cầu nối chờ có hạn; câu trả lời đến muộn nằm lại trong ống và bị đọc
/// nhầm cho lệnh sau, lệch từ đó trở đi. Gửi lại đúng mã thì cầu nối bỏ được câu trả lời cũ.
/// Dòng không có mã (cầu nối cũ, phần bổ trợ fcitx5) giữ nguyên cách trả lời cũ.
fn split_request_tag(line: &str) -> (Option<&str>, &str) {
    let tagged = line.strip_prefix('#').and_then(|rest| rest.split_once(' '));
    match tagged {
        Some((id, command))
            if !id.is_empty()
                && id.len() <= MAX_REQUEST_TAG_DIGITS
                && id.bytes().all(|b| b.is_ascii_digit()) =>
        {
            (Some(id), command.trim_start())
        }
        _ => (None, line),
    }
}

/// Ghi một dòng trả lời (kèm mã yêu cầu nếu lệnh có mã) rồi đẩy ngay ra ống.
fn send_reply<W: Write>(out: &mut W, tag: Option<&str>, body: &str) {
    let _ = match tag {
        Some(id) => writeln!(out, "#{id} {body}"),
        None => writeln!(out, "{body}"),
    };
    let _ = out.flush();
}

fn run_ipc_loop<R: BufRead, W: Write>(
    reader: &mut R,
    out: &mut W,
    loaded: LoadedLinuxConfig,
    host: (LinuxImeFrontend, LinuxDisplayServer),
) {
    let mut vietnamese_enabled = loaded.enabled;
    let mut macro_in_english = loaded.macro_in_english;
    let mut bypass_apps = loaded.bypass_apps;
    let mut active_app_bypassed = false;
    let mut last_focus: Option<(String, bool, bool)> = None;
    let mut last_tz_offset: Option<i32> = None;
    let mut init_cfg = loaded.cfg;
    init_cfg.macros_only = !vietnamese_enabled && macro_in_english;
    let mut session = LinuxSession::new(init_cfg, host.0, host.1);
    session
        .engine_mut()
        .set_never_accent_words(&loaded.never_accent_words);
    apply_linux_macros(&mut session, &loaded.macros);
    let mut ts = 1u64;
    const MAX_IPC_LINE_BYTES: u64 = 16_384;
    let mut line = String::new();

    loop {
        line.clear();
        let Ok(n) = io::Read::by_ref(reader)
            .take(MAX_IPC_LINE_BYTES)
            .read_line(&mut line)
        else {
            break;
        };
        if n == 0 {
            break;
        }
        let (tag, trimmed) = split_request_tag(line.trim());
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "QUIT" {
            break;
        }
        if trimmed == "RELOAD" {
            let mut reloaded = load_linux_config();
            load_linux_sidecar_dict();
            vietnamese_enabled = reloaded.enabled;
            macro_in_english = reloaded.macro_in_english;
            bypass_apps = reloaded.bypass_apps;
            reloaded.cfg.macros_only = !vietnamese_enabled && macro_in_english;
            session = LinuxSession::new(reloaded.cfg, host.0, host.1);
            session
                .engine_mut()
                .set_never_accent_words(&reloaded.never_accent_words);
            apply_linux_macros(&mut session, &reloaded.macros);
            if let Some(secs) = last_tz_offset {
                session
                    .engine_mut()
                    .dictionary_mut()
                    .set_tz_offset_secs(secs);
            }
            if let Some((ref app, pw, remote)) = last_focus {
                active_app_bypassed = envi_runtime::is_auto_bypass_game(app)
                    || bypass_apps.iter().any(|b| b.eq_ignore_ascii_case(app));
                let _ = session.on_focus_in(app, pw, remote);
            }
            send_reply(out, tag, "OK");
            continue;
        }
        if trimmed == "RESET" {
            let _ = session.on_focus_out();
            send_reply(out, tag, "HIDE");
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("FOCUS ") {
            let mut parts = rest.split_whitespace();
            let app = parts.next().unwrap_or("unknown");
            let pw = parts.next().unwrap_or("0") == "1";
            let remote = parts.next().unwrap_or("0") == "1";
            last_focus = Some((app.to_owned(), pw, remote));
            active_app_bypassed = envi_runtime::is_auto_bypass_game(app)
                || bypass_apps.iter().any(|b| b.eq_ignore_ascii_case(app));
            let ep = session.on_focus_in(app, pw, remote);
            send_reply(out, tag, &format!("EPOCH|{ep}"));
            continue;
        }
        if let Some(mode_s) = trimmed.strip_prefix("MODE ") {
            vietnamese_enabled = mode_s.trim() != "0";
            let mut cfg = session.engine_mut().config().clone();
            cfg.macros_only = !vietnamese_enabled && macro_in_english;
            session.engine_mut().set_config(cfg);
            let _ = session.on_focus_out();
            send_reply(out, tag, "OK");
            continue;
        }
        if trimmed == "LEARNED" {
            // Từ vừa tự học là "không bỏ dấu": cầu nối lưu vào cấu hình để lần sau còn nhớ.
            let words = session.engine_mut().take_newly_learned_never_accent();
            if words.is_empty() {
                send_reply(out, tag, "NONE");
            } else {
                send_reply(out, tag, &format!("WORDS|{}", words.join("\t")));
            }
            continue;
        }
        if trimmed == "REVERT_RAW" {
            let directive = session.process_key(&LinuxKeyEvent {
                keysym: b'z' as u32,
                keycode: 52,
                unicode_char: Some('z'),
                modifiers: KeyModifiers {
                    ctrl: true,
                    alt: true,
                    shift: false,
                    meta: false,
                },
                is_release: false,
                timestamp_ms: ts,
                rtt_ms: 1,
            });
            match directive {
                LinuxDirective::UpdatePreedit { text, .. } => {
                    send_reply(out, tag, &format!("PREEDIT|{}", escape_ipc_text(&text)));
                }
                _ => {
                    send_reply(out, tag, "PASS");
                }
            }
            continue;
        }
        if let Some(secs_s) = trimmed.strip_prefix("TZ ") {
            if let Ok(secs) = secs_s.trim().parse::<i32>() {
                last_tz_offset = Some(secs);
                session
                    .engine_mut()
                    .dictionary_mut()
                    .set_tz_offset_secs(secs);
            }
            send_reply(out, tag, "OK");
            continue;
        }
        if let Some(word) = trimmed.strip_prefix("RECALL ") {
            if !vietnamese_enabled || active_app_bypassed || !session.recall_word(word.trim()) {
                send_reply(out, tag, "PASS");
            } else {
                send_reply(out, tag, "OK");
            }
            continue;
        }
        if (!vietnamese_enabled && !macro_in_english) || active_app_bypassed {
            send_reply(out, tag, "PASS");
            continue;
        }

        let directive = if trimmed == "SPACE" {
            session.process_key(&LinuxKeyEvent {
                keysym: XKB_KEY_SPACE,
                keycode: 65,
                unicode_char: Some(' '),
                modifiers: KeyModifiers::default(),
                is_release: false,
                timestamp_ms: ts,
                rtt_ms: 1,
            })
        } else if trimmed == "ENTER" {
            session.process_key(&LinuxKeyEvent {
                keysym: 0xff0d, // XKB_KEY_Return
                keycode: 36,
                unicode_char: None,
                modifiers: KeyModifiers::default(),
                is_release: false,
                timestamp_ms: ts,
                rtt_ms: 1,
            })
        } else if trimmed == "TAB" {
            session.process_key(&LinuxKeyEvent {
                keysym: 0xff09, // XKB_KEY_Tab
                keycode: 23,
                unicode_char: None,
                modifiers: KeyModifiers::default(),
                is_release: false,
                timestamp_ms: ts,
                rtt_ms: 1,
            })
        } else if trimmed == "ESCAPE" || trimmed == "ESC" {
            session.process_key(&LinuxKeyEvent {
                keysym: XKB_KEY_ESCAPE,
                keycode: 9,
                unicode_char: None,
                modifiers: KeyModifiers::default(),
                is_release: false,
                timestamp_ms: ts,
                rtt_ms: 1,
            })
        } else if trimmed == "BACKSPACE" {
            session.process_key(&LinuxKeyEvent {
                keysym: XKB_KEY_BACKSPACE,
                keycode: 22,
                unicode_char: None,
                modifiers: KeyModifiers::default(),
                is_release: false,
                timestamp_ms: ts,
                rtt_ms: 1,
            })
        } else if let Some(ch) = trimmed.strip_prefix("CHAR ").and_then(|s| s.chars().next()) {
            session.process_key(&LinuxKeyEvent {
                keysym: ch as u32,
                keycode: 0,
                unicode_char: Some(ch),
                modifiers: KeyModifiers::default(),
                is_release: false,
                timestamp_ms: ts,
                rtt_ms: 1,
            })
        } else {
            LinuxDirective::ForwardKeyEvent
        };
        ts = ts.saturating_add(10);

        match directive {
            LinuxDirective::UpdatePreedit { text, .. } => {
                send_reply(out, tag, &format!("PREEDIT|{}", escape_ipc_text(&text)));
            }
            LinuxDirective::CommitText { text, .. } => {
                let left = session.engine_mut().take_cursor_left();
                if left > 0 {
                    send_reply(
                        out,
                        tag,
                        &format!("COMMIT_CURSOR|{left}|{}", escape_ipc_text(&text)),
                    );
                } else {
                    send_reply(out, tag, &format!("COMMIT|{}", escape_ipc_text(&text)));
                }
            }
            LinuxDirective::HidePreedit { .. } => {
                send_reply(out, tag, "HIDE");
            }
            LinuxDirective::ConsumedNoOp => {
                send_reply(out, tag, "NOOP");
            }
            LinuxDirective::ForwardKeyEvent | LinuxDirective::YieldToApp { .. } => {
                send_reply(out, tag, "PASS");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{run_ipc_loop, split_request_tag, verify_update_files, LoadedLinuxConfig};
    use adapter_linux::{LinuxDisplayServer, LinuxImeFrontend};
    use ime_protocol::LayoutConfig;
    use std::collections::BTreeMap;

    const HOST: (LinuxImeFrontend, LinuxDisplayServer) =
        (LinuxImeFrontend::IBus, LinuxDisplayServer::Wayland);

    #[test]
    fn ipc_protocol_covers_all_commands_bypass_password_remote_and_recall() {
        let mut macros = BTreeMap::new();
        macros.insert("vn".to_owned(), "Việt Nam".to_owned());
        let loaded = LoadedLinuxConfig {
            cfg: LayoutConfig::default(),
            enabled: true,
            macro_in_english: false,
            macros,
            bypass_apps: vec!["kitty".to_owned()],
            never_accent_words: vec!["SonTung".to_owned()],
        };
        let script = "\nFOCUS gedit 0 0\nCHAR v\nCHAR n\nSPACE\nCHAR c\nCHAR a\nBACKSPACE\nENTER\nRECALL chao\nCHAR f\nSPACE\nRESET\nFOCUS kitty 0 0\nCHAR a\nFOCUS firefox 1 0\nRECALL secret\nCHAR a\nFOCUS rustdesk 0 1\nCHAR a\nUNKNOWN\nRELOAD\nQUIT\n";
        let mut reader = std::io::Cursor::new(script.as_bytes());
        let mut out = Vec::new();
        run_ipc_loop(&mut reader, &mut out, loaded, HOST);
        let text = String::from_utf8_lossy(&out);
        // Rà soát 02/01/2027: trước đây chỉ kiểm "có chữ PASS/OK ở đâu đó", nên trả lời sai chỗ vẫn
        // qua. Nay so đúng từng dòng theo từng lệnh (dòng trống đầu kịch bản không có trả lời).
        let expected = [
            "EPOCH|2",          // FOCUS gedit
            "PREEDIT|v",        // CHAR v
            "PREEDIT|vn",       // CHAR n
            "COMMIT|Việt Nam ", // SPACE: gõ tắt "vn"
            "PREEDIT|c",        // CHAR c
            "PREEDIT|ca",       // CHAR a
            "PREEDIT|c",        // BACKSPACE
            "COMMIT|c",         // ENTER
            "OK",               // RECALL chao
            "PREEDIT|chào",     // CHAR f
            "COMMIT|chào ",     // SPACE
            "HIDE",             // RESET
            "EPOCH|4",          // FOCUS kitty (ứng dụng luôn gõ tiếng Anh)
            "PASS",             // CHAR a
            "EPOCH|5",          // FOCUS firefox, ô mật khẩu
            "PASS",             // RECALL secret
            "PASS",             // CHAR a
            "EPOCH|6",          // FOCUS rustdesk, phiên từ xa
            "PASS",             // CHAR a
            "PASS",             // UNKNOWN
            "OK",               // RELOAD
        ];
        assert_eq!(text.lines().collect::<Vec<_>>(), expected);
    }

    /// Rà soát 02/01/2027: từ tự học chỉ Windows ghi xuống đĩa. Cầu nối hỏi `LEARNED` lúc rời ô để
    /// lưu vào `neverAccentWords`; mỗi từ chỉ được trả một lần.
    #[test]
    fn ipc_hands_over_newly_learned_words_exactly_once() {
        let typing = "CHAR t\nCHAR u\nCHAR n\nCHAR s\nCHAR s\nSPACE\n".repeat(3);
        let script = format!("FOCUS gedit 0 0\nLEARNED\n{typing}LEARNED\nLEARNED\nQUIT\n");
        let lines = run_script(&script, plain_config(true, false));
        assert_eq!(lines.get(1).map(String::as_str), Some("NONE"));
        let tail: Vec<&str> = lines.iter().rev().take(2).map(String::as_str).collect();
        assert_eq!(tail, ["NONE", "WORDS|tuns"]);
    }

    fn plain_config(enabled: bool, macro_in_english: bool) -> LoadedLinuxConfig {
        LoadedLinuxConfig {
            cfg: LayoutConfig::default(),
            enabled,
            macro_in_english,
            macros: BTreeMap::new(),
            bypass_apps: Vec::new(),
            never_accent_words: Vec::new(),
        }
    }

    fn run_script(script: &str, loaded: LoadedLinuxConfig) -> Vec<String> {
        let mut reader = std::io::Cursor::new(script.as_bytes());
        let mut out = Vec::new();
        run_ipc_loop(&mut reader, &mut out, loaded, HOST);
        String::from_utf8_lossy(&out)
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// Rà soát 02/01/2027: giao thức dòng không có mã yêu cầu nên câu trả lời đến muộn bị đọc nhầm
    /// thành câu trả lời của lệnh sau. Bộ lõi phải gửi lại đúng mã của từng lệnh; cầu nối cũ và
    /// phần bổ trợ fcitx5 không gửi mã thì dòng trả lời giữ nguyên dạng cũ.
    #[test]
    fn ipc_echoes_request_id_and_keeps_untagged_clients_unchanged() {
        let lines = run_script(
            "#1 TZ 25200\n#2 FOCUS gedit 0 0\n#3 CHAR a\nCHAR s\n#18446744073709551615 SPACE\n#x CHAR a\n#7 RESET\n#8 QUIT\nCHAR z\n",
            plain_config(true, false),
        );
        assert_eq!(
            lines,
            [
                "#1 OK",
                "#2 EPOCH|2",
                "#3 PREEDIT|a",
                "PREEDIT|á",
                "#18446744073709551615 COMMIT|á ",
                "PASS",
                "#7 HIDE",
            ]
        );
    }

    #[test]
    fn request_tag_is_only_a_leading_hash_and_digits() {
        assert_eq!(split_request_tag("#12 CHAR a"), (Some("12"), "CHAR a"));
        assert_eq!(split_request_tag("CHAR #"), (None, "CHAR #"));
        assert_eq!(split_request_tag("#12"), (None, "#12"));
        assert_eq!(split_request_tag("# CHAR a"), (None, "# CHAR a"));
        assert_eq!(split_request_tag("#1a CHAR a"), (None, "#1a CHAR a"));
        let long = format!("#{} RESET", "9".repeat(21));
        assert_eq!(split_request_tag(&long), (None, long.as_str()));
    }

    const TEST_KEY: [u8; 32] = [
        0x19, 0x2d, 0x14, 0xda, 0xb5, 0xd5, 0x03, 0xa0, 0x54, 0x50, 0xd5, 0x4a, 0x9d, 0xfa, 0xfc,
        0x4b, 0x10, 0x7b, 0x15, 0x49, 0x05, 0x44, 0xf0, 0xc6, 0x02, 0xf5, 0x97, 0x90, 0x23, 0x50,
        0x8f, 0xef,
    ];
    const TEST_SIG: [u8; 64] = [
        0xd2, 0xf9, 0xeb, 0x6b, 0x6f, 0x78, 0x35, 0xf2, 0x70, 0x2d, 0xad, 0x0d, 0x32, 0x43, 0x76,
        0x9b, 0x2b, 0x47, 0xd3, 0x38, 0xa3, 0xa3, 0xe0, 0xd0, 0x5d, 0xaa, 0x09, 0xd5, 0x24, 0xaf,
        0xa2, 0xe3, 0x2c, 0xa4, 0x68, 0xb3, 0x3b, 0x6a, 0xe9, 0x27, 0x7f, 0xec, 0x13, 0xc5, 0x0e,
        0x30, 0xdb, 0x68, 0xf1, 0x0a, 0x92, 0x72, 0x01, 0x34, 0x8c, 0x2a, 0x06, 0x15, 0xe3, 0x61,
        0xb6, 0x8c, 0x1f, 0x05,
    ];

    #[test]
    fn verify_update_files_accepts_signed_and_rejects_tampered() {
        let dir = std::env::temp_dir().join(format!("envi-daemon-upd-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let sums = dir.join("SHA256SUMS.txt");
        let sig = dir.join("SHA256SUMS.sig");
        let sums_body = format!(
            "{}  EnVi-Setup.exe\n{}  EnVi-macos-arm64.dmg\n",
            "a".repeat(64),
            "b".repeat(64)
        );
        let written = std::fs::write(&sums, sums_body.as_bytes()).is_ok()
            && std::fs::write(&sig, TEST_SIG).is_ok();
        assert!(written);
        let (Some(sums_s), Some(sig_s)) = (sums.to_str(), sig.to_str()) else {
            return;
        };
        assert!(verify_update_files(
            &TEST_KEY,
            "v9.9.9",
            sums_s,
            sig_s,
            "EnVi-Setup.exe",
            &"a".repeat(64),
        ));
        assert!(!verify_update_files(
            &TEST_KEY,
            "v9.9.9",
            sums_s,
            sig_s,
            "EnVi-Setup.exe",
            &"c".repeat(64),
        ));
        assert!(!verify_update_files(
            &TEST_KEY,
            "v9.9.10",
            sums_s,
            sig_s,
            "EnVi-Setup.exe",
            &"a".repeat(64),
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_linux_config_unseals_encrypted_macros_and_bypass_apps() {
        use super::load_linux_config_from;
        use envi_runtime::{linux_secret_key_path, seal_linux_private};
        use std::collections::BTreeMap;

        let home = std::env::temp_dir().join(format!("envi-daemon-sec-{}", std::process::id()));
        let cfg_dir = home.join(".config").join("ev");
        let key_path = linux_secret_key_path(&home);
        let _ = std::fs::create_dir_all(&cfg_dir);
        if let Some(parent) = key_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let key = [0x42u8; 32];
        let nonce = [0x11u8; 16];
        let mut macros = BTreeMap::new();
        macros.insert("vn".to_owned(), "Việt Nam".to_owned());
        let apps = vec!["code".to_owned()];
        let sealed = seal_linux_private(&key, &nonce, &macros, &apps);

        assert!(std::fs::write(&key_path, key).is_ok());
        let cfg_json = format!("{{\"macroEnabled\": true, \"sealed\": \"{sealed}\"}}");
        assert!(std::fs::write(cfg_dir.join("config.json"), cfg_json).is_ok());

        let loaded = load_linux_config_from(&home);
        assert_eq!(loaded.macros, macros);
        assert_eq!(loaded.bypass_apps, apps);

        // Xóa khóa: daemon vẫn nạp an toàn (danh sách rỗng, không hoảng loạn).
        let _ = std::fs::remove_file(&key_path);
        let without_key = load_linux_config_from(&home);
        assert!(without_key.macros.is_empty());
        assert!(without_key.bypass_apps.is_empty());

        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn ipc_escapes_multiline_macro_and_handles_tab_and_macro_in_english() {
        use std::collections::BTreeMap;
        use std::io::Cursor;

        let mut macros = BTreeMap::new();
        macros.insert("sig".to_owned(), "Trân trọng,\nEnVi\\Team".to_owned());
        let loaded = LoadedLinuxConfig {
            cfg: LayoutConfig::default(),
            enabled: false,
            macro_in_english: true,
            macros,
            bypass_apps: Vec::new(),
            never_accent_words: Vec::new(),
        };
        let input = "FOCUS gedit 0 0\nCHAR s\nCHAR i\nCHAR g\nSPACE\nCHAR a\nTAB\nQUIT\n";
        let mut reader = Cursor::new(input.as_bytes());
        let mut out = Vec::new();
        run_ipc_loop(&mut reader, &mut out, loaded, HOST);
        let text = String::from_utf8(out).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        assert!(
            lines.contains(&"COMMIT|Trân trọng,\\nEnVi\\\\Team "),
            "gõ tắt nhiều dòng phải escape thành 1 dòng IPC: {lines:?}"
        );
        assert!(
            lines.contains(&"COMMIT|a"),
            "phím TAB phải chốt từ qua daemon: {lines:?}"
        );
    }
}
