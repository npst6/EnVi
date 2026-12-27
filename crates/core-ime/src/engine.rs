// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Máy trạng thái bộ lõi gõ tiếng Việt (`EnViEngine`).
//!
//! Đảm bảo:
//! - Không `unsafe`, không `unwrap`/`expect`/`panic`.
//! - Ngăn xếp lịch sử từng phím để Backspace/Hoàn tác chính xác tuyệt đối (không đoán số phím xóa).
//! - Khóa hai chiều `focus_epoch` + `seq` và trần cứng `max_backspaces_cap`.
//! - Smart Restore + `RevertRaw` + tự nhường theo ứng dụng khi xung đột + vòng đệm chẩn đoán che ký tự.

use std::collections::{BTreeMap, BTreeSet};

use ime_protocol::{
    CommitMode, ConflictSignal, DiagnosticEntry, EpochToken, FocusContext, ImeAction, InputEvent,
    InputMethod, KeyCode, LayoutConfig, RedactedRingBuffer, ResetReason,
};

use crate::autocorrect::autocorrect_vietnamese_word;
use crate::dictionary::BoundedDictionary;
use crate::smart_restore::{
    is_code_word_in_editor, is_english_after_english, is_english_exception_word,
    is_mid_sentence_proper_name, should_smart_restore, swallowed_english_double,
};
use crate::tables::{
    compose_vowel, decompose_vowel, find_vowel_nucleus_indices, is_vietnamese_vowel,
    select_tone_target, toggle_d_stroke, vn_to_lower, Tone, VowelBase,
};
use crate::vn_dict_generated::is_valid_vietnamese_syllable;

mod recall;
mod rush;
mod transform;

use transform::{
    has_quick_coda_potential, is_recallable_separator, quick_coda, quick_double, quick_onset,
    unhorn_open_uo, Sentence,
};

use recall::{has_horn_before_breve, keys_for};

/// Giới hạn cứng độ dài từ đang theo dõi để chặn phình RAM / xóa lùi quá dài.
pub const MAX_WORD_CHARS: usize = 64;
/// Số ký tự ngăn cách tối đa còn xóa lùi qua mà vẫn nhớ lại được từ.
const MAX_RECALL_WORDS: usize = 32;

/// Ảnh chụp bất biến trạng thái từ đang ghép sau mỗi phím bấm.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WordSnapshot {
    raw_ascii: String,
    rendered: String,
    reverted_raw: bool,
    /// Trạng thái trước khi dấu cách sửa / trả từ: gõ tiếp sau khi xóa dấu cách phải ghép từ đây.
    unfinished: Option<(String, bool)>,
}

/// Ghi đè toàn bộ vùng đệm UTF-8 của `String` (tới hết dung lượng cấp phát) bằng byte NUL kèm
/// `black_box` + `compiler_fence` để trình biên dịch không tối ưu bỏ, tránh dữ liệu nhạy cảm còn lưu trên heap.
fn zeroize_string(s: &mut String) {
    let cap = s.capacity();
    if cap == 0 {
        return;
    }
    s.clear();
    for _ in 0..cap {
        s.push('\0');
    }
    std::hint::black_box(s.as_bytes());
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
    s.clear();
}

impl Drop for WordSnapshot {
    fn drop(&mut self) {
        zeroize_string(&mut self.raw_ascii);
        zeroize_string(&mut self.rendered);
        if let Some((composed, _)) = &mut self.unfinished {
            zeroize_string(composed);
        }
    }
}

impl Drop for EnViEngine {
    fn drop(&mut self) {
        self.reset_word();
    }
}

