#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
# Dựng & gắn EnVi-macos-arm64.dmg + EnVi-macos-x86_64.dmg từ máy Mac cục bộ lên GitHub Release (~25 giây)
# để mọi người dùng macOS tự cập nhật ngay mà không cần đợi hàng đợi macos-15 của GitHub.
# Cách dùng trên Mac:
#   bash scripts/attach-mac-dmg.sh            # Tự lấy tag mới nhất
#   bash scripts/attach-mac-dmg.sh v1.0.83    # Gắn vào tag chỉ định
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

TAG="${1:-$(git describe --tags --abbrev=0)}"
echo "==> Đang dựng EnVi macOS (arm64 + x86_64) cho $TAG..."
git pull --ff-only origin main || true

chmod +x macos/EnViMenuBarApp/build_menubar_app.sh packaging/macos/build_dmg.sh
MACOS_ARCH=arm64 ./macos/EnViMenuBarApp/build_menubar_app.sh
MACOS_ARCH=arm64 ./packaging/macos/build_dmg.sh
MACOS_ARCH=x86_64 ./macos/EnViMenuBarApp/build_menubar_app.sh
MACOS_ARCH=x86_64 ./packaging/macos/build_dmg.sh

# Cài ngầm ngay bản arm64 (hoặc kiến trúc máy hiện tại) vào /Applications/EnVi.app.
HOST_ARCH="$(uname -m)"
MACOS_ARCH="$HOST_ARCH" ./macos/EnViMenuBarApp/build_menubar_app.sh
pkill -x EnVi 2>/dev/null || true
sleep 0.3
rm -rf /Applications/EnVi.app
cp -R dist/EnVi.app /Applications/EnVi.app
open -g /Applications/EnVi.app

# Gắn cả 2 DMG + cập nhật SHA256SUMS.txt lên GitHub Release.
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP" "$ROOT/dist"' EXIT
cp dist/EnVi-macos-*.dmg "$TMP/"
(
    cd "$TMP"
    # Tải lỗi mà tạo tệp rỗng thì bản tải lên sẽ xóa mã băm của Windows / Linux khỏi bản phát hành (02/01/2027).
    gh release download "$TAG" --repo npst6/EnVi -p SHA256SUMS.txt -D . --clobber
    test -s SHA256SUMS.txt
    for f in EnVi-macos-*.dmg; do
        grep -v " \*\?$f\$" SHA256SUMS.txt > SHA256SUMS.tmp || true
        mv SHA256SUMS.tmp SHA256SUMS.txt
        shasum -a 256 "$f" >> SHA256SUMS.txt
    done
    gh release upload "$TAG" --repo npst6/EnVi EnVi-macos-*.dmg SHA256SUMS.txt --clobber
)

# Ký lại SHA256SUMS.sig nếu máy Mac có khóa Ed25519 cục bộ.
if python3 scripts/sign-release.py --check-key >/dev/null 2>&1; then
    python3 scripts/sign-release.py "$TAG"
    echo "ATTACH_MAC_OK: Đã gắn 2 DMG + ký Ed25519 cho $TAG (mọi user macOS tự cập nhật ngay)."
else
    echo "ATTACH_MAC_OK: Đã gắn 2 DMG cho $TAG (cần chạy ký SHA256SUMS.sig nếu chưa có khóa local)."
fi
