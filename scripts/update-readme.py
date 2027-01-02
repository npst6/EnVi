#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""Automatically regenerate README.md and sync version metadata across EnVi."""

from __future__ import annotations

import pathlib
import re
import subprocess
from datetime import datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parent.parent


def run_git(args: list[str], default: str = "") -> str:
    try:
        out = subprocess.check_output(
            ["git", *args], cwd=ROOT, stderr=subprocess.DEVNULL, text=True
        )
        return out.strip()
    except Exception:
        return default


def _semver_tuple(v: str) -> tuple[int, ...]:
    nums = [int(p) for p in re.findall(r"\d+", v)]
    return tuple(nums) if nums else (0,)


def latest_version() -> str:
    candidates: list[str] = []
    tag = run_git(["describe", "--tags", "--abbrev=0"])
    if tag:
        candidates.append(tag.lstrip("vV"))
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.MULTILINE)
    if m:
        candidates.append(m.group(1))
    if not candidates:
        return "0.9.15"
    return max(candidates, key=_semver_tuple)


def recent_tags(limit: int = 5) -> list[tuple[str, str]]:
    raw = run_git(
        [
            "for-each-ref",
            f"--count={limit}",
            "--sort=-creatordate",
            "--format=%(refname:short)|%(creatordate:short)",
            "refs/tags",
        ]
    )
    rows: list[tuple[str, str]] = []
    for line in raw.splitlines():
        if "|" in line:
            t, d = line.split("|", 1)
            rows.append((t.strip(), d.strip()))
    return rows


def workspace_crates() -> list[tuple[str, str]]:
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    members = re.findall(r'"(crates/[^"]+)"', cargo)
    descriptions = {
        "ime-protocol": "Giao thức chuẩn hóa sự kiện phím, `focus_epoch`, `CommitMode`, `LayoutConfig`",
        "core-ime": "Lõi bộ gõ tiếng Việt zero-dep (Telex/VNI/VIQR, Snapshot Undo, Smart Restore, chuyển mã)",
        "diag-harness": "Bộ mô phỏng replay lag 50–400ms, mất focus, race condition & xuất log ẩn danh",
        "adapter-mac": "Adapter macOS (CGEventTap / IMK, `IsSecureEventInputEnabled`, C-ABI an toàn)",
        "adapter-win": "Adapter Windows (hook `WH_KEYBOARD_LL` + `SendInput`, chống UIPI, RDP SafeCommit, Clipboard guard)",
        "adapter-linux": "Adapter Linux (IBus / fcitx5 cho X11 & Wayland + `ev-ime-daemon`)",
        "adapter-mobile": "Adapter iOS / Android (trần RAM cứng 256 KiB, không đòi Full Access)",
        "envi-wasm": "Biên dịch lõi Rust sang WebAssembly cho bản gõ thử chạy ngay trong trình duyệt",
    }
    out: list[tuple[str, str]] = []
    for rel in members:
        name = pathlib.Path(rel).name
        out.append((name, descriptions.get(name, f"Workspace crate `{rel}`")))
    return out


