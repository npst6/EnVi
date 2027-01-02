#!/usr/bin/env bash
set -euo pipefail

# Narrow Mutation Testing for EnVi core invariants (anti-Coverage-Theater).
# Mutates critical guards across engine, smart_restore, and autocorrect one at a time
# and asserts `cargo test -p core-ime` FAILS (kills mutant).

export PATH="$HOME/.cargo/bin:$PATH"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"
BACKUP_DIR="$(mktemp -d)"
ACTIVE_TARGET=""
ACTIVE_BAK=""
cleanup() {
    # Luôn khôi phục tệp nguồn đang đột biến nếu người dùng bấm Ctrl+C hoặc gặp lỗi giữa chừng.
    if [ -n "$ACTIVE_TARGET" ] && [ -n "$ACTIVE_BAK" ] && [ -f "$ACTIVE_BAK" ]; then
        cp "$ACTIVE_BAK" "$ACTIVE_TARGET"
    fi
    rm -rf "$BACKUP_DIR"
}
trap cleanup EXIT

test_mutant() {
    local rel_file="$1"
    local name="$2"
    local find_pat="$3"
    local repl_pat="$4"
    local target="$ROOT_DIR/$rel_file"
    local bak="$BACKUP_DIR/$(basename "$rel_file").bak"
    cp "$target" "$bak"
    ACTIVE_TARGET="$target"
    ACTIVE_BAK="$bak"
    MUT_TARGET="$target" MUT_NAME="$name" MUT_FIND="$find_pat" MUT_REPL="$repl_pat" python3 - <<'PY'
import os, pathlib
p = pathlib.Path(os.environ["MUT_TARGET"])
s = p.read_text(encoding="utf-8")
find_pat = os.environ["MUT_FIND"]
assert find_pat in s, f"Pattern not found for mutant {os.environ['MUT_NAME']}"
p.write_text(s.replace(find_pat, os.environ["MUT_REPL"], 1), encoding="utf-8")
PY
    local rc=0
    # Thử nhanh bằng --lib + các bộ unit/invariant chính (<1s) trước; chỉ chạy toàn bộ (gồm fuzz/exhaustive) nếu chưa bắt được mutant.
    if cargo test --quiet -p core-ime --lib --test core_tests --test adversarial_tests --test all_lessons_regression_tests >/dev/null 2>&1; then
        if cargo test --quiet -p core-ime >/dev/null 2>&1; then
            rc=1
        fi
    fi
    cp "$bak" "$target"
    ACTIVE_TARGET=""
    ACTIVE_BAK=""
    if [ "$rc" -ne 0 ]; then
        echo "SURVIVED (WEAK TEST): $name"
        exit 1
    else
        echo "KILLED: $name"
    fi
}

# Script sửa thẳng tệp nguồn rồi trả lại. Cây làm việc phải sạch để lỡ bị ngắt giữa chừng (mất điện,
# kill -9) vẫn lấy lại được bằng git, không lẫn đột biến vào thay đổi đang dở (02/01/2027).
if [ -n "$(git status --porcelain -- crates/core-ime/src)" ]; then
    echo "FAIL: crates/core-ime/src có thay đổi chưa commit — commit hoặc stash trước khi chạy đột biến." >&2
    exit 1
fi

echo "==> Running baseline cargo test -p core-ime (fast invariant suite)..."
if ! cargo test --quiet -p core-ime --lib --test core_tests --test adversarial_tests --test all_lessons_regression_tests; then
    echo "FAIL: Baseline cargo test -p core-ime FAILED — aborting mutation run." >&2
    exit 1
fi

echo "==> Running 7-mutant suite across core-ime (engine + smart_restore + autocorrect)..."
test_mutant "crates/core-ime/src/engine/recall.rs" "backspace_cap_guard" "if backspaces > self.config.max_backspaces_cap {" "if false && backspaces > self.config.max_backspaces_cap {"
test_mutant "crates/core-ime/src/engine.rs" "secure_input_passthrough" "if focus.is_secure_input" "if false && focus.is_secure_input"
test_mutant "crates/core-ime/src/engine.rs" "epoch_mismatch_guard" "else if event.epoch.focus_epoch != focus.focus_epoch {" "else if false && event.epoch.focus_epoch != focus.focus_epoch {"
test_mutant "crates/core-ime/src/engine/transform.rs" "intervening_vowel_khoeo_guard" "if impossible {" "if false && impossible {"
test_mutant "crates/core-ime/src/smart_restore.rs" "smart_restore_multi_syllable_guard" "if vowel_groups >= 2 {" "if false && vowel_groups >= 2 {"
test_mutant "crates/core-ime/src/smart_restore.rs" "smart_restore_valid_vn_protection" "if is_valid_vietnamese_syllable(rendered) {" "if false && is_valid_vietnamese_syllable(rendered) {"
test_mutant "crates/core-ime/src/autocorrect.rs" "autocorrect_case_preserve_guard" "if is_vn_upper(template) {" "if false && is_vn_upper(template) {"

# Đây là 7 đột biến chọn tay ở các chốt quan trọng, không phải tỉ lệ diệt đột biến của cả lõi.
echo "PASS: 7/7 hand-picked guard mutants killed (narrow set, not a whole-core mutation score)."
