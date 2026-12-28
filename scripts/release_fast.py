#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""Phát hành nhanh EnVi trên Windows (mục tiêu <= 30 giây khi cache nóng).

Cách dùng:
  python scripts/release_fast.py --warm                     # Nạp sẵn cache ngoài repo (1 lần đầu)
  python scripts/release_fast.py patch "Mô tả thay đổi"     # Build + push + tạo Release trong <= 30s
  python scripts/release_fast.py 1.0.76 "Mô tả" --dry-run   # Đo thời gian build không push/publish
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

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))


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


def build_windows_fast(target_dir: pathlib.Path) -> pathlib.Path:
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(target_dir)
    run(["cargo", "build", "--release", "-p", "adapter-win", "--bin", "EnVi"], env=env)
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
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        zf.write(staged_exe, "EnVi.exe")
        for lic in ("LICENSE-MIT", "LICENSE-APACHE", "docs/legal/NOTICE"):
            p = ROOT / lic
            if p.exists():
                zf.write(p, p.name)
    assets.append(zip_path)

    iscc = find_iscc()
    if iscc:
        # Đóng gói luôn EnVi-Setup.exe cục bộ nếu máy đã cài Inno Setup 6.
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


def main() -> int:
    ap = argparse.ArgumentParser(description="Phát hành nhanh EnVi <= 30 giây trên Windows.")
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
        print(f"WARM_OK: Cache sẵn sàng tại {tdir} ({exe.stat().st_size // 1024} KB, {time.monotonic() - t0:.1f}s)")
        return 0

    if not args.spec or not args.message:
        ap.error("Cần truyền <patch|minor|major|X.Y.Z> và \"<mô tả>\" (hoặc --warm).")

    cargo = ROOT / "Cargo.toml"
    txt = cargo.read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"(\d+\.\d+\.\d+)"', txt, re.M)
    if not m:
        sys.exit("Không đọc được version từ Cargo.toml")
    cur_ver = m.group(1)
    new_ver = next_version(cur_ver, args.spec)
    tag = f"v{new_ver}"

    if args.dry_run:
        with tempfile.TemporaryDirectory(prefix="envi-fast-dry-") as tmp:
            exe = build_windows_fast(tdir)
            assets = stage_assets(exe, new_ver, pathlib.Path(tmp))
            names = ", ".join(p.name for p in assets)
            print(f"DRY_RUN_OK: {tag} [{names}] ({exe.stat().st_size // 1024} KB) trong {time.monotonic() - t0:.1f}s")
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

    # 1. Nâng phiên bản và đồng bộ toàn bộ 22 manifest (~1s).
    cargo.write_text(
        re.sub(r'^(version\s*=\s*")\d+\.\d+\.\d+(")', rf"\g<1>{new_ver}\g<2>", txt, count=1, flags=re.M),
        encoding="utf-8",
    )
    import autopilot  # noqa: PLC0415

    autopilot.auto_heal()

    # 2. Biên dịch tăng dần từ cache nóng ngoài repo (~5-10s) và đóng gói.
    with tempfile.TemporaryDirectory(prefix="envi-fast-rel-") as tmp:
        exe = build_windows_fast(tdir)
        assets = stage_assets(exe, new_ver, pathlib.Path(tmp))

        # 3. Commit, gắn tag và đẩy nguyên tử (--atomic).
        run(["git", "add", "-A"])
        run(["git", "commit", "-m", f"Phát hành EnVi {tag} ({args.message})"])
        run(["git", "tag", "-a", tag, "-m", f"EnVi {tag}"])
        run(["git", "push", "--atomic", "origin", "main", tag])

        # 4. Tạo GitHub Release ngay lập tức để người dùng Windows tải được trong <= 30s;
        #    GitHub Actions release.yml sẽ tự bổ sung x86/arm64/Setup/Linux/macOS + SHA256SUMS.sig sau ~75-90s.
        gh = find_gh()
        run([gh, "release", "create", tag, *[str(p) for p in assets], "--title", tag, "--generate-notes"])

    # Dọn __pycache__ phát sinh từ import autopilot để giữ repo sạch.
    shutil.rmtree(ROOT / "scripts" / "__pycache__", ignore_errors=True)
    elapsed = time.monotonic() - t0
    print(f"FAST_RELEASE_OK: EnVi {tag} đã lên GitHub Release trong {elapsed:.1f}s (CI đang tự gắn đủ 3 HĐH + chữ ký Ed25519).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
