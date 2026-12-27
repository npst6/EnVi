# EnVi Distribution & Free OSS Code Signing Guide

## 1. Free Windows Code Signing (SignPath Foundation OSS)

EnVi's `.github/workflows/release.yml` already includes the SignPath signing step for `EnVi.exe` and `EnVi-Setup.exe`.

1. Apply for a free open-source certificate at [SignPath Foundation](https://signpath.org/) using `https://github.com/npst6/EnVi`.
2. In SignPath dashboard, create project `envi` with policy `release-signing` linked to GitHub Actions workflow `.github/workflows/release.yml`.
3. Add 2 GitHub Repository Secrets (`Settings → Secrets and variables → Actions`):
   - `SIGNPATH_ORG_ID`
   - `SIGNPATH_API_TOKEN`
4. Next tagged release (`vX.Y.Z`) automatically signs Windows binaries and removes SmartScreen warnings.

## 2. Official Package Manager Submissions

All manifests are kept in sync automatically by `python scripts/autopilot.py --fix`:

- **Windows Winget** (`packaging/windows/winget/npst6.EnVi.yaml`):

  ```powershell
  winget install Microsoft.WingetCreate
  wingetcreate submit packaging/windows/winget/npst6.EnVi.yaml
  ```

- **Windows Scoop** (`packaging/windows/scoop/envi.json`):
  - Submit PR adding `envi.json` to `ScoopInstaller/Extras` (or host in `npst6/scoop-bucket` for `scoop bucket add npst6 https://github.com/npst6/scoop-bucket && scoop install envi`).
- **macOS Homebrew Cask** (`packaging/macos/ev.rb`):
  - Submit PR adding `Casks/e/envi.rb` to `Homebrew/homebrew-cask` (supports Apple Silicon `EnVi-macos-arm64.dmg` & Intel `EnVi-macos-x86_64.dmg`).
- **Arch Linux AUR** (`packaging/linux/PKGBUILD`):
  - Push `PKGBUILD` + `.SRCINFO` (`makepkg --printsrcinfo > .SRCINFO`) to `ssh://aur@aur.archlinux.org/envi-ime-bin.git`.

## 3. Windows Portable USB Mode

Place an empty file named `portable.flag` next to `EnVi.exe` (e.g., on a USB drive or synced folder). EnVi will store `config.json` in the same folder without machine-bound Windows DPAPI encryption so settings and macros travel across PCs.
