#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""Nguồn duy nhất cho danh sách tệp ghi số phiên bản phát hành.

Trước 02/01/2027 danh sách này có ba bản (autopilot.py, release_fast.py, check-layout.py dò theo
autopilot.py) và đã lệch nhau. Thêm tệp mới ghi số phiên bản thì chỉ thêm ở đây.
"""

from __future__ import annotations


def version_targets(ver: str) -> list[tuple[str, str, str]]:
    """Trả về (đường dẫn, mẫu regex, chuỗi thay thế) cho phiên bản `ver`."""
    return [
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
        ("packaging/linux/ev.xml", r'https://npst6\.github\.io/VnKey/', 'https://npst6.github.io/EnVi/'),
    ]
