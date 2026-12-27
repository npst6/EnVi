// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

//! Nội dung từng trang dưới dạng dữ liệu: thêm một cài đặt là thêm một dòng ở đây.
//! Chữ lấy nguyên từ `PreferencesWindow.swift`, chỉ đổi tên phím và tên hệ điều hành.

use envi_runtime::EnViRuntimeConfig;

use super::macro_file::one_line;
use super::model::{Action, Choice, Field, Item, Page, Toggle, MAX_LISTED};
use super::text::{text, Lang, Text};

/// Mọi thứ cửa sổ cần để hiện một trang.
#[derive(Debug, Clone, Default)]
pub struct View {
    pub cfg: EnViRuntimeConfig,
    /// EnVi đang chạy bằng quyền quản trị.
    pub elevated: bool,
    pub selected_macro: Option<usize>,
    /// Tên hiển thị, cùng thứ tự với `cfg.bypass_apps`.
    pub app_names: Vec<String>,
    /// App đang mở mà chưa có trong danh sách.
    pub running: Vec<String>,
    pub picked: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Control {
    Switch(Toggle),
    Segment(Choice),
    Dropdown(Choice),
    Buttons(&'static [Action]),
    Value(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    Setting {
        title: &'static str,
        sub: Option<&'static str>,
        control: Control,
    },
    Macro {
        item: Item,
        key: String,
        value: String,
        selected: bool,
    },
    App {
        index: usize,
        name: String,
    },
    Host {
        index: usize,
        name: String,
    },
    Hint(String),
    /// Hàng nhập mới: ô chữ rồi tới nút.
    Fields(&'static [Field], Action),
    Picker(Choice, Action),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Hero {
        title: &'static str,
        sub: &'static str,
        toggle: Toggle,
    },
    Note(&'static str),
    Group {
        title: Option<&'static str>,
        actions: &'static [Action],
        lines: Vec<Line>,
    },
    /// Hai cột đối xứng cạnh nhau để hiển thị gọn mọi cài đặt chính không cần cuộn.
    Columns {
        left: Vec<Block>,
        right: Vec<Block>,
    },
    About {
        version: String,
        privacy: &'static str,
    },
}

fn setting(lang: Lang, title: Text, sub: Option<Text>, control: Control) -> Line {
    Line::Setting {
        title: title.get(lang),
        sub: sub.map(|s| s.get(lang)),
        control,
    }
}

fn group(title: Option<&'static str>, lines: Vec<Line>) -> Block {
    Block::Group {
        title,
        actions: &[],
        lines,
    }
}

pub fn build(page: Page, view: &View, lang: Lang) -> Vec<Block> {
    match page {
        Page::Typing => typing(lang),
        Page::Macros => macros(view, lang),
        Page::Apps => apps(view, lang),
        Page::System => system(view, lang),
        Page::About => about(lang),
    }
}

fn typing(lang: Lang) -> Vec<Block> {
    let row = |title, control| setting(lang, title, None, control);
    vec![
        Block::Hero {
            title: text("Gõ tiếng Việt", "Vietnamese Input").get(lang),
            sub: text("Nhớ riêng cho từng ứng dụng", "Remembered for each app").get(lang),
            toggle: Toggle::Enabled,
        },
        Block::Columns {
            left: vec![
                group(
                    Some(text("Cơ bản", "Basics").get(lang)),
                    vec![
                        row(
                            text("Kiểu gõ", "Input Method"),
                            Control::Segment(Choice::Method),
                        ),
                        row(
                            text("Phím chuyển", "Switch Key"),
                            Control::Dropdown(Choice::Hotkey),
                        ),
                        row(
                            text("Bảng mã", "Charset"),
                            Control::Dropdown(Choice::Charset),
                        ),
                        row(
                            text("Âm báo khi chuyển", "Switch Sound"),
                            Control::Switch(Toggle::SwitchSound),
                        ),
                    ],
                ),
                group(
                    Some(text("Tương thích", "Compatibility").get(lang)),
                    vec![
                        row(
                            text("Sửa gợi ý trình duyệt", "Fix Address Bar"),
                            Control::Switch(Toggle::FixAutocomplete),
                        ),
                        row(
                            text("Tự tắt bộ gõ khác", "Quit Other IMEs"),
                            Control::Switch(Toggle::QuitRivals),
                        ),
                        row(
                            text("Điều khiển từ xa", "Remote Desktop"),
                            Control::Dropdown(Choice::Remote),
                        ),
                    ],
                ),
            ],
            right: vec![
                group(
                    Some(text("Đặt dấu & Chính tả", "Tones & Spelling").get(lang)),
                    vec![
                        row(
                            text("Đặt dấu mới (hoà, thuý)", "Modern Tones (hoà, thuý)"),
                            Control::Switch(Toggle::ModernTone),
                        ),
                        row(
                            text("Giữ nguyên từ tiếng Anh", "Keep English Words"),
                            Control::Switch(Toggle::SmartRestore),
                        ),
                        row(
                            text("Tự sửa lỗi gõ nhầm", "Fix Typos"),
                            Control::Switch(Toggle::AutoCorrect),
                        ),
                        row(
                            text("Gõ W đứng riêng → ư", "Standalone W → ư"),
                            Control::Switch(Toggle::StandaloneW),
                        ),
                    ],
                ),
                group(
                    Some(text("Tiện ích gõ nhanh", "Smart Typing").get(lang)),
                    vec![
                        row(
                            text("Viết hoa đầu câu", "Capitalize Sentences"),
                            Control::Switch(Toggle::AutoCapitalize),
                        ),
                        row(
                            text("Gõ nhanh phụ âm", "Quick Consonants"),
                            Control::Switch(Toggle::QuickTyping),
                        ),
                        row(
                            text("Bấm ESC khôi phục gốc", "ESC Restores Raw"),
                            Control::Switch(Toggle::EscRestoreRaw),
                        ),
                    ],
                ),
            ],
        },
    ]
}

/// Danh sách trống thì một câu hướng dẫn; dài quá thì nói rõ còn bao nhiêu mục không hiện.
fn listed(count: usize, empty: Text, lang: Lang, line: impl Fn(usize) -> Line) -> Vec<Line> {
    if count == 0 {
        return vec![Line::Hint(empty.get(lang).to_owned())];
    }
    let mut lines: Vec<Line> = (0..count.min(MAX_LISTED)).map(line).collect();
    if count > MAX_LISTED {
        let rest = count - MAX_LISTED;
        lines.push(Line::Hint(match lang {
            Lang::Vi => format!("Còn {rest} mục nữa vẫn dùng được nhưng không hiện ở đây."),
            Lang::En => format!("{rest} more entries still work but are not shown here."),
        }));
    }
    lines
}

fn macros(view: &View, lang: Lang) -> Vec<Block> {
    let row = |title, sub, toggle| setting(lang, title, Some(sub), Control::Switch(toggle));
    let entries: Vec<_> = view.cfg.macros.iter().take(MAX_LISTED).collect();
    let mut lines = listed(
        view.cfg.macros.len(),
        text(
            "Chưa có từ gõ tắt. Nhập ở hàng dưới rồi bấm Thêm.",
            "No macros yet. Add one below.",
        ),
        lang,
        |index| Line::Macro {
            item: Item::Macro(index),
            key: entries.get(index).map(|e| e.0.clone()).unwrap_or_default(),
            value: entries
                .get(index)
                .map(|e| one_line(e.1))
                .unwrap_or_default(),
            selected: view.selected_macro == Some(index),
        },
    );
    lines.push(Line::Fields(
        &[Field::MacroKey, Field::MacroValue],
        Action::AddMacro,
    ));
    vec![
        group(
            None,
            vec![
                row(
                    text("Bật gõ tắt", "Text Shortcuts"),
                    text(
                        "Gõ từ tắt rồi bấm phím cách",
                        "Type a shortcut, then press Space",
                    ),
                    Toggle::MacroEnabled,
                ),
                row(
                    text("Dùng cả khi gõ tiếng Anh", "Also in English Mode"),
                    text(
                        "Chỉ thay từ tắt, không đặt dấu",
                        "Expands shortcuts without adding tones",
                    ),
                    Toggle::MacroInEnglish,
                ),
            ],
        ),
        Block::Group {
            title: Some(text("Danh sách từ gõ tắt", "Saved Macros").get(lang)),
            actions: &[
                Action::ImportMacros,
                Action::ExportMacros,
                Action::DeleteMacro,
            ],
            lines,
        },
    ]
}

fn apps(view: &View, lang: Lang) -> Vec<Block> {
    let mut lines = listed(
        view.cfg.bypass_apps.len(),
        text(
            "Chọn ứng dụng ở dưới để luôn gõ tiếng Anh.",
            "Pick an app below to always type English.",
        ),
        lang,
        |index| Line::App {
            index,
            name: view
                .app_names
                .get(index)
                .or_else(|| view.cfg.bypass_apps.get(index))
                .cloned()
                .unwrap_or_default(),
        },
    );
    lines.push(Line::Picker(Choice::RunningApp, Action::AddApp));
    let mut hosts = listed(
        view.cfg.remote_hosts.len(),
        text(
            "Chỉ cần thêm khi EnVi chưa tự nhận ra máy đang điều khiển.",
            "Only needed when EnVi does not detect the remote computer itself.",
        ),
        lang,
        |index| Line::Host {
            index,
            name: view
                .cfg
                .remote_hosts
                .get(index)
                .cloned()
                .unwrap_or_default(),
        },
    );
    hosts.push(Line::Fields(&[Field::Host], Action::AddHost));
    vec![
        Block::Note(
            text(
                "Các ứng dụng dưới đây luôn gõ tiếng Anh. Ô mật khẩu đã tự bỏ qua.",
                "These apps always type English. Password fields are skipped automatically.",
            )
            .get(lang),
        ),
        group(None, lines),
        group(
            Some(
                text(
                    "Máy từ xa mở trong trình duyệt",
                    "Remote computers opened in a browser",
                )
                .get(lang),
            ),
            hosts,
        ),
    ]
}

fn system(view: &View, lang: Lang) -> Vec<Block> {
    let admin = if view.elevated {
        Control::Value(text("Đã có", "Granted").get(lang))
    } else {
        Control::Buttons(&[Action::Elevate])
    };
    vec![
        group(
            None,
            vec![
                setting(
                    lang,
                    text("Giao diện", "Appearance"),
                    Some(text("Mặc định theo Windows", "Follows Windows by default")),
                    Control::Segment(Choice::Appearance),
                ),
                setting(
                    lang,
                    text("Ngôn ngữ ứng dụng", "App Language"),
                    None,
                    Control::Dropdown(Choice::Language),
                ),
            ],
        ),
        group(
            None,
            vec![
                setting(
                    lang,
                    text("Tự khởi động cùng Windows", "Launch at Login"),
                    None,
                    Control::Switch(Toggle::LaunchAtLogin),
                ),
                setting(
                    lang,
                    text("Quyền quản trị", "Administrator Permission"),
                    Some(text(
                        "Để gõ được trong ứng dụng chạy bằng quyền quản trị",
                        "Needed to type in apps that run as administrator",
                    )),
                    admin,
                ),
                setting(
                    lang,
                    text("Cập nhật", "Updates"),
                    Some(text(
                        "Tự cài khi máy rảnh, luôn kiểm chữ ký",
                        "Installs when idle, always signature-checked",
                    )),
                    Control::Buttons(&[Action::CheckUpdates]),
                ),
            ],
        ),
        group(
            None,
            vec![setting(
                lang,
                text("Chuyển bảng mã chữ đã chép", "Convert Copied Text"),
                None,
                Control::Buttons(&[Action::ToTcvn3, Action::ToUnicode, Action::ToVni]),
            )],
        ),
    ]
}

fn about(lang: Lang) -> Vec<Block> {
    vec![
        Block::About {
            version: format!(
                "{} {}",
                text("Phiên bản", "Version").get(lang),
                env!("CARGO_PKG_VERSION")
            ),
            privacy: text(
                "Mọi phím gõ chỉ xử lý trên máy này, không gửi đi đâu",
                "Keystrokes are processed on this computer only, never sent anywhere",
            )
            .get(lang),
        },
        group(
            None,
            vec![
                setting(
                    lang,
                    text("Cập nhật phần mềm", "Software Update"),
                    Some(text(
                        "Tự kiểm tra và cài ngầm khi có bản mới",
                        "Checks and installs updates silently in the background",
                    )),
                    Control::Buttons(&[Action::CheckUpdates]),
                ),
                setting(
                    lang,
                    text(
                        "Gặp lỗi gõ? (Ctrl + Alt + L)",
                        "Typing glitch? (Ctrl + Alt + L)",
                    ),
                    Some(text(
                        "Lưu vài trăm phím gần nhất vào tệp trên máy, không gửi đi đâu",
                        "Saves recent keys to a local file, never sent anywhere",
                    )),
                    Control::Buttons(&[Action::SaveTyping]),
                ),
            ],
        ),
    ]
}