def sync_citation_version(ver: str) -> None:
    cff = ROOT / "docs" / "legal" / "CITATION.cff"
    if cff.exists():
        text = cff.read_text(encoding="utf-8")
        today = datetime.now(timezone.utc).strftime("%Y-%m-%d")
        text = re.sub(r'^version:\s*"[^"]+"', f'version: "{ver}"', text, flags=re.MULTILINE)
        text = re.sub(
            r'^date-released:\s*"[^"]+"', f'date-released: "{today}"', text, flags=re.MULTILINE
        )
        cff.write_text(text, encoding="utf-8")
    cargo = ROOT / "Cargo.toml"
    if cargo.exists():
        ctext = cargo.read_text(encoding="utf-8")
        updated = re.sub(
            r'(?m)^version\s*=\s*"[^"]+"',
            f'version = "{ver}"',
            ctext,
            count=1,
        )
        if updated != ctext:
            cargo.write_text(updated, encoding="utf-8")
    for rel in ("macos/EnViMenuBarApp/Info.plist",):
        plist = ROOT / rel
        if plist.exists():
            ptext = plist.read_text(encoding="utf-8")
            updated = re.sub(
                r"(<key>CFBundleShortVersionString</key>\s*<string>)[^<]+(</string>)",
                rf"\g<1>{ver}\g<2>",
                ptext,
            )
            if updated != ptext:
                plist.write_text(updated, encoding="utf-8")
    idx = ROOT / "docs/index.html"
    if idx.exists():
        itext = idx.read_text(encoding="utf-8")
        updated = re.sub(r"EnVi v\d+\.\d+\.\d+", f"EnVi v{ver}", itext)
        updated = re.sub(r'"softwareVersion":\s*"[^"]+"', f'"softwareVersion": "{ver}"', updated)
        updated = re.sub(r"envi_wasm\.wasm(\?v=[\d.]+)?", f"envi_wasm.wasm?v={ver}", updated)
        if updated != itext:
            idx.write_text(updated, encoding="utf-8")
    sm = ROOT / "docs/sitemap.xml"
    if sm.exists():
        stext = sm.read_text(encoding="utf-8")
        updated = re.sub(r"<lastmod>[^<]+</lastmod>", f"<lastmod>{today}</lastmod>", stext)
        if updated != stext:
            sm.write_text(updated, encoding="utf-8")


