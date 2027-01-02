#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""One-command end-to-end release automation for EnVi.

Usage:
  python3 scripts/release.py patch "Mô tả thay đổi"
  python3 scripts/release.py minor "Mô tả thay đổi"
  python3 scripts/release.py 1.2.0 "Mô tả thay đổi"
"""

from __future__ import annotations

import hashlib
import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
# Các tệp bắt buộc đủ cả 3 nền tảng trước khi ký SHA256SUMS.sig.
REQUIRED_ASSETS = (
    "EnVi-Setup.exe",
    "EnVi-macos-arm64.dmg",
    "EnVi-linux-x86_64.tar.gz",
    "EnVi-linux-x86_64.deb",
    "SHA256SUMS.txt",
)


def find_bash() -> str:
    # Trên Windows ưu tiên Git Bash trước shutil.which (tránh dính WSL System32\bash.exe thiếu cargo).
    if sys.platform == "win32":
        for c in (
            pathlib.Path(r"C:\Program Files\Git\bin\bash.exe"),
            pathlib.Path(r"C:\Program Files\Git\usr\bin\bash.exe"),
        ):
            if c.exists():
                return str(c)
    return shutil.which("bash") or "bash"


def find_gh() -> str:
    # Tìm GitHub CLI trên macOS (Homebrew), Linux và Windows (winget).
    for c in (
        pathlib.Path("/opt/homebrew/bin/gh"),
        pathlib.Path(r"C:\Program Files\GitHub CLI\gh.exe"),
    ):
        if c.exists():
            return str(c)
    return shutil.which("gh") or "gh"


def run(
    cmd: list[str],
    check: bool = True,
    env: dict[str, str] | None = None,
) -> subprocess.CompletedProcess[str]:
    print(f"==> {' '.join(cmd)}")
    return subprocess.run(cmd, cwd=ROOT, text=True, encoding="utf-8", errors="replace", check=check, env=env)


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
    sys.exit(f"Invalid version spec '{spec}' (use patch|minor|major|X.Y.Z)")


def release_workflow_finished(gh: str, tag: str) -> bool:
    """CI của thẻ này đã chạy xong hẳn chưa (không còn job nào có thể ghi vào release)."""
    runs = subprocess.run(
        [gh, "run", "list", "--repo", "npst6/EnVi", "--workflow", "release.yml", "--branch", tag,
         "--json", "status", "--jq", ".[].status"],
        cwd=ROOT, text=True, encoding="utf-8", errors="replace", capture_output=True, check=False,
    )
    states = runs.stdout.split()
    return runs.returncode == 0 and bool(states) and all(s == "completed" for s in states)


def main() -> int:
    if len(sys.argv) < 3:
        sys.exit('Usage: python3 scripts/release.py <patch|minor|major|X.Y.Z> "<commit message>"')

    spec, msg = sys.argv[1], sys.argv[2]
    cargo = ROOT / "Cargo.toml"
    txt = cargo.read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"(\d+\.\d+\.\d+)"', txt, re.M)
    if not m:
        sys.exit("Could not read workspace version from Cargo.toml")
    cur_ver = m.group(1)
    new_ver = next_version(cur_ver, spec)
    print(f"==> Releasing EnVi v{cur_ver} -> v{new_ver}")

    # Kiểm tra khả năng ký phát hành: ưu tiên khóa local nếu có, không thì dùng GitHub Secret `ENVI_SIGNING_KEY_PEM`
    # để bất kỳ máy nào đã `gh auth login` đều deploy được ngay mà không cần mang theo khóa riêng.
    gh = find_gh()
    local_key_ok = (
        subprocess.run(
            [sys.executable, "scripts/sign-release.py", "--check-key"],
            cwd=ROOT,
            capture_output=True,
            check=False,
        ).returncode
        == 0
    )
    ci_secret_ok = False
    if not local_key_ok:
        sec = subprocess.run(
            [gh, "secret", "list", "--repo", "npst6/EnVi"],
            cwd=ROOT,
            text=True,
            encoding="utf-8",
            errors="replace",
            capture_output=True,
            check=False,
        )
        ci_secret_ok = sec.returncode == 0 and "ENVI_SIGNING_KEY_PEM" in sec.stdout
        if not ci_secret_ok:
            sys.exit(
                "Thiếu cả khóa cục bộ (~/.vnkey-signing/update.key) lẫn GitHub Secret ENVI_SIGNING_KEY_PEM.\n"
                "Hãy chạy `python scripts/bootstrap-dev.py` để kiểm tra môi trường deploy."
            )
        print("==> Using GitHub Actions Secret ENVI_SIGNING_KEY_PEM for automated Ed25519 signing.")
    else:
        print("==> Local Ed25519 signing key verified (CI Secret also supported).")

    # Đảm bảo cây làm việc sạch và đang đứng trên nhánh main trước khi nâng phiên bản
    dirty = subprocess.run(
        ["git", "status", "--porcelain"], cwd=ROOT, text=True, capture_output=True, check=True
    ).stdout.strip()
    if dirty:
        sys.exit("Cây làm việc đang có thay đổi chưa commit (`git status --porcelain`). Hãy commit/stash trước khi phát hành.")
    branch = subprocess.run(
        ["git", "rev-parse", "--abbrev-ref", "HEAD"], cwd=ROOT, text=True, capture_output=True, check=True
    ).stdout.strip()
    if branch != "main":
        sys.exit(f"Chỉ cho phép phát hành từ nhánh `main` (hiện tại: `{branch}`).")

    # 1. Cập nhật phiên bản nguồn gốc trong Cargo.toml
    cargo.write_text(
        re.sub(r'^(version\s*=\s*")\d+\.\d+\.\d+(")', rf"\g<1>{new_ver}\g<2>", txt, count=1, flags=re.M),
        encoding="utf-8",
    )

    # 1b. Dựng lại WebAssembly cho trang gõ thử để web luôn khớp 100% bộ lõi vừa phát hành.
    run(["cargo", "build", "--release", "--target", "wasm32-unknown-unknown", "-p", "envi-wasm"])
    wasm_src = ROOT / "target" / "wasm32-unknown-unknown" / "release" / "envi_wasm.wasm"
    if wasm_src.exists():
        shutil.copy2(wasm_src, ROOT / "docs" / "envi_wasm.wasm")

    # 2. Chạy Autopilot (đồng bộ manifest, UTF-8 BOM, fmt, README, 14 lá chắn, 10 cổng verify.sh)
    run([sys.executable, "scripts/autopilot.py", "--fix"])

    # 3. Run 7-mutant core invariant suite
    run([find_bash(), "scripts/mutate-core.sh"])

    # 4. On macOS, rebuild & quietly install /Applications/EnVi.app + build local DMG
    #    (so macOS release assets upload immediately even when GitHub's macos-15 queue is congested)
    staged_dmgs: list[pathlib.Path] = []
    tmp_dmg_dir: pathlib.Path | None = None
    if platform.system() == "Darwin":
        # Luôn dựng bản Universal (arm64 + x86_64) và đóng gói đủ 2 DMG arm64 + x86_64.
        build_env = os.environ.copy()
        build_env["UNIVERSAL"] = "1"
        run(["./macos/EnViMenuBarApp/build_menubar_app.sh"], env=build_env)
        for arch in ("arm64", "x86_64"):
            dmg_env = os.environ.copy()
            dmg_env["MACOS_ARCH"] = arch
            run(["./packaging/macos/build_dmg.sh"], env=dmg_env)
        dmgs = sorted((ROOT / "dist").glob("EnVi-macos-*.dmg"))
        if dmgs:
            tmp_dmg_dir = pathlib.Path(tempfile.mkdtemp(prefix="vnkey-dmg-"))
            for dmg in dmgs:
                dst_dmg = tmp_dmg_dir / dmg.name
                shutil.copy2(dmg, dst_dmg)
                staged_dmgs.append(dst_dmg)
        subprocess.run(["pkill", "-x", "EnVi"], check=False)
        time.sleep(0.4)
        dst = pathlib.Path("/Applications/EnVi.app")
        if dst.exists():
            shutil.rmtree(dst)
        shutil.copytree(ROOT / "dist" / "EnVi.app", dst)
        run(["touch", str(dst)], check=False)
        run(
            [
                "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister",
                "-f",
                str(dst),
            ],
            check=False,
        )
        run(["open", "-g", str(dst)], check=False)

    # 5. Clean local build artifacts so repo stays lean
    for d in ("target", "dist"):
        p = ROOT / d
        if p.exists():
            shutil.rmtree(p)

    # 6. Commit, tag & push nguyên tử (--atomic) để tag không bao giờ lên nếu main bị từ chối
    run(["git", "add", "-A"])
    run(["git", "commit", "-m", f"{msg} (v{new_ver})"])
    run(["git", "tag", "-a", f"v{new_ver}", "-m", f"EnVi v{new_ver}"])
    run(["git", "push", "--atomic", "origin", "main", f"v{new_ver}"])

    # 7. Chờ GitHub Release: trên macOS (khi có khóa local) gắn đủ DMG cục bộ; các máy khác đợi CI dựng + ký đủ 3 hệ
    tag = f"v{new_ver}"
    if staged_dmgs and tmp_dmg_dir and local_key_ok:
        names = ", ".join(p.name for p in staged_dmgs)
        print(f"==> Waiting for GitHub Release {tag} (Windows + Linux) to auto-attach {names}...")
        try:
            attached = False
            for _ in range(90):
                probe = subprocess.run(
                    [gh, "release", "view", tag, "--repo", "npst6/EnVi", "--json", "assets", "--jq", ".assets[].name"],
                    cwd=ROOT,
                    text=True,
                    encoding="utf-8",
                    errors="replace",
                    capture_output=True,
                    check=False,
                )
                # Một thời điểm chỉ một nơi ghi SHA256SUMS (02/01/2027): job attach-late-assets của CI
                # cũng tải về, sửa rồi tải lên. Ghi cùng lúc thì bên ghi sau xóa mất dòng của bên kia.
                if (
                    probe.returncode == 0
                    and "SHA256SUMS.txt" in probe.stdout.splitlines()
                    and release_workflow_finished(gh, tag)
                ):
                    sums_path = tmp_dmg_dir / "SHA256SUMS.txt"
                    run(
                        [gh, "release", "download", tag, "--repo", "npst6/EnVi", "-p", "SHA256SUMS.txt", "-D", str(tmp_dmg_dir), "--clobber"],
                        check=False,
                    )
                    dmg_names = {p.name for p in staged_dmgs}
                    lines = [
                        ln for ln in (sums_path.read_text(encoding="utf-8").splitlines() if sums_path.exists() else [])
                        if not any(ln.endswith(f" {n}") or ln.endswith(f" *{n}") for n in dmg_names)
                    ]
                    for dmg in staged_dmgs:
                        digest = hashlib.sha256(dmg.read_bytes()).hexdigest()
                        lines.append(f"{digest}  {dmg.name}")
                    sums_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
                    run(
                        [gh, "release", "upload", tag, "--repo", "npst6/EnVi", *[str(p) for p in staged_dmgs], str(sums_path), "--clobber"],
                        check=True,
                    )
                    print(f"==> Auto-attached {names} + SHA256SUMS.txt to {tag}.")
                    attached = True
                    break
                time.sleep(8)
            if not attached:
                sys.stderr.write(f"ERROR: Timed out waiting for GitHub Release {tag} (SHA256SUMS.txt).\n")
                return 1
        finally:
            shutil.rmtree(tmp_dmg_dir, ignore_errors=True)
    else:
        print(f"==> Waiting for GitHub Release {tag} (Windows + Linux + macOS) before auto-signing...")
        ready = False
        for attempt in range(1, 121):
            probe = subprocess.run(
                [gh, "release", "view", tag, "--repo", "npst6/EnVi", "--json", "assets", "--jq", ".assets[].name"],
                cwd=ROOT,
                text=True,
                encoding="utf-8",
                errors="replace",
                capture_output=True,
                check=False,
            )
            present = set(probe.stdout.splitlines()) if probe.returncode == 0 else set()
            expected_assets = [*REQUIRED_ASSETS, "SHA256SUMS.sig"] if not local_key_ok else list(REQUIRED_ASSETS)
            missing = [a for a in expected_assets if a not in present]
            if not missing:
                print(f"==> All release assets ready on {tag}.")
                ready = True
                break
            if attempt == 1 or attempt % 4 == 0:
                print(f"    [{attempt * 15}s] Waiting for: {', '.join(missing)}")
            time.sleep(15)
        if not ready:
            sys.stderr.write(f"ERROR: Timed out waiting for GitHub Release {tag} assets.\n")
            return 1

    # 8. Ký SHA256SUMS.sig nếu CI chưa tự ký (hoặc sau khi máy Mac vừa gắn DMG cục bộ đè lên SHA256SUMS.txt)
    sig_check = subprocess.run(
        [gh, "release", "view", tag, "--repo", "npst6/EnVi", "--json", "assets", "--jq", ".assets[].name"],
        cwd=ROOT,
        text=True,
        encoding="utf-8",
        errors="replace",
        capture_output=True,
        check=False,
    )
    has_sig = sig_check.returncode == 0 and "SHA256SUMS.sig" in sig_check.stdout.splitlines()
    if (staged_dmgs and local_key_ok) or (not has_sig and local_key_ok):
        run([sys.executable, "scripts/sign-release.py", tag])
    elif not has_sig:
        sys.stderr.write(f"ERROR: SHA256SUMS.sig missing on {tag} and no local key available.\n")
        return 1

    # Thẻ v* chỉ ra bản thử (02/01/2027): người dùng chỉ nhận sau khi chủ dự án gõ thật rồi nâng bản.
    print(f"RELEASE_OK: EnVi v{new_ver} là BẢN THỬ, đủ tệp và chữ ký.")
    print(f"Gõ thật xong thì chạy: python3 scripts/promote-release.py v{new_ver} --da-go mac,win,linux")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
