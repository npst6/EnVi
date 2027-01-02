# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
# One-command real-host verification for EnVi on Windows (e.g. B660M).
$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

Write-Host "==> [1/3] Installing latest EnVi release on Windows..."
irm "https://raw.githubusercontent.com/npst6/EnVi/main/scripts/install-windows.ps1" | iex

# Bộ cài đặt vào Program Files khi chạy quyền quản trị, còn lại vào LocalAppData.
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$installDir = if ($isAdmin) { Join-Path $env:ProgramFiles "EnVi" } else { Join-Path $env:LOCALAPPDATA "EnVi" }
$evExe = Join-Path $installDir "EnVi.exe"
# Rà soát 02/01/2027: kịch bản từng in PASS cả khi không có EnVi.exe hoặc tự kiểm hỏng.
# UNVERIFIED_ON_HOST: chưa chạy lại trên máy Windows thật sau khi sửa.
if (-not (Test-Path $evExe)) {
    Write-Host "FAIL: EnVi.exe not found at $evExe (check GitHub Release assets)."
    exit 1
}

Write-Host "==> [2/3] Running EnVi.exe --self-test..."
& $evExe --version
& $evExe --self-test
if ($LASTEXITCODE -ne 0) {
    Write-Host "FAIL: EnVi.exe --self-test exited with code $LASTEXITCODE."
    exit 1
}

Write-Host "==> [3/3] Opening native EnVi Settings window (second launch routes to tray)..."
Start-Process $evExe
Write-Host "PASS: Windows host verification complete."