/// Bộ lõi gõ tiếng Việt thuần Rust, không phụ thuộc ngoài.
#[derive(Debug, Clone)]
pub struct EnViEngine {
    config: LayoutConfig,
    state_epoch: u64,
    last_seq: u64,
    history: Vec<WordSnapshot>,
    raw_ascii: String,
    rendered: String,
    reverted_raw: bool,
    /// Các từ đã chốt còn nằm trước con trỏ, mỗi mục ứng với MỘT ký tự ngăn cách trên màn hình
    /// (mục rỗng = dấu cách thừa). Xóa lùi tới đâu nhớ lại tới đó, nhờ vậy sửa được cả câu dài.
    committed: Vec<WordSnapshot>,
    sentence: Sentence,
    pace: rush::Pace,
    /// Có giá trị từ lúc xóa vào một từ còn dấu tới hết từ đó: các phím dấu đã được gõ lại một lần.
    retyped: Option<String>,
    /// Từ có sẵn trên màn hình nằm sát ngay trước chỗ đang gõ, chưa đụng tới. Chỉ mở ra sửa khi người
    /// dùng xóa vào nó; gõ dính thêm chữ thì không tự đổi từ cũ.
    touching: Option<String>,
    /// Có giá trị khi vừa nhớ lại một từ đã bị dấu cách sửa; dùng ở phím chữ kế tiếp.
    resume: Option<(String, bool)>,
    bypassed_apps: BTreeSet<String>,
    /// Danh sách từ ngoại lệ của riêng người dùng (chữ thường): không bao giờ đặt dấu.
    never_accent_words: BTreeSet<String>,
    /// Bộ đếm cục bộ số lần hoàn tác dấu cho từng từ ASCII (tự học offline khi đạt ≥ 3 lần).
    revert_counts: BTreeMap<String, u8>,
    /// Các từ đã tự học không bỏ dấu trong phiên (tối đa 500 từ, 100% cục bộ).
    learned_never_accent: BTreeSet<String>,
    dictionary: BoundedDictionary,
    diagnostics: RedactedRingBuffer<128>,
    /// Số ký tự cần lùi con trỏ sang trái sau khi vừa bung gõ tắt có thẻ `{cursor}`.
    pending_cursor_left: usize,
}

impl EnViEngine {
    #[must_use]
    pub fn new(config: LayoutConfig) -> Self {
        let max_dict = config.max_dict_bytes;
        Self {
            config,
            state_epoch: 0,
            last_seq: 0,
            history: Vec::with_capacity(MAX_WORD_CHARS),
            raw_ascii: String::with_capacity(MAX_WORD_CHARS),
            rendered: String::with_capacity(MAX_WORD_CHARS),
            reverted_raw: false,
            committed: Vec::with_capacity(MAX_RECALL_WORDS),
            pace: rush::Pace::default(),
            retyped: None,
            touching: None,
            resume: None,
            sentence: Sentence::Inside,
            bypassed_apps: BTreeSet::new(),
            never_accent_words: BTreeSet::new(),
            revert_counts: BTreeMap::new(),
            learned_never_accent: BTreeSet::new(),
            dictionary: BoundedDictionary::new(max_dict),
            diagnostics: RedactedRingBuffer::new(),
            pending_cursor_left: 0,
        }
    }

    /// Lấy và xóa số bước mũi tên trái cần lùi sau gõ tắt `{cursor}`.
    pub fn take_cursor_left(&mut self) -> usize {
        std::mem::take(&mut self.pending_cursor_left)
    }

