// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]

use adapter_linux::{
    detect_display_server, LinuxDirective, LinuxDisplayServer, LinuxImeFrontend, LinuxKeyEvent,
    LinuxSession, XKB_KEY_SPACE,
};
use ime_protocol::{KeyModifiers, LayoutConfig};

#[test]
fn linux_ibus_wayland_composes_and_respects_password_purpose() {
    let mut session = LinuxSession::new(
        LayoutConfig::default(),
        LinuxImeFrontend::IBus,
        LinuxDisplayServer::Wayland,
    );
    let _ = session.on_focus_in("org.gnome.TextEditor", false, false);

    let mut last = LinuxDirective::ForwardKeyEvent;
    for (i, ch) in "dduwowngf".chars().enumerate() {
        last = session.process_key(&LinuxKeyEvent {
            keysym: ch as u32,
            keycode: 0,
            unicode_char: Some(ch),
            modifiers: KeyModifiers::default(),
            is_release: false,
            timestamp_ms: (i as u64 + 1) * 10,
            rtt_ms: 3,
        });
    }
    assert!(matches!(
        last,
        LinuxDirective::UpdatePreedit { ref text, visible: true, .. } if text == "đường"
    ));

    // Key-release is always forwarded
    let rel = session.process_key(&LinuxKeyEvent {
        keysym: 'f' as u32,
        keycode: 0,
        unicode_char: Some('f'),
        modifiers: KeyModifiers::default(),
        is_release: true,
        timestamp_ms: 100,
        rtt_ms: 1,
    });
    assert_eq!(rel, LinuxDirective::ForwardKeyEvent);

    // Space commits cleanly
    let commit = session.process_key(&LinuxKeyEvent {
        keysym: XKB_KEY_SPACE,
        keycode: 65,
        unicode_char: Some(' '),
        modifiers: KeyModifiers::default(),
        is_release: false,
        timestamp_ms: 110,
        rtt_ms: 3,
    });
    assert!(matches!(
        commit,
        LinuxDirective::CommitText { ref text, .. } if text == "đường "
    ));

    // Password input purpose -> PassThrough
    let _ = session.on_focus_in("org.mozilla.firefox", true, false);
    let pw = session.process_key(&LinuxKeyEvent {
        keysym: 'a' as u32,
        keycode: 38,
        unicode_char: Some('a'),
        modifiers: KeyModifiers::default(),
        is_release: false,
        timestamp_ms: 120,
        rtt_ms: 2,
    });
    assert_eq!(pw, LinuxDirective::ForwardKeyEvent);

    // Remote Desktop client (RustDesk / Remmina / Chrome Remote Desktop) -> auto PassThrough (anti-conflict)
    for remote_app in [
        "rustdesk",
        "org.remmina.Remmina",
        "xfreerdp",
        "chrome-remotedesktop",
    ] {
        let _ = session.on_focus_in(remote_app, false, false);
        let r = session.process_key(&LinuxKeyEvent {
            keysym: 'a' as u32,
            keycode: 38,
            unicode_char: Some('a'),
            modifiers: KeyModifiers::default(),
            is_release: false,
            timestamp_ms: 130,
            rtt_ms: 2,
        });
        assert_eq!(
            r,
            LinuxDirective::ForwardKeyEvent,
            "Linux remote client `{remote_app}` must auto-yield to prevent 2-IME conflict"
        );
    }
}

/// Kiểm thử hồi quy: mở từ cũ đứng trước con trỏ để sửa dấu trên Linux, và bỏ qua ở ô mật khẩu.
#[test]
fn linux_recall_word_edits_middle_and_skips_passwords() {
    let mut session = LinuxSession::new(
        LayoutConfig::default(),
        LinuxImeFrontend::IBus,
        LinuxDisplayServer::Wayland,
    );
    let _ = session.on_focus_in("org.gnome.TextEditor", false, false);
    assert!(session.recall_word("chao"));
    let toned = session.process_key(&LinuxKeyEvent {
        keysym: 'f' as u32,
        keycode: 0,
        unicode_char: Some('f'),
        modifiers: KeyModifiers::default(),
        is_release: false,
        timestamp_ms: 10,
        rtt_ms: 1,
    });
    assert!(matches!(
        toned,
        LinuxDirective::UpdatePreedit { ref text, .. } if text == "chào"
    ));

    // Ô mật khẩu: tuyệt đối không mở từ cũ.
    let _ = session.on_focus_in("org.mozilla.firefox", true, false);
    assert!(!session.recall_word("secret"));
}

