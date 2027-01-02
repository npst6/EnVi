#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""Phát hành siêu tốc EnVi trên Windows (mục tiêu ~5 giây khi cache nóng).

Cách dùng:
  python scripts/release_fast.py --warm                     # Nạp sẵn cache build ngoài repo (1 lần đầu)
  python scripts/release_fast.py patch "Mô tả thay đổi"     # Đóng gói từ cache nóng + push + tạo Release ~5s
  python scripts/release_fast.py 1.0.79 "Mô tả" --dry-run   # Đo thời gian build + nén không push/publish
"""

from __future__ import annotations

import argparse
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from version_targets import version_targets  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parent.parent

WORKSPACE_CRATES = (
    "ime-protocol",
    "core-ime",
    "envi-runtime",
    "diag-harness",
    "adapter-mac",
    "adapter-win",
    "adapter-linux",
    "adapter-mobile",
    "envi-wasm",
)


def cache_dir() -> pathlib.Path:
    base = os.environ.get("LOCALAPPDATA") or tempfile.gettempdir()
    return pathlib.Path(base) / "EnVi-build-cache"


def find_gh() -> str:
    for c in (
        pathlib.Path(r"C:\Program Files\GitHub CLI\gh.exe"),
        pathlib.Path("/opt/homebrew/bin/gh"),
    ):
        if c.exists():
            return str(c)
    return shutil.which("gh") or "gh"


def next_version(current: str, spec: str) -> str:
    if re.fullmatch(r"\d+\.\d+\.\d+", spec):
        return spec
    major, minor, patch = (int(x) for x in current.split("."))
    if spec == "major":
        return f"{major + 1}.0.0"
    if spec == "minor":
        return f"{major}.{minor + 1}.0"
    if spec == "patch":
        return f"{major}.{minor}.{patch + 1}"
    sys.exit(f"Phiên bản không hợp lệ '{spec}' (dùng patch|minor|major|X.Y.Z)")


def run(cmd: list[str], env: dict[str, str] | None = None, check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=ROOT, text=True, encoding="utf-8", errors="replace", env=env, check=check)


def sync_manifests_fast(ver: str) -> int:
    """Đồng bộ phiên bản thuần Python (~0,04s, không gọi subprocess ngoài)."""
    targets = version_targets(ver)
    by_file: dict[str, list[tuple[str, str]]] = {}
    for rel, pat, repl in targets:
        by_file.setdefault(rel, []).append((pat, repl))
    synced = 0
    for rel, rules in by_file.items():
        p = ROOT / rel
        if not p.exists():
            continue
        raw = p.read_bytes()
        has_bom = raw.startswith(b"\xef\xbb\xbf")
        txt = raw[3:].decode("utf-8") if has_bom else raw.decode("utf-8")
        new_txt = txt
        for pat, repl in rules:
            new_txt = re.sub(pat, repl, new_txt, flags=re.M)
        if new_txt != txt:
            p.write_bytes((b"\xef\xbb\xbf" if has_bom else b"") + new_txt.encode("utf-8"))
            synced += 1

    lock_path = ROOT / "Cargo.lock"
    if lock_path.exists():
        ltxt = lock_path.read_text(encoding="utf-8")
        new_ltxt = ltxt
        for crate in WORKSPACE_CRATES:
            new_ltxt = re.sub(
                rf'(name = "{re.escape(crate)}"\r?\nversion = ")[0-9]+\.[0-9]+\.[0-9]+(")',
                rf"\g<1>{ver}\g<2>",
                new_ltxt,
            )
        if new_ltxt != ltxt:
            lock_path.write_text(new_ltxt, encoding="utf-8")
            synced += 1
    return synced


def build_windows_warm(target_dir: pathlib.Path) -> pathlib.Path:
    """Dựng bản opt-level=z (~430 KB zip) từ cache ngoài repo."""
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(target_dir)
    run(["cargo", "build", "--release", "--offline", "-q", "-p", "adapter-win", "--bin", "EnVi"], env=env)
    exe = target_dir / "release" / "EnVi.exe"
    if not exe.exists():
        sys.exit(f"Không tìm thấy tệp dựng tại {exe}")
    return exe


def make_zip(exe: pathlib.Path, stage: pathlib.Path) -> pathlib.Path:
    zip_path = stage / "EnVi-windows-x64.zip"
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=1) as zf:
        zf.write(exe, "EnVi.exe")
        for lic in ("LICENSE-MIT", "LICENSE-APACHE", "docs/legal/NOTICE"):
            p = ROOT / lic
            if p.exists():
                zf.write(p, p.name)
    return zip_path


def run_verify() -> None:
    """Chạy bộ kiểm nhanh trước khi đẩy; hỏng thì dừng phát hành."""
    if os.name == "nt":
        run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "scripts/verify.ps1"])
    else:
        run(["bash", "scripts/verify.sh", "--fast"])


def prepare_release(cargo: pathlib.Path, new_ver: str, sync, verify, build):
    """Nâng phiên bản, kiểm, rồi mới dựng exe. Hỏng ở bước nào thì trả Cargo.toml về như cũ.

    Trước 02/01/2027 exe được dựng trước khi nâng phiên bản nên mang số cũ, và không có bước kiểm nào.
    """
    old = cargo.read_text(encoding="utf-8")
    cargo.write_text(
        re.sub(r'^(version\s*=\s*")\d+\.\d+\.\d+(")', rf"\g<1>{new_ver}\g<2>", old, count=1, flags=re.M),
        encoding="utf-8",
    )
    try:
        sync(new_ver)
        verify()
        return build()
    except BaseException:
        cargo.write_text(old, encoding="utf-8")
        raise


def self_test() -> int:
    with tempfile.TemporaryDirectory(prefix="envi-fast-test-") as tmp:
        cargo = pathlib.Path(tmp) / "Cargo.toml"
        cargo.write_text('[workspace.package]\nversion = "1.2.3"\n', encoding="utf-8")
        order: list[str] = []

        def build() -> str:
            order.append("build")
            return cargo.read_text(encoding="utf-8")

        seen = prepare_release(cargo, "1.2.4", lambda v: order.append("sync"), lambda: order.append("verify"), build)
        assert order == ["sync", "verify", "build"], order
        assert 'version = "1.2.4"' in seen, "exe phải được dựng sau khi nâng phiên bản"

        def broken_verify() -> None:
            raise RuntimeError("verify đỏ")

        built: list[str] = []
        try:
            prepare_release(cargo, "1.2.5", lambda v: None, broken_verify, lambda: built.append("build"))
        except RuntimeError:
            pass
        assert not built, "verify đỏ thì không được dựng"
        assert 'version = "1.2.4"' in cargo.read_text(encoding="utf-8"), "verify đỏ phải trả lại phiên bản cũ"
    print("RELEASE_FAST_SELF_TEST_OK")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="Phát hành siêu tốc EnVi ~5 giây trên Windows.")
    ap.add_argument("spec", nargs="?", help="patch | minor | major | X.Y.Z")
    ap.add_argument("message", nargs="?", help="Mô tả commit tiếng Việt")
    ap.add_argument("--warm", action="store_true", help="Nạp sẵn cache build ngoài repo")
    ap.add_argument("--dry-run", action="store_true", help="Chỉ build + nén thử để đo thời gian")
    ap.add_argument("--self-test", action="store_true", help="Tự kiểm thứ tự nâng phiên bản, kiểm, dựng")
    args = ap.parse_args()
    if args.self_test:
        return self_test()

    t0 = time.monotonic()
    tdir = cache_dir()
    tdir.mkdir(parents=True, exist_ok=True)

    if args.warm:
        exe = build_windows_warm(tdir)
        print(f"WARM_OK: Cache sẵn sàng tại {tdir} ({exe.stat().st_size // 1024} KB, {time.monotonic() - t0:.2f}s)")
        return 0

    if not args.spec or not args.message:
        ap.error('Cần truyền <patch|minor|major|X.Y.Z> và "<mô tả>" (hoặc --warm).')

    cargo = ROOT / "Cargo.toml"
    txt = cargo.read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"(\d+\.\d+\.\d+)"', txt, re.M)
    if not m:
        sys.exit("Không đọc được version từ Cargo.toml")
    new_ver = next_version(m.group(1), args.spec)
    tag = f"v{new_ver}"

    if args.dry_run:
        with tempfile.TemporaryDirectory(prefix="envi-fast-dry-") as tmp:
            exe = build_windows_warm(tdir)
            z = make_zip(exe, pathlib.Path(tmp))
            print(f"DRY_RUN_OK: {tag} [{z.name} {z.stat().st_size // 1024} KB] trong {time.monotonic() - t0:.2f}s")
        return 0

    dirty = subprocess.run(
        ["git", "status", "--porcelain"], cwd=ROOT, text=True, capture_output=True, check=True
    ).stdout.strip()
    if dirty:
        sys.exit("Cây làm việc chưa sạch (`git status --porcelain`). Hãy commit/stash trước.")
    branch = subprocess.run(
        ["git", "rev-parse", "--abbrev-ref", "HEAD"], cwd=ROOT, text=True, capture_output=True, check=True
    ).stdout.strip()
    if branch != "main":
        sys.exit(f"Chỉ phát hành từ nhánh `main` (hiện tại: `{branch}`).")

    # 1. Nâng phiên bản + đồng bộ manifest, chạy bộ kiểm nhanh, rồi mới dựng exe để exe mang đúng số mới.
    with tempfile.TemporaryDirectory(prefix="envi-fast-rel-") as tmp:
        try:
            exe = prepare_release(cargo, new_ver, sync_manifests_fast, run_verify, lambda: build_windows_warm(tdir))
        except BaseException:
            # Cây làm việc sạch trước khi chạy nên trả mọi manifest đã đồng bộ về như cũ.
            run(["git", "checkout", "--", "."], check=False)
            raise
        zip_path = make_zip(exe, pathlib.Path(tmp))
        t_build = time.monotonic() - t0

        # 2. Commit + push nguyên tử.
        t_git0 = time.monotonic()
        run(["git", "add", "-A"])
        run(["git", "commit", "-q", "-m", f"Phát hành EnVi {tag} ({args.message})"])
        run(["git", "tag", "-a", tag, "-m", f"EnVi {tag}"])
        run(["git", "push", "-q", "--atomic", "origin", "main", tag])
        t_git = time.monotonic() - t_git0

        # 3. Tạo GitHub Release + tải 1 tệp zip ~430 KB (bỏ --generate-notes để giảm RTT).
        t_rel0 = time.monotonic()
        gh = find_gh()
        run([
            gh, "release", "create", tag, str(zip_path),
            "--title", f"EnVi {tag}",
            "--notes", f"{args.message}\n\n_(CI đang tự bổ sung EnVi-Setup.exe, x86/arm64, Linux, macOS và chữ ký Ed25519.)_",
            # Bản thử: chưa đủ tệp, chưa gõ thật nên không được thành releases/latest (02/01/2027).
            "--prerelease", "--latest=false",
        ])
        t_rel = time.monotonic() - t_rel0

    elapsed = time.monotonic() - t0
    print(
        f"FAST_RELEASE_OK: EnVi {tag} (bản thử, nâng bằng scripts/promote-release.py) lên GitHub trong {elapsed:.2f}s "
        f"(build+zip={t_build:.2f}s, git+push={t_git:.2f}s, gh_release={t_rel:.2f}s)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