def generate_readme() -> str:
    ver = latest_version()
    year = datetime.now(timezone.utc).year
    crates = workspace_crates()
    tags = recent_tags(5)

    crate_rows = "\n".join(
        f"| `{name}` | {desc} |" for name, desc in crates
    )
    release_rows = (
        "\n".join(
            f"- [`{tag}`](https://github.com/npst6/EnVi/releases/tag/{tag}) ({date})"
            for tag, date in tags
        )
        if tags
        else f"- [`v{ver}`](https://github.com/npst6/EnVi/releases/latest)"
    )

    return f"""<div align="center">

<img src="docs/favicon.png" alt="EnVi Logo" width="96" height="96" />

# EnVi

**Một bộ gõ tiếng Việt duy nhất cho macOS, Windows & Linux — nhẹ dưới 1 MB, lõi gõ ngoại tuyến, gõ song ngữ Anh–Việt & điều khiển từ xa không đụng phím.**

[![CI](https://github.com/npst6/EnVi/actions/workflows/ci.yml/badge.svg)](https://github.com/npst6/EnVi/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/npst6/EnVi?display_name=tag&color=007AFF)](https://github.com/npst6/EnVi/releases/latest)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-34C759.svg)](docs/legal/COPYRIGHT)
[![Website](https://img.shields.io/badge/G%C3%B5%20th%E1%BB%AD-WebAssembly-111111.svg)](https://npst6.github.io/EnVi/)

[Cài đặt](#cài-đặt-nhanh-1-lệnh--xác-thực-ed25519) · [Tính năng](#tính-năng-nổi-bật) · [Phím tắt](#phím-tắt) · [Khắc phục sự cố](#khắc-phục-sự-cố) · [Gõ thử (Web)](https://npst6.github.io/EnVi/) · [Báo lỗi](https://github.com/npst6/EnVi/issues)

</div>

---

<div align="center">
<table>
  <tr>
    <th>Giao diện Sáng (Cài đặt v5 · 728 × 500)</th>
    <th>Giao diện Tối (Tự đổi theo hệ điều hành)</th>
  </tr>
  <tr>
    <td><img src="docs/screenshots/settings-win-light.png" alt="Cài đặt EnVi chế độ Sáng" width="420" /></td>
    <td><img src="docs/screenshots/settings-win-dark.png" alt="Cài đặt EnVi chế độ Tối" width="420" /></td>
  </tr>
</table>
</div>

## Cài đặt nhanh (1 lệnh · Xác thực Ed25519)

| Nền tảng | Lệnh cài đặt tự động | Tải trực tiếp |
|---|---|---|
| **macOS** *(Apple Silicon & Intel · tự gỡ kiểm dịch)* | `curl -fsSL https://raw.githubusercontent.com/npst6/EnVi/main/scripts/install-macos.sh \\| bash` | [Apple Silicon (.dmg)](https://github.com/npst6/EnVi/releases/latest/download/EnVi-macos-arm64.dmg) · [Intel (.dmg)](https://github.com/npst6/EnVi/releases/latest/download/EnVi-macos-x86_64.dmg) |
| **Windows** *(64-bit / 32-bit / ARM64)* | `irm https://raw.githubusercontent.com/npst6/EnVi/main/scripts/install-windows.ps1 \\| iex` | [EnVi-Setup.exe](https://github.com/npst6/EnVi/releases/latest/download/EnVi-Setup.exe) |
| **Linux** *(x86_64 / ARM64 · IBus X11 & Wayland)* | `curl -fsSL https://raw.githubusercontent.com/npst6/EnVi/main/scripts/install-linux.sh \\| bash` | [EnVi-linux-x86_64.deb](https://github.com/npst6/EnVi/releases/latest/download/EnVi-linux-x86_64.deb) |

> **macOS:** Tự cài vào `/Applications/EnVi.app`, chạy im lặng trên thanh menu (`V / E`), tự khởi động cùng máy và tự cập nhật ngầm.  
> **Windows:** Cài 1 chạm không nút Next, tự chạy nền ở khay hệ thống (< 1 MB, ~4.4 MB RAM) và tự cập nhật khi có bản mới.

---

## Tính năng nổi bật

- **Gõ song ngữ Anh–Việt cực tự nhiên**: hỗ trợ **Telex**, **VNI**, **VIQR**, đặt dấu kiểu mới (`hoà/thuý`) & kiểu cũ (`hòa/thúy`), tự bảo toàn từ tiếng Anh theo **ngữ cảnh câu** (`I think this has low cost`), giữ nguyên **tên riêng viết hoa giữa câu** (`dùng Rust và Docker`), đường dẫn URL/CLI, và hỗ trợ **danh sách từ ngoại lệ riêng** (`neverAccentWords`).
- **Gõ nhanh & biểu cảm khi chat**: giữ nguyên dấu khi kéo dài chữ cảm xúc (`đẹpppp`, `ngonnnn`), tự đổi móc thông minh `ông`/`ôc` + `w` → `ưng`/`ưc` (`công`+`w`→`cưng`), gõ nhanh phụ âm, viết hoa đầu câu, gõ tắt (Macro) cả khi ở tiếng Anh.
- **Hoàn tác 1 chạm & Đa bảng mã**: tùy chọn bấm **`ESC`** trả từ đang gõ về phím gốc ASCII; chọn trực tiếp bảng mã **Unicode**, **TCVN3 (ABC)**, **VNI Windows** và chuyển mã nhanh Clipboard.
- **Điều khiển từ xa 2 chiều không đụng phím**: tự nhận diện và nhường sạch (`PassThrough`) trên **Chrome Remote Desktop, RustDesk, AnyDesk, TeamViewer, RDP, noVNC, Parsec** — không cản `Ctrl+C/V` hay `Cmd+C/V`.
- **Riêng tư & Bảo mật tuyệt đối**: **Lõi gõ ngoại tuyến** (0 telemetry; tự cập nhật qua GitHub bật sẵn, tắt được trong Cài đặt), tự tắt ở ô mật khẩu và tự nhường phím khi vào game (LoL, Valorant, CS2, Genshin…), mã hóa cấu hình riêng tư (DPAPI/AES-GCM), mọi bản cập nhật xác thực chữ ký **Ed25519** + **GitHub Build Provenance (SLSA)**, Windows tự cập nhật tàng hình bằng `.zip` (0 nháy bảng).
- **Giao diện đồng bộ 3 hệ điều hành**: Cài đặt v5 kiểu Apple System Settings (**728 × 500**) thanh bên trái cố định, Sáng/Tối tự động, song ngữ Việt/Anh, từ điển rời `envi.dict` (**hơn 180.000 từ Anh**, dưới **300 KB**).

---

## Phím tắt

| Thao tác | macOS | Windows & Linux |
|---|---|---|
| Đổi Tiếng Việt `[V]` ↔ Tiếng Anh `[E]` | `Ctrl + Shift` *(hoặc `Option + Shift`, `Option + Z`)* | `Ctrl + Shift` *(hoặc `Alt + Shift`, `Alt + Z`)* |
| Hoàn tác 1 chạm về chữ gốc ASCII | `ESC` *(bật trong Cài đặt)* · `Ctrl + Option + Z` | `ESC` *(bật trong Cài đặt)* · `Ctrl + Alt + Z` |
| Xả bộ đệm tức thì (`Panic Reset`) | `Ctrl + Option + Esc` | `Ctrl + Alt + Esc` |

---

## Khắc phục sự cố

- **macOS báo "ứng dụng bị hỏng / Move to Trash" khi tải file `.dmg` bằng trình duyệt**: chạy lệnh cài 1 dòng ở mục trên, hoặc chạy `xattr -cr /Applications/EnVi.app && open /Applications/EnVi.app`.
- **Windows không gõ được tiếng Việt trong ứng dụng chạy quyền quản trị (Task Manager, Terminal Admin)**: mở Cài đặt → **Hệ thống** → bấm **Mở lại với quyền quản trị**.
- **Điều khiển từ xa (Chrome Remote Desktop / RustDesk)**: nếu máy đích chưa cài bộ gõ tiếng Việt, vào Cài đặt → **Gõ phím** → **Điều khiển từ xa** → chọn **Gõ trực tiếp từ máy này**.
- **macOS không nhận phím sau khi cấp quyền Trợ năng**: vào *System Settings → Privacy & Security → Accessibility*, tắt rồi bật lại công tắc **EnVi**.

---

<details>
<summary><strong>Kiến trúc Workspace ({len(crates)} crates) & Build từ mã nguồn</strong></summary>

### Các crate trong Workspace

| Crate | Vai trò |
|---|---|
{crate_rows}

### Kiểm chứng & Tự động hóa

```bash
python3 scripts/autopilot.py --fix          # Tự chữa lành + 14 lá chắn + 10 cổng verify
./scripts/verify.sh                         # Kiểm tra 10 cổng CI cục bộ
./scripts/mutate-core.sh                    # Kiểm thử đột biến lõi IME
./macos/EnViMenuBarApp/build_menubar_app.sh   # Build EnVi.app trên macOS
```

</details>

## Bản phát hành gần đây

{release_rows}

---

<div align="center">

Phát triển bởi **[Nguyen Phuc Son Tung](docs/legal/AUTHORS.md)** (`npst66@gmail.com`)  
Copyright © {year} · Giấy phép nguồn mở kép **[MIT](LICENSE-MIT)** OR **[Apache-2.0](LICENSE-APACHE)** · [COPYRIGHT](docs/legal/COPYRIGHT) · [NOTICE](docs/legal/NOTICE) · [CITATION](docs/legal/CITATION.cff)

</div>

<!-- Auto-generated by scripts/update-readme.py -->
"""


def main() -> None:
    ver = latest_version()
    sync_citation_version(ver)
    readme = ROOT / "README.md"
    readme.write_text(generate_readme(), encoding="utf-8")
    print(f"Updated README.md & CITATION.cff for EnVi v{ver}")


if __name__ == "__main__":
    main()