/// Kiểm thử phủ sâu `adapter-linux/src/lib.rs`: mọi phím XKB (Enter/KP_Enter/Tab/Escape/BackSpace/Arrows),
/// `on_focus_out`, `SafeCommit` trên remote, và getters.
#[test]
fn linux_session_exhaustive_xkb_keys_conflict_and_safe_commit() {
    use ime_protocol::{RemoteCommitPolicy, ResetReason};
    let mut session = LinuxSession::new(
        LayoutConfig {
            remote_policy: RemoteCommitPolicy::LocalSafeCommit,
            ..LayoutConfig::default()
        },
        LinuxImeFrontend::IBus,
        LinuxDisplayServer::Wayland,
    );
    assert_eq!(session.frontend(), LinuxImeFrontend::IBus);
    assert_eq!(session.display_server(), LinuxDisplayServer::Wayland);
    let _ = session.on_focus_in("gedit", false, false);
    let _ = session.process_key(&LinuxKeyEvent {
        keysym: 'a' as u32,
        keycode: 38,
        unicode_char: Some('a'),
        modifiers: KeyModifiers::default(),
        is_release: false,
        timestamp_ms: 10,
        rtt_ms: 1,
    });
    assert_eq!(session.on_focus_out().as_deref(), Some("a"));
    assert_eq!(session.on_focus_out(), None);

    // Phím đặc biệt khi chưa gõ gì thì đi thẳng; khi đang gõ dở "a" thì Enter/KP_Enter/Tab chốt chữ,
    // Backspace xóa trong vùng gõ, Escape và phím di chuyển bỏ vùng gõ (kết thúc từ).
    // Rà soát 02/01/2027: vòng lặp cũ bỏ hết kết quả, nên không ai thấy KP_Enter làm mất chữ đang gõ.
    let special = |keysym: u32, ts: u64| LinuxKeyEvent {
        keysym,
        keycode: 0,
        unicode_char: None,
        modifiers: KeyModifiers::default(),
        is_release: false,
        timestamp_ms: ts,
        rtt_ms: 1,
    };
    let letter_a = LinuxKeyEvent {
        unicode_char: Some('a'),
        ..special(u32::from('a'), 10)
    };
    #[derive(Debug, PartialEq)]
    enum Expect {
        Commits,
        ClearsPreedit,
        EndsWord,
        Unexpected,
    }
    for (keysym, expect) in [
        (0xff0du32, Expect::Commits),
        (0xff8d, Expect::Commits),
        (0xff09, Expect::Commits),
        (0xff08, Expect::ClearsPreedit),
        (0xff1b, Expect::EndsWord),
        (0xff50, Expect::EndsWord),
        (0xff51, Expect::EndsWord),
        (0xff52, Expect::EndsWord),
        (0xff53, Expect::EndsWord),
        (0xff54, Expect::EndsWord),
        (0xff55, Expect::EndsWord),
        (0xff56, Expect::EndsWord),
        (0xff57, Expect::EndsWord),
        (0xffff, Expect::EndsWord),
    ] {
        let epoch = session.on_focus_in("gedit", false, false);
        assert_eq!(
            session.process_key(&special(keysym, 5)),
            LinuxDirective::ForwardKeyEvent,
            "{keysym:#x} khi chưa gõ gì"
        );
        let _ = session.process_key(&letter_a);
        let got = session.process_key(&special(keysym, 20));
        let seen = match got {
            LinuxDirective::CommitText { ref text, epoch: e }
                if text == "a" && e.focus_epoch == epoch =>
            {
                Expect::Commits
            }
            LinuxDirective::UpdatePreedit {
                ref text,
                visible: false,
                ..
            } if text.is_empty() => Expect::ClearsPreedit,
            LinuxDirective::HidePreedit {
                reason: ResetReason::WordBoundary,
                epoch: e,
            } if e.focus_epoch == epoch => Expect::EndsWord,
            _ => Expect::Unexpected,
        };
        assert_eq!(seen, expect, "{keysym:#x} khi đang gõ dở: {got:?}");
    }

    // Remote SafeCommit
    let _ = session.on_focus_in("rustdesk", false, true);
    let first = session.process_key(&LinuxKeyEvent {
        keysym: 'c' as u32,
        keycode: 0,
        unicode_char: Some('c'),
        modifiers: KeyModifiers::default(),
        is_release: false,
        timestamp_ms: 200,
        rtt_ms: 2,
    });
    assert_eq!(
        first,
        LinuxDirective::ConsumedNoOp,
        "phiên từ xa kiểu SafeCommit giữ chữ lại, chưa gửi gì"
    );
    let sp = session.process_key(&LinuxKeyEvent {
        keysym: XKB_KEY_SPACE,
        keycode: 65,
        unicode_char: Some(' '),
        modifiers: KeyModifiers::default(),
        is_release: false,
        timestamp_ms: 210,
        rtt_ms: 2,
    });
    assert!(matches!(sp, LinuxDirective::CommitText { ref text, .. } if text == "c "));
}

