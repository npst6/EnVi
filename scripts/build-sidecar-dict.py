#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""Đóng gói tệp từ điển mở rộng rời `envi.dict` (định dạng `ENVIDICT` v1 + FNV-1a).

Khớp byte-per-byte với `crates/core-ime/src/sidecar_dict.rs` để mở rộng kho từ Anh–Việt
và cặp từ ghép tiếng Việt gấp 20× mà không làm tăng dung lượng `EnVi.exe` / WinPE.
"""

from __future__ import annotations

import argparse
import math
import pathlib
import struct
import sys
import unicodedata

TONE_MARKS = {chr(0x301): "1", chr(0x300): "2", chr(0x309): "3", chr(0x303): "4", chr(0x323): "5"}


def pair_key(syllable: str) -> str:
    """Chuẩn hóa âm tiết sang dạng `syllable_key` (khớp `rush.rs` và `sync-dictionaries.py`)."""
    tone = "0"
    letters = []
    for ch in unicodedata.normalize("NFD", syllable.lower()):
        if ch in TONE_MARKS:
            tone = TONE_MARKS[ch]
        else:
            letters.append(ch)
    return unicodedata.normalize("NFC", "".join(letters)) + tone

MAGIC = b"ENVIDICT"
VERSION = 1
FNV_SEED_1 = 0xCBF29CE484222325
FNV_SEED_2 = 0x84222325CBF29CE4
FNV_PRIME = 0x0100000001B3
MASK64 = 0xFFFFFFFFFFFFFFFF


def fnv1a_64_bytes(data: bytes, seed: int) -> int:
    h = seed
    for b in data:
        h ^= b
        h = (h * FNV_PRIME) & MASK64
    return h


def build_bloom(items: list[bytes], fp_rate: float = 0.002) -> tuple[int, bytes]:
    if not items:
        return 0, b""
    n = len(items)
    m_bits = max(64, int(math.ceil(-n * math.log(fp_rate) / (math.log(2) ** 2))))
    m_bytes = (m_bits + 7) // 8
    total_bits = m_bytes * 8
    k = max(2, min(12, int(round((total_bits / n) * math.log(2)))))
    buf = bytearray(m_bytes)
    for item in items:
        h1 = fnv1a_64_bytes(item, FNV_SEED_1)
        h2 = fnv1a_64_bytes(item, FNV_SEED_2)
        step = h2 | 1
        for i in range(k):
            bit = (h1 + i * step) % total_bits
            buf[bit >> 3] |= 1 << (bit & 7)
    return k, bytes(buf)


def encode_sidecar(en_words: list[str], vn_pairs: list[str], fp_rate: float = 0.002) -> bytes:
    en_clean = sorted({w.strip().lower().encode("ascii") for w in en_words if w.strip().isascii() and len(w.strip()) >= 2})
    pair_clean = sorted({p.strip().lower().encode("utf-8") for p in vn_pairs if " " in p.strip()})
    en_k, en_bits = build_bloom(en_clean, fp_rate)
    pair_k, pair_bits = build_bloom(pair_clean, fp_rate)
    payload = en_bits + pair_bits
    checksum = fnv1a_64_bytes(payload, FNV_SEED_1)
    header = struct.pack(
        "<8sIIIIIIQ",
        MAGIC,
        VERSION,
        0,
        en_k,
        len(en_bits),
        pair_k,
        len(pair_bits),
        checksum,
    )
    return header + payload


def self_test() -> None:
    blob = encode_sidecar(["typescript", "kubernetes", "postgresql"], ["tinh năng", "hệ thống"])
    assert blob[:8] == MAGIC
    assert len(blob) > 40
    magic, ver, _flags, en_k, en_len, pair_k, pair_len, checksum = struct.unpack("<8sIIIIIIQ", blob[:40])
    assert (magic, ver) == (MAGIC, VERSION)
    assert en_k > 0 and en_len > 0 and pair_k > 0 and pair_len > 0
    assert checksum == fnv1a_64_bytes(blob[40:], FNV_SEED_1)
    print(f"SIDECAR_BUILD_OK ({len(blob)} bytes)")


def load_repo_corpus(root: pathlib.Path) -> tuple[list[str], list[str]]:
    corpus = root / "data" / "corpus"
    vn_syllables: set[str] = set()
    vn_dict = corpus / "vietnamese_dictionary.txt"
    if vn_dict.is_file():
        vn_syllables = {line.strip().lower() for line in vn_dict.read_text(encoding="utf-8").splitlines() if line.strip()}
    en_words: list[str] = []
    for name in ("english_exceptions.txt", "english_mangled.txt", "english_glued.txt"):
        p = corpus / name
        if p.is_file():
            for line in p.read_text(encoding="utf-8").splitlines():
                w = line.strip().lower()
                # Loại trừ âm tiết tiếng Việt để không làm mất dấu khi gõ từ trùng hình thức (vd: ban, can, an, to).
                if w and w.isascii() and len(w) >= 2 and w not in vn_syllables:
                    en_words.append(w)
    vn_pairs: list[str] = []
    for name in (
        "vietnamese_words.txt",
        "vietnamese_phrases.txt",
        "vietnamese_corpus.txt",
        "vietnamese_modern_phrases.txt",
    ):
        p = corpus / name
        if p.is_file():
            for line in p.read_text(encoding="utf-8").splitlines():
                clean = line.strip()
                if not clean or clean.startswith("#"):
                    continue
                if name == "vietnamese_corpus.txt":
                    if "|" not in clean:
                        continue
                    _, clean = clean.split("|", 1)
                parts = [
                    tok.strip(".,;:!?()\"'")
                    for tok in clean.replace("-", " ").replace("/", " ").split()
                ]
                for i in range(len(parts) - 1):
                    a, b = parts[i], parts[i + 1]
                    if a and b and a.isalpha() and b.isalpha():
                        vn_pairs.append(f"{pair_key(a)} {pair_key(b)}")
    return en_words, vn_pairs


def main() -> int:
    parser = argparse.ArgumentParser(description="Đóng gói tệp từ điển mở rộng rời envi.dict")
    parser.add_argument("--from-repo", action="store_true", help="Đóng gói trực tiếp toàn bộ kho data/corpus/ của dự án")
    parser.add_argument("--en", type=pathlib.Path, help="Tệp danh sách từ tiếng Anh (mỗi dòng 1 từ)")
    parser.add_argument("--vn-pairs", type=pathlib.Path, help="Tệp danh sách cặp từ ghép Việt (mỗi dòng: a b)")
    parser.add_argument("--out", type=pathlib.Path, help="Đường dẫn đầu ra envi.dict")
    parser.add_argument("--fp-rate", type=float, default=0.002, help="Tỷ lệ dương tính giả mục tiêu (mặc định 0.002)")
    parser.add_argument("--self-test", action="store_true", help="Chạy tự kiểm định dạng ENVIDICT v1")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    if not args.out:
        parser.error("Cần truyền --out <đường dẫn envi.dict> hoặc --self-test")
    if args.from_repo:
        root = pathlib.Path(__file__).resolve().parent.parent
        en_words, vn_pairs = load_repo_corpus(root)
    else:
        en_words = args.en.read_text(encoding="utf-8").splitlines() if args.en else []
        vn_pairs = args.vn_pairs.read_text(encoding="utf-8").splitlines() if args.vn_pairs else []
    blob = encode_sidecar(en_words, vn_pairs, args.fp_rate)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(blob)
    print(f"Đã tạo {args.out} ({len(blob):,} bytes, en={len(en_words):,}, vn_pairs={len(vn_pairs):,})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
