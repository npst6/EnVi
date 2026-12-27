#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
# Gỡ sạch hoàn toàn EnVi trên macOS (ứng dụng, LaunchAgent tự khởi động và tùy chọn xóa cấu hình).

set -euo pipefail

PURGE_DATA=0
if [[ "${1:-}" == "--purge" ]]; then
  PURGE_DATA=1
fi

echo "==> Đang dừng EnVi..."
pkill -x EnVi 2>/dev/null || true

echo "==> Đang gỡ LaunchAgent tự khởi động..."
for plist in \
  "$HOME/Library/LaunchAgents/io.github.npst6.EnVi.plist" \
  "$HOME/Library/LaunchAgents/io.github.npst6.EV.plist"; do
  if [[ -f "$plist" ]]; then
    launchctl unload "$plist" 2>/dev/null || true
    rm -f "$plist"
  fi
done

echo "==> Đang gỡ /Applications/EnVi.app..."
rm -rf "/Applications/EnVi.app"

if [[ "$PURGE_DATA" -eq 1 ]]; then
  echo "==> Đang xóa cấu hình và từ gõ tắt ($HOME/Library/Application Support/EV)..."
  rm -rf "$HOME/Library/Application Support/EV"
else
  echo "ℹ Cấu hình cá nhân được giữ lại ở: $HOME/Library/Application Support/EV"
  echo "  (Chạy lại với --purge nếu muốn xóa sạch cả cấu hình và từ gõ tắt.)"
fi

echo "✓ Đã gỡ EnVi xong."