    #[must_use]
    pub const fn config(&self) -> &LayoutConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: LayoutConfig) {
        self.config = config;
    }

    #[must_use]
    pub fn dictionary_mut(&mut self) -> &mut BoundedDictionary {
        &mut self.dictionary
    }

    #[must_use]
    pub fn current_rendered(&self) -> &str {
        &self.rendered
    }

    #[must_use]
    pub fn current_raw(&self) -> &str {
        &self.raw_ascii
    }

    #[must_use]
    pub const fn state_epoch(&self) -> u64 {
        self.state_epoch
    }

    #[must_use]
    pub fn diagnostic_snapshot(&self) -> Vec<DiagnosticEntry> {
        self.diagnostics.snapshot()
    }

    #[must_use]
    fn app_profile_key(focus: &FocusContext) -> String {
        let mut key = String::with_capacity(focus.app_id.len() + focus.class_name.len() + 1);
        key.push_str(&focus.app_id);
        key.push('|');
        key.push_str(&focus.class_name);
        key
    }

    #[must_use]
    pub fn is_app_bypassed(&self, focus: &FocusContext) -> bool {
        self.bypassed_apps.contains(&Self::app_profile_key(focus))
    }

    /// Ghi nhận tín hiệu xung đột từ OS/trình soạn thảo; tự động nhường theo cặp `app_id + class_name`
    /// khi bị chồng gạch chân, lặp chữ hoặc nuốt dấu.
    pub fn report_conflict(
        &mut self,
        focus: &FocusContext,
        epoch: EpochToken,
        signal: ConflictSignal,
    ) -> ImeAction {
        self.diagnostics.push(
            DiagnosticEntry {
                epoch,
                scan_code: 0,
                virtual_key: 0,
                commit_mode: focus.commit_mode,
                rtt_ms: match signal {
                    ConflictSignal::HighLatencyMs(ms) => ms,
                    _ => 0,
                },
                conflict: signal,
                redacted_key: '*',
            },
            true,
        );
        self.reset_word();
        self.state_epoch = focus.focus_epoch;

        match signal {
            ConflictSignal::PreeditOverlap
            | ConflictSignal::DuplicateChar
            | ConflictSignal::SwallowedTone => {
                self.bypassed_apps.insert(Self::app_profile_key(focus));
                ImeAction::YieldToApp {
                    app_id: focus.app_id.clone(),
                    class_name: focus.class_name.clone(),
                    reason: ResetReason::ConflictAutoYield,
                    epoch,
                }
            }
            ConflictSignal::HighLatencyMs(_) => ImeAction::ResetWord {
                reason: ResetReason::LagThresholdExceeded,
                epoch,
            },
            ConflictSignal::EpochDrift => ImeAction::ResetWord {
                reason: ResetReason::EpochMismatch,
                epoch,
            },
            ConflictSignal::ClipboardSequenceMismatch | ConflictSignal::None => {
                ImeAction::ResetWord {
                    reason: ResetReason::WordBoundary,
                    epoch,
                }
            }
        }
    }

    /// Xóa bộ đệm từ hiện tại, lịch sử ảnh chụp và danh sách từ nhớ lại (xóa trắng RAM).
    pub fn reset_word(&mut self) {
        // Đặt lại trạng thái viết hoa đầu câu để không rò qua đổi app, phím tắt hay ô mật khẩu.
        self.sentence = Sentence::Inside;
        for snap in &mut self.history {
            zeroize_string(&mut snap.raw_ascii);
            zeroize_string(&mut snap.rendered);
        }
        self.history.clear();
        zeroize_string(&mut self.raw_ascii);
        zeroize_string(&mut self.rendered);
        self.reverted_raw = false;
        if let Some((mut composed, _)) = self.resume.take() {
            zeroize_string(&mut composed);
        }
        if let Some(mut retyped) = self.retyped.take() {
            zeroize_string(&mut retyped);
        }
        if let Some(mut word) = self.touching.take() {
            zeroize_string(&mut word);
        }
        for mut last in self.committed.drain(..) {
            zeroize_string(&mut last.raw_ascii);
            zeroize_string(&mut last.rendered);
        }
        self.last_seq = 0;
    }

    /// Xóa từ đang gõ, giữ các từ đã chốt phía trước.
    fn clear_active_word(&mut self) {
        self.sentence = Sentence::Inside;
        if let Some((mut composed, _)) = self.resume.take() {
            zeroize_string(&mut composed);
        }
        if let Some(mut retyped) = self.retyped.take() {
            zeroize_string(&mut retyped);
        }
        for snap in &mut self.history {
            zeroize_string(&mut snap.raw_ascii);
            zeroize_string(&mut snap.rendered);
        }
        self.history.clear();
        zeroize_string(&mut self.raw_ascii);
        zeroize_string(&mut self.rendered);
        self.reverted_raw = false;
        self.last_seq = 0;
    }

    /// Hàm chuyển trạng thái lõi: `(state_epoch, focus_epoch, event) -> ImeAction`.
    pub fn process_event(&mut self, focus: &FocusContext, event: &InputEvent) -> ImeAction {
        self.pending_cursor_left = 0;
        // 1. Bỏ qua phím giả do chính EnVi phát ra để chống vòng lặp hook vô hạn.
        if event.is_synthetic {
            return ImeAction::NoOp;
        }

        // 2. Luôn ghi chẩn đoán đã che ký tự (không bao giờ lưu chữ thật người dùng gõ).
        let lag_exceeded = event.rtt_ms > self.config.max_lag_ms;
        let epoch_mismatch = self.state_epoch != 0
            && (event.epoch.focus_epoch != self.state_epoch
                || focus.focus_epoch != self.state_epoch);

        self.diagnostics.push(
            DiagnosticEntry {
                epoch: event.epoch,
                scan_code: event.scan_code,
                virtual_key: event.virtual_key,
                commit_mode: focus.commit_mode,
                rtt_ms: event.rtt_ms,
                conflict: if epoch_mismatch {
                    ConflictSignal::EpochDrift
                } else if lag_exceeded {
                    ConflictSignal::HighLatencyMs(event.rtt_ms)
                } else {
                    ConflictSignal::None
                },
                redacted_key: '*',
            },
            true,
        );

        // 3. Instant hotkeys (always honored regardless of lag/bypass).
        match event.key {
            KeyCode::HotkeyPanicReset => {
                self.reset_word();
                self.state_epoch = focus.focus_epoch;
                self.last_seq = event.epoch.seq;
                return ImeAction::ResetWord {
                    reason: ResetReason::PanicHotkey,
                    epoch: event.epoch,
                };
            }
            KeyCode::HotkeyRevertRaw => {
                return self.handle_revert_raw(focus, event);
            }
            _ => {}
        }

        // 4. Secure input / PassThrough / bypassed app -> never touch keystrokes.
        if focus.is_secure_input
            || focus.commit_mode == CommitMode::PassThrough
            || self.is_app_bypassed(focus)
        {
            self.reset_word();
            self.state_epoch = focus.focus_epoch;
            self.last_seq = event.epoch.seq;
            return ImeAction::PassThrough;
        }

        // 5. Two-way Epoch Guard: any focus change resets word & cancels stale backspaces.
        if self.state_epoch == 0 {
            self.state_epoch = focus.focus_epoch;
        } else if event.epoch.focus_epoch != focus.focus_epoch {
            // Stale event from a previous focus epoch arrived late: drop safely.
            self.reset_word();
            self.state_epoch = focus.focus_epoch;
            return ImeAction::ResetWord {
                reason: ResetReason::EpochMismatch,
                epoch: event.epoch,
            };
        } else if focus.focus_epoch != self.state_epoch {
            self.reset_word();
            self.state_epoch = focus.focus_epoch;
        }

        // 5b. Chặn sự kiện đến trễ / lệch thứ tự trong cùng một `focus_epoch`.
        if event.epoch.focus_epoch == self.state_epoch
            && self.last_seq > 0
            && event.epoch.seq > 0
            && event.epoch.seq <= self.last_seq
        {
            return ImeAction::NoOp;
        }

        // 6. Lag Guard: if RTT exceeds threshold while composing in legacy/remote mode, reset cleanly.
        if lag_exceeded && !self.rendered.is_empty() {
            self.reset_word();
            self.last_seq = event.epoch.seq;
            return ImeAction::ResetWord {
                reason: ResetReason::LagThresholdExceeded,
                epoch: event.epoch,
            };
        }

        // 7. Command modifiers (Ctrl/Alt/Meta) break word context cleanly.
        if event.modifiers.has_command_modifier() {
            self.reset_word();
            self.last_seq = event.epoch.seq;
            return ImeAction::PassThrough;
        }

        self.last_seq = event.epoch.seq;

        let capital = match event.key {
            KeyCode::Char(c)
                if self.config.auto_capitalize
                    && self.sentence == Sentence::Ready
                    && self.rendered.is_empty()
                    && c.is_ascii_lowercase() =>
            {
                Some(c.to_ascii_uppercase())
            }
            _ => None,
        };
        let next = self.sentence.after(event.key);
        self.settle_touching_word(event.key);
        let action = match capital {
            Some(upper) => self.type_capital(focus, event, upper),
            None => self.dispatch(focus, event),
        };
        // Gán sau khi xử lý: `reset_word` bên trong (Enter, từ mới) không được xóa mất trạng thái câu.
        self.sentence = next;
        let starts_word = self.raw_ascii.len() == 1;
        self.pace.tick(event.key, event.timestamp_ms, starts_word);
        action
    }

    /// Gõ chữ đầu câu dưới dạng hoa; phím gốc là chữ thường nên không thể cho đi thẳng.
    fn type_capital(&mut self, focus: &FocusContext, event: &InputEvent, upper: char) -> ImeAction {
        match self.handle_char(focus, event, upper) {
            ImeAction::PassThrough if focus.commit_mode == CommitMode::LegacyInject => {
                ImeAction::LegacyReplace {
                    backspaces: 0,
                    text: upper.to_string(),
                    epoch: event.epoch,
                }
            }
            action => action,
        }
    }

    fn dispatch(&mut self, focus: &FocusContext, event: &InputEvent) -> ImeAction {
        match event.key {
            KeyCode::Backspace => self.handle_backspace(focus, event),
            KeyCode::Space | KeyCode::Enter | KeyCode::Tab => self.handle_boundary(focus, event),
            KeyCode::Escape => {
                if self.config.esc_restore_raw
                    && !self.raw_ascii.is_empty()
                    && self.rendered != self.raw_ascii
                {
                    return self.handle_revert_raw(focus, event);
                }
                let had_word = !self.rendered.is_empty();
                self.reset_word();
                if had_word && focus.commit_mode == CommitMode::Composition {
                    ImeAction::ResetWord {
                        reason: ResetReason::WordBoundary,
                        epoch: event.epoch,
                    }
                } else {
                    ImeAction::PassThrough
                }
            }
            KeyCode::Navigation | KeyCode::Other => {
                let had_word = !self.rendered.is_empty();
                self.reset_word();
                if had_word && focus.commit_mode == CommitMode::Composition {
                    ImeAction::ResetWord {
                        reason: ResetReason::WordBoundary,
                        epoch: event.epoch,
                    }
                } else {
                    ImeAction::PassThrough
                }
            }
            KeyCode::Char(ch) => self.handle_char(focus, event, ch),
            KeyCode::HotkeyRevertRaw | KeyCode::HotkeyPanicReset => ImeAction::NoOp,
        }
    }

    fn handle_revert_raw(&mut self, focus: &FocusContext, event: &InputEvent) -> ImeAction {
        if self.raw_ascii.is_empty() || self.rendered == self.raw_ascii {
            self.reverted_raw = true;
            return ImeAction::NoOp;
        }
        let prev = self.rendered.clone();
        self.rendered = self.raw_ascii.clone();
        self.reverted_raw = true;
        self.push_snapshot();
        self.emit_delta(focus, event, &prev)
    }

    fn handle_boundary(&mut self, focus: &FocusContext, event: &InputEvent) -> ImeAction {
        if self.rendered.is_empty() {
            // Thêm một dấu cách / dấu câu sau từ đã chốt (24/12): con trỏ không còn sát từ đó,
            // nhớ lại sẽ làm phím sau xóa lấn vào dấu cách của người dùng.
            let touching = self.touching.take();
            if is_recallable_separator(event.key)
                && (touching.is_some() || !self.committed.is_empty())
            {
                let word = touching.unwrap_or_default();
                self.remember(WordSnapshot {
                    raw_ascii: keys_for(&word, self.config.method),
                    rendered: word,
                    reverted_raw: false,
                    unfinished: None,
                });
            } else {
                self.forget_committed();
            }
            return ImeAction::PassThrough;
        }

        let allow_macro = !matches!(event.key, KeyCode::Enter | KeyCode::Tab);
        let macro_hit = allow_macro
            .then(|| {
                self.dictionary
                    .lookup_smart_case_with_cursor(&self.raw_ascii)
            })
            .flatten();
        let expanded_macro = macro_hit.is_some();
        let (mut final_text, cursor_back) = match macro_hit {
            Some((text, back)) => (text, back),
            None => (self.rendered.clone(), 0),
        };
        // Không chạy `quick_coda` lên nội dung vừa bung từ gõ tắt (`log` -> `long`, `bug` -> `bung`).
        let run_quick_coda = !expanded_macro
            && self.config.quick_typing
            && !self.reverted_raw
            && !self.config.macros_only;
        if run_quick_coda {
            if let Some(full) = quick_coda(&final_text) {
                final_text = full;
            }
        }
        if is_recallable_separator(event.key) && final_text == self.rendered {
            if focus.commit_mode == CommitMode::LegacyInject {
                if let Some((previous, text)) = self.untangle_rush() {
                    return self.replace_untangled(event, previous, &text);
                }
            } else if self.config.auto_correct && !self.config.macros_only {
                if let Some((first, second)) = self.split_glued() {
                    final_text = format!("{first} {second}");
                }
            }
        }
        if final_text == self.rendered {
            // Bỏ dấu giữa chừng ("sorry", "worry") vẫn còn chữ méo thì cũng trả về; chữ đã thô mà là
            // một từ khác ("of" gõ bằng "off") thì để nguyên.
            let may_restore = !self.reverted_raw
                || !self.rendered.is_ascii()
                || self.raw_ascii.len() >= self.rendered.len() + 2
                || self.raw_ascii.eq_ignore_ascii_case("sorry");
            if self.is_never_accent_word(&self.raw_ascii)
                || (self.config.smart_restore
                    && may_restore
                    && (is_english_exception_word(&self.raw_ascii, &self.rendered)
                        || (self.prev_word_was_english()
                            && is_english_after_english(&self.raw_ascii))
                        || (!self.committed.is_empty()
                            && is_mid_sentence_proper_name(&self.raw_ascii))
                        || (is_code_word_in_editor(&self.raw_ascii, &focus.app_id)
                            && !self.line_has_vietnamese())))
            {
                final_text = self.raw_ascii.clone();
            } else if self.config.smart_restore
                && self.reverted_raw
                && swallowed_english_double(&self.raw_ascii, &self.rendered)
            {
                // Khôi phục từ tiếng Anh có chữ đôi bị hoàn tác dấu Telex nuốt 1 chữ (`pass`, `buffer`, `error`, `coffee`, `message`…).
                final_text = self.raw_ascii.clone();
            } else if self.config.auto_correct && !self.reverted_raw {
                if let Some(corrected) = autocorrect_vietnamese_word(&final_text) {
                    final_text = corrected;
                }
            }
        }

        let prev = self.rendered.clone();
        if self.reverted_raw && !expanded_macro && !self.config.macros_only {
            self.record_auto_learn_revert(&final_text);
        }
        // Không âm tiết Việt nào kết thúc bằng "ươ": `thuowr` là "thuở", không phải "thưở".
        if final_text == prev {
            final_text = unhorn_open_uo(final_text);
        }
        // Nhớ lại từ vừa chốt, kể cả khi nó vừa được sửa hay trả về tiếng Anh: nếu bỏ, mọi từ
        // đứng trước cũng mất theo. Gõ tắt và Enter/Tab thì quên hết (màn hình đã khác).
        let remembered = (is_recallable_separator(event.key) && !expanded_macro).then(|| {
            // Từ đã trả về chữ thô thì giữ nguyên chữ thô khi xóa lùi tới.
            let literal = final_text != prev && final_text == self.raw_ascii;
            WordSnapshot {
                raw_ascii: self.raw_ascii.clone(),
                rendered: final_text.clone(),
                reverted_raw: self.reverted_raw || literal,
                unfinished: (final_text != prev).then(|| (prev.clone(), self.reverted_raw)),
            }
        });
        self.clear_active_word();
        match remembered {
            Some(word) => self.remember(word),
            None => self.forget_committed(),
        }

        let sep = match event.key {
            KeyCode::Space => Some(' '),
            KeyCode::Char(c) => Some(c),
            _ => None,
        };
        if cursor_back > 0 {
            self.pending_cursor_left = cursor_back.saturating_add(usize::from(sep.is_some()));
        }

        match focus.commit_mode {
            CommitMode::Composition => {
                let mut out = self.encode_output(&final_text);
                if let Some(s) = sep {
                    out.push(s);
                }
                ImeAction::CommitComposition {
                    text: out,
                    epoch: event.epoch,
                }
            }
            CommitMode::SafeCommit => {
                let mut out = self.encode_output(&final_text);
                if let Some(s) = sep {
                    out.push(s);
                }
                ImeAction::SafeCommitText {
                    text: out,
                    epoch: event.epoch,
                }
            }
            CommitMode::LegacyInject => {
                if final_text != prev {
                    if let Some(s) = sep {
                        final_text.push(s);
                    }
                    self.emit_legacy_replace_text(event, &prev, final_text)
                } else {
                    ImeAction::PassThrough
                }
            }
            CommitMode::PassThrough => ImeAction::PassThrough,
        }
    }

    fn handle_char(&mut self, focus: &FocusContext, event: &InputEvent, ch: char) -> ImeAction {
        let is_viqr_mod = self.config.method == InputMethod::Viqr
            && matches!(ch, '\'' | '^' | '(' | '+' | '.' | '?' | '~' | '`');
        let is_telex_bracket =
            self.config.method == InputMethod::Telex && matches!(ch, '[' | ']' | '{' | '}');
        // Only treat `.` `/` `:` `_` `@` `-` as URL/code connectors while the word is still pure ASCII;
        // once Vietnamese diacritics exist, punctuation ends the Vietnamese word cleanly (`được.`, `việt/anh`, `không:`).
        let is_ascii_connector = self.rendered.is_ascii()
            && !self.rendered.is_empty()
            && matches!(ch, '.' | ':' | '/' | '_' | '@' | '-');

        if !ch.is_ascii_alphanumeric() && !is_viqr_mod && !is_telex_bracket && !is_ascii_connector {
            return self.handle_boundary(focus, event);
        }

        if self.raw_ascii.chars().count() >= MAX_WORD_CHARS {
            // Stay in `reverted_raw` PassThrough until a real word boundary (Space/Enter/Tab)
            // so char 65+ of a long URL/code token NEVER starts a new Vietnamese word mid-token.
            self.reverted_raw = true;
            // Phím này không vào bộ đệm nên số ký tự trên màn hình không còn khớp: quên các từ trước.
            self.forget_committed();
            return ImeAction::PassThrough;
        }

        if self.config.macros_only {
            let prev = self.rendered.clone();
            self.raw_ascii.push(ch);
            self.rendered.push(ch);
            self.reverted_raw = true;
            self.push_snapshot();
            return self.emit_delta(focus, event, &prev);
        }

        let prev_rendered = self.rendered.clone();
        if let Some((composed, reverted)) = self.resume.take() {
            self.rendered = composed;
            self.reverted_raw = reverted;
        }
        if self.config.quick_typing {
            if let Some(second) = quick_double(&self.rendered, ch) {
                // Giữ nguyên phím thô `ch` vào `raw_ascii` để Smart Restore khôi phục đúng từ gốc (`banner`, không ra `banger`).
                self.raw_ascii.push(ch);
                self.rendered.push(second);
                self.push_snapshot();
                return self.emit_delta(focus, event, &prev_rendered);
            }
            if let Some(onset) = quick_onset(&self.raw_ascii, ch) {
                self.raw_ascii = onset.clone();
                self.rendered = onset;
                self.reverted_raw = false;
            }
        }
        self.raw_ascii.push(ch);

        if self.reverted_raw {
            if !self.try_apply_double_o_vietnamese_tone(ch) {
                self.rendered.push(ch);
            }
        } else {
            let mut skip_smart_restore = false;
            let before_key = self.rendered.clone();
            let transformed = self.apply_key_to_rendered(ch, &mut skip_smart_restore);
            // "việt" xóa "t" rồi gõ lại "tj" theo thói quen: dấu còn sẵn, phím này là muốn có dấu chứ
            // không phải bỏ dấu, nếu không ra "viêtj" (25/12). Bấm thêm lần nữa thì vẫn bỏ được.
            let lost_stroke = |c: char, plain: char| {
                before_key.contains(c)
                    && !self.rendered.contains(c)
                    && self.rendered.contains(plain)
            };
            let undone = transformed
                && (self.reverted_raw
                    || lost_stroke('đ', 'd')
                    || lost_stroke('Đ', 'D')
                    || has_horn_before_breve(&self.rendered));
            if let Some(seen) = self.retyped.as_mut().filter(|_| undone) {
                if !seen.contains(ch) {
                    seen.push(ch);
                    self.raw_ascii.pop();
                    self.rendered = before_key;
                    self.reverted_raw = false;
                    return self.emit_delta(focus, event, &prev_rendered);
                }
            }
            if !transformed {
                self.rendered.push(ch);
                // Free-order typing ("gõ dấu tự do"): when a new vowel or coda consonant is appended
                // after an already-toned vowel (e.g., `tofan` -> `toàn`, `gifa` -> `già`, `qusa` -> `quá`,
                // `dduwocj` -> `được`), upgrade `ưo` + coda -> `ươ` and relocate any active tone cleanly.
                if ch.is_ascii_alphabetic() {
                    let mut chars: Vec<char> = self.rendered.chars().collect();
                    self.auto_upgrade_uo_with_coda(&mut chars);
                    self.relocate_existing_tone(&mut chars);
                    self.rendered = chars.into_iter().collect();
                }
            }
            if !skip_smart_restore
                && self.config.smart_restore
                && should_smart_restore(&self.raw_ascii, &self.rendered)
                // Gõ nhanh: "tíg" hay "cak" chưa phải âm tiết nhưng dấu cách/dấu thanh sẽ đổi thành "tíng"/"cách".
                && !(self.config.quick_typing && has_quick_coda_potential(&self.rendered))
            {
                // Nếu `rendered` đã là ASCII sạch ngắn hơn `raw_ascii` nhờ bấm `z` xóa dấu trước đó
                // (`ermz` → `em`, gõ `a` → `ema`), giữ nguyên `rendered`; còn khi cùng độ dài như
                // `quick_double` (`banne` vs `bange`) thì phải khôi phục về `raw_ascii` gốc (`banner`).
                if self.rendered.is_ascii()
                    && self.raw_ascii.len() > self.rendered.len()
                    && !crate::en_dict_generated::is_common_english_exception(&self.raw_ascii)
                {
                    self.raw_ascii = self.rendered.clone();
                } else {
                    self.rendered = self.raw_ascii.clone();
                }
                self.reverted_raw = true;
            }
        }

        self.push_snapshot();
        self.emit_delta(focus, event, &prev_rendered)
    }

    fn push_snapshot(&mut self) {
        if self.history.len() >= MAX_WORD_CHARS {
            self.history.remove(0);
        }
        self.history.push(WordSnapshot {
            raw_ascii: self.raw_ascii.clone(),
            rendered: self.rendered.clone(),
            reverted_raw: self.reverted_raw,
            unfinished: None,
        });
    }
}
