#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""Nâng một bản thử (prerelease) thành bản ổn định mà tự cập nhật và trang tải sẽ lấy.

    python3 scripts/promote-release.py vX.Y.Z --da-go mac,win,linux

Vì sao (chủ dự án chốt 02/01/2027): thẻ v* chỉ ra bản thử; máy người dùng hỏi
github.com/.../releases/latest, nơi GitHub không bao giờ trả bản thử. Chỉ sau khi đã gõ thật
trên từng hệ điều hành, lệnh này mới kiểm đủ tệp, kiểm chữ ký Ed25519, kiểm SHA-256 rồi gắn
nhãn mới nhất. Linux được tính là đã gõ khi job gõ qua IBus thật của thẻ đó xanh.
"""

from __future__ import annotations

import base64
import hashlib
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPO = "npst6/EnVi"
PLATFORMS = ("mac", "win", "linux")
# Thiếu một tệp là link tải trên trang chủ 404 và trình cập nhật của hệ đó đứng im.
REQUIRED = (
    "EnVi-Setup.exe",
    "EnVi-windows-x64.zip",
    "EnVi-macos-arm64.dmg",
    "EnVi-macos-x86_64.dmg",
    "EnVi-linux-x86_64.tar.gz",
    "EnVi-linux-x86_64.deb",
    "SHA256SUMS.txt",
    "SHA256SUMS.sig",
)
TAG_RE = re.compile(r"^v[0-9]+\.[0-9]+\.[0-9]+$")
# Tiền tố DER cố định của khóa công khai Ed25519 (RFC 8410), theo sau là 32 byte khóa.
ED25519_SPKI_PREFIX = bytes.fromhex("302a300506032b6570032100")


def missing_assets(present: set[str]) -> list[str]:
    return [name for name in REQUIRED if name not in present]


def untested(da_go: str) -> list[str]:
    """Hệ điều hành chưa được xác nhận gõ thật; tên lạ cũng báo để không gõ nhầm mà lọt."""
    named = {p.strip().lower() for p in da_go.split(",") if p.strip()}
    return [p for p in PLATFORMS if p not in named] + sorted(named - set(PLATFORMS))


def wrong_hashes(sums_text: str, digests: dict[str, str]) -> list[str]:
    """Tệp có trong release nhưng SHA-256 không khớp hoặc không có dòng trong SHA256SUMS."""
    listed = {}
    for line in sums_text.splitlines():
        parts = line.split()
        if len(parts) == 2:
            listed[parts[1].lstrip("*")] = parts[0].lower()
    return sorted(name for name, digest in digests.items() if listed.get(name) != digest.lower())


# Gói của trình quản lý gói (Homebrew, AUR, winget) trước 02/01/2027 ghi "không kiểm" hoặc chuỗi giữ
# chỗ. SHA chỉ có sau khi CI dựng xong, nên bước nâng bản ổn định là nơi điền: lúc này tệp đã được
# kiểm chữ ký và đã gõ thật. Từ lúc nâng số phiên bản tới lúc nâng bản ổn định, gói trỏ vào bản thử
# với SHA cũ nên cài sẽ báo sai mã, đúng ý: bản thử không dành cho người dùng thường.
PACKAGING = ("packaging/macos/ev.rb", "packaging/linux/PKGBUILD", "packaging/windows/winget/npst6.EnVi.yaml")
CASK_SHA = re.compile(r'^(\s*)sha256 (?::no_check|arm:\s*"[0-9a-f]{64}",\s*intel:\s*"[0-9a-f]{64}")[ \t]*\n', re.M)


def packaging_with_hashes(sums_text: str, texts: dict[str, str]) -> dict[str, str]:
    """Trả về nội dung mới của các tệp đóng gói có SHA-256 thật; tệp thiếu mã thì giữ nguyên."""
    listed = {}
    for line in sums_text.splitlines():
        parts = line.split()
        if len(parts) == 2 and re.fullmatch(r"[0-9a-fA-F]{64}", parts[0]):
            listed[parts[1].lstrip("*")] = parts[0].lower()
    out = dict(texts)
    arm, intel = listed.get("EnVi-macos-arm64.dmg"), listed.get("EnVi-macos-x86_64.dmg")
    if arm and intel and "packaging/macos/ev.rb" in out:
        out["packaging/macos/ev.rb"] = CASK_SHA.sub(
            lambda m: f'{m.group(1)}sha256 arm: "{arm}", intel: "{intel}"\n', out["packaging/macos/ev.rb"], count=1
        )
    pkg = out.get("packaging/linux/PKGBUILD")
    if pkg is not None:
        for arch, name in (("x86_64", "EnVi-linux-x86_64.tar.gz"), ("aarch64", "EnVi-linux-aarch64.tar.gz")):
            if name in listed:
                pkg = re.sub(rf"^sha256sums_{arch}=\('[^']*'\)", f"sha256sums_{arch}=('{listed[name]}')", pkg, flags=re.M)
        out["packaging/linux/PKGBUILD"] = pkg
    setup = listed.get("EnVi-Setup.exe")
    if setup and "packaging/windows/winget/npst6.EnVi.yaml" in out:
        out["packaging/windows/winget/npst6.EnVi.yaml"] = re.sub(
            r"InstallerSha256: \S+", f"InstallerSha256: {setup.upper()}", out["packaging/windows/winget/npst6.EnVi.yaml"]
        )
    return out


def public_key_pem(update_rs: str) -> str:
    found = re.search(r"UPDATE_PUBLIC_KEY:\s*\[u8;\s*32\]\s*=\s*\[(.*?)\];", update_rs, re.S)
    if found is None:
        raise ValueError("không đọc được UPDATE_PUBLIC_KEY")
    key = bytes(int(x, 16) for x in re.findall(r"0x([0-9a-fA-F]{2})", found.group(1)))
    if len(key) != 32:
        raise ValueError("UPDATE_PUBLIC_KEY không đủ 32 byte")
    body = base64.b64encode(ED25519_SPKI_PREFIX + key).decode("ascii")
    return f"-----BEGIN PUBLIC KEY-----\n{body}\n-----END PUBLIC KEY-----\n"


def self_test() -> None:
    assert missing_assets(set(REQUIRED)) == []
    assert missing_assets(set(REQUIRED) - {"SHA256SUMS.sig"}) == ["SHA256SUMS.sig"]
    assert untested("mac,win,linux") == []
    assert untested("mac, WIN") == ["linux"]
    assert untested("") == list(PLATFORMS)
    assert untested("mac,win,linux,ios") == ["ios"]
    good = hashlib.sha256(b"a").hexdigest()
    sums = f"{good}  a.exe\n{good} *b.dmg\n"
    assert wrong_hashes(sums, {"a.exe": good, "b.dmg": good}) == []
    assert wrong_hashes(sums, {"a.exe": "0" * 64}) == ["a.exe"]
    assert wrong_hashes(sums, {"c.deb": good}) == ["c.deb"]
    rs = "pub const UPDATE_PUBLIC_KEY: [u8; 32] = [" + "0x01, " * 32 + "];"
    pem = public_key_pem(rs)
    assert base64.b64decode(pem.splitlines()[1]) == ED25519_SPKI_PREFIX + b"\x01" * 32
    try:
        public_key_pem("khong co khoa")
    except ValueError:
        pass
    else:
        raise AssertionError("thiếu khóa mà không báo")
    before = {
        "packaging/macos/ev.rb": '  version "1.0.0"\n  sha256 :no_check\n\n  url "x"\n',
        "packaging/linux/PKGBUILD": "sha256sums_x86_64=('SKIP')\nsha256sums_aarch64=('SKIP')\n",
        "packaging/windows/winget/npst6.EnVi.yaml": "    InstallerSha256: REPLACE_WITH_RELEASE_SHA256\n" * 2,
    }
    names = ("EnVi-macos-arm64.dmg", "EnVi-macos-x86_64.dmg", "EnVi-linux-x86_64.tar.gz", "EnVi-Setup.exe")
    h = {n: hashlib.sha256(n.encode()).hexdigest() for n in names}
    after = packaging_with_hashes("".join(f"{d}  {n}\n" for n, d in h.items()), before)
    cask = after["packaging/macos/ev.rb"]
    assert ":no_check" not in cask and h["EnVi-macos-arm64.dmg"] in cask and h["EnVi-macos-x86_64.dmg"] in cask
    assert f"sha256sums_x86_64=('{h['EnVi-linux-x86_64.tar.gz']}')" in after["packaging/linux/PKGBUILD"]
    # Không có tệp aarch64 trong SHA256SUMS thì không bịa mã.
    assert "sha256sums_aarch64=('SKIP')" in after["packaging/linux/PKGBUILD"]
    assert after["packaging/windows/winget/npst6.EnVi.yaml"].count(h["EnVi-Setup.exe"].upper()) == 2
    # Chạy lại với mã mới thì mã cũ được thay, không chồng thêm dòng.
    again = packaging_with_hashes("".join(f"{'0' * 64}  {n}\n" for n in h), after)["packaging/macos/ev.rb"]
    assert again.count("sha256") == 1 and "0" * 64 in again and again.endswith('\n\n  url "x"\n')
    assert packaging_with_hashes("", before) == before
    print("PROMOTE_SELF_TEST_OK")


def tool(name: str, extra: tuple[str, ...]) -> str:
    for candidate in extra:
        if pathlib.Path(candidate).exists():
            return candidate
    return shutil.which(name) or name


def main() -> int:
    args = sys.argv[1:]
    if args == ["--self-test"]:
        self_test()
        return 0
    if len(args) != 3 or args[1] != "--da-go" or not TAG_RE.match(args[0]):
        sys.stderr.write("Cách dùng: python3 scripts/promote-release.py vX.Y.Z --da-go mac,win,linux\n")
        return 2
    tag = args[0]
    left = untested(args[2])
    if left:
        sys.stderr.write(f"DỪNG: chưa xác nhận gõ thật hoặc tên không hợp lệ: {', '.join(left)}\n")
        return 1
    gh = tool("gh", ("/opt/homebrew/bin/gh", r"C:\Program Files\GitHub CLI\gh.exe"))
    # LibreSSL của macOS không kiểm được Ed25519, cần OpenSSL 3.
    openssl = tool("openssl", ("/opt/homebrew/opt/openssl/bin/openssl", r"C:\Program Files\Git\usr\bin\openssl.exe"))

    def run(*cmd: str) -> subprocess.CompletedProcess[bytes]:
        return subprocess.run(cmd, cwd=ROOT, capture_output=True, check=False)

    listed = run(gh, "release", "view", tag, "--repo", REPO, "--json", "assets", "--jq", ".assets[].name")
    if listed.returncode != 0:
        sys.stderr.write(f"DỪNG: không đọc được release {tag}\n")
        return 1
    lacking = missing_assets(set(listed.stdout.decode("utf-8", "replace").split()))
    if lacking:
        sys.stderr.write(f"DỪNG: {tag} còn thiếu tệp: {', '.join(lacking)}\n")
        return 1

    with tempfile.TemporaryDirectory(prefix="envi-promote-") as tmp:
        work = pathlib.Path(tmp)
        patterns = [arg for name in REQUIRED for arg in ("-p", name)]
        if run(gh, "release", "download", tag, "--repo", REPO, "-D", str(work), *patterns).returncode != 0:
            sys.stderr.write("DỪNG: tải tệp về để kiểm không được\n")
            return 1
        sums = (work / "SHA256SUMS.txt").read_bytes()
        (work / "pub.pem").write_text(
            public_key_pem((ROOT / "crates/envi-runtime/src/update.rs").read_text(encoding="utf-8")),
            encoding="ascii",
        )
        # Chữ ký phủ cả tên thẻ để không ai đem chữ ký bản cũ gắn cho bản khác.
        (work / "msg").write_bytes(f"EnVi {tag}\n".encode() + sums)
        verified = run(
            openssl, "pkeyutl", "-verify", "-pubin", "-inkey", str(work / "pub.pem"), "-rawin",
            "-in", str(work / "msg"), "-sigfile", str(work / "SHA256SUMS.sig"),
        )
        if verified.returncode != 0:
            sys.stderr.write("DỪNG: chữ ký Ed25519 của SHA256SUMS không hợp lệ\n")
            return 1
        digests = {
            name: hashlib.sha256((work / name).read_bytes()).hexdigest()
            for name in REQUIRED
            if not name.startswith("SHA256SUMS")
        }
        bad = wrong_hashes(sums.decode("utf-8", "replace"), digests)
        if bad:
            sys.stderr.write(f"DỪNG: SHA-256 không khớp: {', '.join(bad)}\n")
            return 1
        sums_text = sums.decode("utf-8", "replace")

    done = run(gh, "release", "edit", tag, "--repo", REPO, "--prerelease=false", "--latest")
    if done.returncode != 0:
        sys.stderr.write(done.stderr.decode("utf-8", "replace"))
        return 1
    present = {rel: (ROOT / rel).read_text(encoding="utf-8") for rel in PACKAGING if (ROOT / rel).exists()}
    filled = packaging_with_hashes(sums_text, present)
    changed = [rel for rel in present if filled[rel] != present[rel]]
    for rel in changed:
        (ROOT / rel).write_text(filled[rel], encoding="utf-8")
    if changed:
        print(f"Đã điền SHA-256 thật vào: {', '.join(changed)} — hãy commit các tệp này.")
    print(f"PROMOTE_OK: {tag} là bản ổn định (đã gõ thật: {args[2]}); tự cập nhật sẽ lấy bản này.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
