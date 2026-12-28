#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""Phát hành siêu nhanh EnVi trên Windows (mục tiêu <= 10 giây khi cache nóng).

Cách dùng:
  python scripts/release_fast.py --warm                     # Nạp sẵn cache build ngoài repo (1 lần đầu)
  python scripts/release_fast.py patch "Mô tả thay đổi"     # Build + push song song + tạo Release trong <= 10s
  python scripts/release_fast.py 1.0.77 "Mô tả" --dry-run   # Đo thời gian build không push/publish
"""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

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
    return pathlib.Path(base) / "EnVi-build-cache-fast"


def find_gh() -> str:
    for c in (
        pathlib.Path(r"C:\Program Files\GitHub CLI\gh.exe"),
        pathlib.Path("/opt/homebrew/bin/gh"),
    ):
        if c.exists():
            return str(c)
    return shutil.which("gh") or "gh"


def find_iscc() -> str | None:
    for c in (
        pathlib.Path(r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe"),
        pathlib.Path(r"C:\Program Files\Inno Setup 6\ISCC.exe"),
    ):
        if c.exists():
            return str(c)
    return shutil.which("iscc")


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
    """Đồng bộ phiên bản thuần Python (~0,05s, không gọi subprocess ngoài)."""
    targets = [
        ("docs/index.html", r'"softwareVersion":\s*"[0-9]+\.[0-9]+\.[0-9]+"', f'"softwareVersion": "{ver}"'),
        ("docs/index.html", r"EnVi v[0-9]+\.[0-9]+\.[0-9]+", f"EnVi v{ver}"),
        ("docs/index.html", r"envi_wasm\.wasm\?v=[0-9]+\.[0-9]+\.[0-9]+", f"envi_wasm.wasm?v={ver}"),
        ("docs/index.html", r"\(v[0-9]+\.[0-9]+\.[0-9]+\)", f"(v{ver})"),
        ("docs/index.html", r"Phiên bản mới nhất: v[0-9]+\.[0-9]+\.[0-9]+", f"Phiên bản mới nhất: v{ver}"),
        ("docs/index.html", r"Latest release: v[0-9]+\.[0-9]+\.[0-9]+", f"Latest release: v{ver}"),
        ("macos/EnViMenuBarApp/Info.plist", r"<key>CFBundleShortVersionString</key>\s*<string>[0-9]+\.[0-9]+\.[0-9]+</string>", f"<key>CFBundleShortVersionString</key>\n    <string>{ver}</string>"),
        ("packaging/macos/ev.rb", r'version\s+"[0-9]+\.[0-9]+\.[0-9]+"', f'version "{ver}"'),
        ("packaging/windows/EnVi.iss", r'#define ENVI_VERSION "[0-9]+\.[0-9]+\.[0-9]+"', f'#define ENVI_VERSION "{ver}"'),
        ("packaging/windows/AppxManifest.xml", r'(?<!\w)Version="[0-9]+\.[0-9]+\.[0-9]+\.0"', f'Version="{ver}.0"'),
        ("packaging/windows/scoop/envi.json", r'"version":\s*"[0-9]+\.[0-9]+\.[0-9]+"', f'"version": "{ver}"'),
        ("packaging/windows/scoop/envi.json", r"/releases/download/v[0-9]+\.[0-9]+\.[0-9]+/", f"/releases/download/v{ver}/"),
        ("packaging/windows/winget/npst6.EnVi.yaml", r"PackageVersion:\s*[0-9]+\.[0-9]+\.[0-9]+", f"PackageVersion: {ver}"),
        ("packaging/windows/winget/npst6.EnVi.yaml", r"/releases/download/v[0-9]+\.[0-9]+\.[0-9]+/", f"/releases/download/v{ver}/"),
        ("packaging/linux/PKGBUILD", r"^pkgver=[0-9]+\.[0-9]+\.[0-9]+", f"pkgver={ver}"),
        ("packaging/linux/build_deb.sh", r'VERSION="[0-9]+\.[0-9]+\.[0-9]+"', f'VERSION="{ver}"'),
        ("packaging/linux/ev.xml", r"<version>[0-9]+\.[0-9]+\.[0-9]+</version>", f"<version>{ver}</version>"),
        ("packaging/linux/ibus-engine-ev", r'"[0-9]+\.[0-9]+\.[0-9]+",\s*\n(\s*"MIT)', f'"{ver}",\n\\1'),
        ("packaging/linux/ev_settings_data.py", r'^VERSION = "[0-9]+\.[0-9]+\.[0-9]+"', f'VERSION = "{ver}"'),
        ("packaging/linux/io.github.npst6.EV.metainfo.xml", r'release version="[0-9]+\.[0-9]+\.[0-9]+"', f'release version="{ver}"'),
        ("packaging/linux/snapcraft.yaml", r'version:\s*"[0-9]+\.[0-9]+\.[0-9]+"', f'version: "{ver}"'),
        ("packaging/android/build.gradle.kts", r'versionName\s*=\s*"[0-9]+\.[0-9]+\.[0-9]+"', f'versionName = "{ver}"'),
        ("packaging/ios/EnViOnboardingViewController.swift", r'\?\?\s*"[0-9]+\.[0-9]+\.[0-9]+"', f'?? "{ver}"'),
    ]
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

    # Đồng bộ luôn version các crate nội bộ trong Cargo.lock để chạy `cargo build --offline --locked`
    # song song với `git add/commit/push` mà không tranh chấp tệp.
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


def build_windows_fast(target_dir: pathlib.Path) -> pathlib.Path:
    """Biên dịch cực nhanh (~1,1s tăng dần) bằng hồ sơ phát hành nhanh; CI sẽ thay bằng bản tối ưu kích thước."""
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(target_dir)
    env["CARGO_PROFILE_RELEASE_LTO"] = "off"
    env["CARGO_PROFILE_RELEASE_CODEGEN_UNITS"] = "16"
    env["CARGO_PROFILE_RELEASE_OPT_LEVEL"] = "1"
    env["CARGO_PROFILE_RELEASE_INCREMENTAL"] = "true"
    run(["cargo", "build", "--release", "--offline", "--locked", "-p", "adapter-win", "--bin", "EnVi"], env=env)
    exe = target_dir / "release" / "EnVi.exe"
    if not exe.exists():
        sys.exit(f"Không tìm thấy tệp dựng tại {exe}")
    return exe


def stage_assets(exe: pathlib.Path, ver: str, stage: pathlib.Path) -> list[pathlib.Path]:
    assets: list[pathlib.Path] = []
    staged_exe = stage / "EnVi.exe"
    shutil.copy2(exe, staged_exe)
    assets.append(staged_exe)

    zip_path = stage / "EnVi-windows-x64.zip"
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=1) as zf:
        zf.write(staged_exe, "EnVi.exe")
        for lic in ("LICENSE-MIT", "LICENSE-APACHE", "docs/legal/NOTICE"):
            p = ROOT / lic
            if p.exists():
                zf.write(p, p.name)
    assets.append(zip_path)

    iscc = find_iscc()
    if iscc:
        win64_dir = ROOT / "dist" / "EnVi-windows-x64"
        win64_dir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(staged_exe, win64_dir / "EnVi.exe")
        res = run([iscc, "/Q", f"/DENVI_VERSION={ver}", "packaging/windows/EnVi.iss"], check=False)
        setup_exe = ROOT / "dist" / "EnVi-Setup.exe"
        if res.returncode == 0 and setup_exe.exists():
            dst_setup = stage / "EnVi-Setup.exe"
            shutil.copy2(setup_exe, dst_setup)
            assets.append(dst_setup)
        shutil.rmtree(ROOT / "dist", ignore_errors=True)
    return assets


def git_commit_tag_push(tag: str, message: str) -> None:
    run(["git", "add", "-A"])
    run(["git", "commit", "-q", "-m", f"Phát hành EnVi {tag} ({message})"])
    run(["git", "tag", "-a", tag, "-m", f"EnVi {tag}"])
    run(["git", "push", "--atomic", "origin", "main", tag])


def main() -> int:
    ap = argparse.ArgumentParser(description="Phát hành siêu nhanh EnVi <= 10 giây trên Windows.")
    ap.add_argument("spec", nargs="?", help="patch | minor | major | X.Y.Z")
    ap.add_argument("message", nargs="?", help="Mô tả commit tiếng Việt")
    ap.add_argument("--warm", action="store_true", help="Nạp sẵn cache build ngoài repo")
    ap.add_argument("--dry-run", action="store_true", help="Chỉ build + đóng gói thử để đo thời gian")
    args = ap.parse_args()

    t0 = time.monotonic()
    tdir = cache_dir()
    tdir.mkdir(parents=True, exist_ok=True)

    if args.warm:
        exe = build_windows_fast(tdir)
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
            exe = build_windows_fast(tdir)
            assets = stage_assets(exe, new_ver, pathlib.Path(tmp))
            names = ", ".join(p.name for p in assets)
            print(f"DRY_RUN_OK: {tag} [{names}] ({exe.stat().st_size // 1024} KB) trong {time.monotonic() - t0:.2f}s")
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

    # 1. Nâng phiên bản + đồng bộ 22 manifest & Cargo.lock thuần Python (~0,05s).
    cargo.write_text(
        re.sub(r'^(version\s*=\s*")\d+\.\d+\.\d+(")', rf"\g<1>{new_ver}\g<2>", txt, count=1, flags=re.M),
        encoding="utf-8",
    )
    sync_manifests_fast(new_ver)

    # 2. Chạy SONG SONG biên dịch tăng dần (~1,1s) và git commit/tag/push (~3s).
    with tempfile.TemporaryDirectory(prefix="envi-fast-rel-") as tmp:
        stage = pathlib.Path(tmp)
        with ThreadPoolExecutor(max_workers=2) as pool:
            f_build = pool.submit(lambda: stage_assets(build_windows_fast(tdir), new_ver, stage))
            f_git = pool.submit(git_commit_tag_push, tag, args.message)
            assets = f_build.result()
            f_git.result()

        # 3. Tạo GitHub Release ngay lập tức (~3-4s); CI sẽ tự gắn tiếp 3 HĐH + chữ ký Ed25519 sau ~90s.
        gh = find_gh()
        run([gh, "release", "create", tag, *[str(p) for p in assets], "--title", tag, "--generate-notes"])

    elapsed = time.monotonic() - t0
    print(f"FAST_RELEASE_OK: EnVi {tag} đã lên GitHub Release trong {elapsed:.1f}s (CI đang tự gắn đủ 3 HĐH + chữ ký Ed25519).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
