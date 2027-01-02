// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

//! Xử lý ranh giới từ (Space, Enter, Tab, dấu câu): bung gõ tắt (`{cursor}`/`{date}`),
//! tách từ dính, Smart Restore, Autocorrect, và ghi nhớ lịch sử xóa lùi.

use super::*;

impl EnViEngine {
    pub(super) fn handle_boundary(
        &mut self,
        focus: &FocusContext,
        event: &InputEvent,
    ) -> ImeAction {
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
                // Khóa có dấu ("đc") chỉ khớp với chữ đã ra trên màn hình, không khớp phím thô "ddc".
                self.dictionary
                    .lookup_smart_case_with_cursor(&self.raw_ascii)
                    .or_else(|| {
                        (!self.rendered.is_ascii())
                            .then(|| {
                                self.dictionary
                                    .lookup_smart_case_with_cursor(&self.rendered)
                            })
                            .flatten()
                    })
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
        let joined = (!expanded_macro && !self.config.macros_only)
            .then(|| self.compose_joined_words())
            .flatten();
        let was_joined = joined.is_some();
        if let Some(text) = joined {
            final_text = text;
        } else if final_text == self.rendered {
            // Bỏ dấu giữa chừng ("sorry", "worry") vẫn còn chữ méo thì cũng trả về; chữ đã thô mà là
            // một từ khác ("of" gõ bằng "off") thì để nguyên.
            let may_restore = !self.reverted_raw
                || !self.rendered.is_ascii()
                || self.raw_ascii.len() >= self.rendered.len() + 2
                || self.raw_ascii.eq_ignore_ascii_case("sorry");
            if self.is_never_accent_word(&self.raw_ascii)
                || (self.config.smart_restore
                    && may_restore
                    // "CHÂU Á", "ĐÔNG NAM Á": trong tiêu đề tiếng Việt viết hoa thì "AS" là "Á" (02/01/2027).
                    && !(self.raw_ascii == "AS" && self.line_is_uppercase_vietnamese())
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
        if self.undone_by_user && !expanded_macro && !self.config.macros_only && !was_joined {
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
            // Tính số bước lùi con trỏ theo đúng số ký tự đầu ra sau khi chuyển bảng mã (VNI Windows có chữ 2 ký tự).
            let encoded_back = if self.config.output_charset == ime_protocol::OutputCharset::Unicode
            {
                cursor_back
            } else if let Some((idx, _)) = final_text.char_indices().rev().nth(cursor_back - 1) {
                self.encode_output(&final_text[idx..]).chars().count()
            } else {
                cursor_back
            };
            self.pending_cursor_left = encoded_back.saturating_add(usize::from(sep.is_some()));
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
}