/// Hồi quy 26/12/2026 (gõ thật qua IBus): gõ `toan `, xóa lùi dấu cách rồi bấm `s` thì mất cả chữ
/// `toan`. Ứng dụng gọi `reset` sau Backspace nên kỷ nguyên tiêu điểm đổi; bộ lõi chỉ nhận ra ở phím
/// kế tiếp và xóa luôn từ vừa mở lại, trong khi chữ trên màn hình đã bị xóa.
#[test]
fn linux_recall_right_after_reset_keeps_the_word() {
    let mut session = LinuxSession::new(
        LayoutConfig::default(),
        LinuxImeFrontend::IBus,
        LinuxDisplayServer::Wayland,
    );
    let key = |ch: char, ts: u64| LinuxKeyEvent {
        keysym: u32::from(ch),
        keycode: 0,
        unicode_char: Some(ch),
        modifiers: KeyModifiers::default(),
        is_release: false,
        timestamp_ms: ts,
        rtt_ms: 1,
    };
    let _ = session.on_focus_in("org.gnome.TextEditor", false, false);
    let _ = session.process_key(&key('a', 10));
    let _ = session.on_focus_out();
    assert!(session.recall_word("toan"));
    let toned = session.process_key(&key('s', 20));
    assert!(
        matches!(toned, LinuxDirective::UpdatePreedit { ref text, .. } if text == "toán"),
        "{toned:?}"
    );
}

/// Rà soát 02/01/2027: bộ lõi luôn tự khai "IBus trên Wayland" dù chạy dưới fcitx5 hay X11.
#[test]
fn linux_host_is_detected_not_hard_coded() {
    use LinuxDisplayServer::{Wayland, X11};
    assert_eq!(detect_display_server(Some("wayland-0"), None), Wayland);
    assert_eq!(detect_display_server(Some(""), Some("x11")), X11);
    assert_eq!(detect_display_server(None, Some("wayland")), Wayland);
    assert_eq!(detect_display_server(None, Some("tty")), X11);
    assert_eq!(detect_display_server(None, None), X11);

    let args = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        LinuxImeFrontend::from_daemon_args(&args(&["ev-ime-daemon"])),
        LinuxImeFrontend::IBus
    );
    assert_eq!(
        LinuxImeFrontend::from_daemon_args(&args(&["ev-ime-daemon", "--frontend=fcitx5"])),
        LinuxImeFrontend::Fcitx5
    );
    assert_eq!(
        LinuxImeFrontend::from_daemon_args(&args(&["ev-ime-daemon", "--frontend=la"])),
        LinuxImeFrontend::IBus
    );
}
