#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1)"
VERSION="${VERSION:-1.0.8}"
ARCH="${ARCH:-amd64}"
PKG_DIR="$ROOT_DIR/dist/deb-staging"
DEB_OUT="$ROOT_DIR/dist/ev-ime_${VERSION}_${ARCH}.deb"

rm -rf "$PKG_DIR"
mkdir -p "$PKG_DIR/DEBIAN" \
         "$PKG_DIR/usr/bin" \
         "$PKG_DIR/usr/lib/ev-ime" \
         "$PKG_DIR/usr/libexec" \
         "$PKG_DIR/usr/share/ibus/component" \
         "$PKG_DIR/usr/share/applications" \
         "$PKG_DIR/usr/share/icons/hicolor/256x256/apps" \
         "$PKG_DIR/usr/share/metainfo"

cat > "$PKG_DIR/DEBIAN/control" <<EOF
Package: ev-ime
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Depends: ibus, python3, python3-gi, gir1.2-ibus-1.0, gir1.2-gtk-3.0, adwaita-icon-theme
Maintainer: Nguyen Phuc Son Tung <npst66@gmail.com>
Homepage: https://npst6.github.io/EnVi/
Description: EnVi — Vietnamese Input Method Engine written in Rust
 Offline typing core (no network code, no telemetry). Zero-dependency core,
 180,000+ word O(1) dictionary, Snapshot Undo, Smart Restore, focus_epoch
 backspace guard, and bilingual Settings GUI. The tarball install checks
 GitHub Releases for signed updates; this can be turned off in Settings.
EOF

cat > "$PKG_DIR/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v ibus >/dev/null 2>&1; then
    ibus write-cache >/dev/null 2>&1 || true
fi
exit 0
EOF
chmod 755 "$PKG_DIR/DEBIAN/postinst"

cat > "$PKG_DIR/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v ibus >/dev/null 2>&1; then
    ibus write-cache >/dev/null 2>&1 || true
fi
exit 0
EOF
chmod 755 "$PKG_DIR/DEBIAN/postrm"

install -m 755 "$ROOT_DIR/target/release/ev-ime-daemon" "$PKG_DIR/usr/bin/ev-ime-daemon"
install -m 755 "$ROOT_DIR/packaging/linux/ev-settings" "$PKG_DIR/usr/bin/ev-settings"
# Hai mô-đun của cửa sổ Cài đặt: ev-settings tìm ở ../lib/ev-ime.
install -m 644 "$ROOT_DIR/packaging/linux/ev_settings_data.py" "$ROOT_DIR/packaging/linux/ev_settings_gtk.py" "$ROOT_DIR/packaging/linux/ev_updater.py" "$PKG_DIR/usr/lib/ev-ime/"
install -m 755 "$ROOT_DIR/packaging/linux/ibus-engine-ev" "$PKG_DIR/usr/libexec/ibus-engine-ev"
install -m 644 "$ROOT_DIR/packaging/linux/ev.xml" "$PKG_DIR/usr/share/ibus/component/ev.xml"
install -m 644 "$ROOT_DIR/packaging/linux/ev.desktop" "$PKG_DIR/usr/share/applications/ev.desktop"
install -m 644 "$ROOT_DIR/packaging/linux/ev.png" "$PKG_DIR/usr/share/icons/hicolor/256x256/apps/ev.png"
install -m 644 "$ROOT_DIR/packaging/linux/io.github.npst6.EV.metainfo.xml" "$PKG_DIR/usr/share/metainfo/io.github.npst6.EV.metainfo.xml"
# Phần bổ trợ fcitx5 chỉ vào gói khi đã được biên dịch trước. Rà soát 02/01/2027: chỗ này chỉ tìm
# packaging/linux/fcitx5/build trong khi CI biên dịch ra dist/fcitx5-build, nên gói .deb chưa bao giờ có nó.
# Debian/Ubuntu để phần bổ trợ fcitx5 trong thư mục đa kiến trúc (/usr/lib/<bộ ba>/fcitx5).
# UNVERIFIED_ON_HOST: chưa cài thử gói có envi.so trên máy Debian có fcitx5.
FCITX5_SO=""
for cand in "$ROOT_DIR/packaging/linux/fcitx5/build/envi.so" "$ROOT_DIR/dist/fcitx5-build/envi.so"; do
    if [ -f "$cand" ]; then
        FCITX5_SO="$cand"
        break
    fi
done
if [ -n "$FCITX5_SO" ]; then
    case "$ARCH" in
        arm64) FCITX5_LIBDIR="usr/lib/aarch64-linux-gnu/fcitx5" ;;
        *)     FCITX5_LIBDIR="usr/lib/x86_64-linux-gnu/fcitx5" ;;
    esac
    mkdir -p "$PKG_DIR/$FCITX5_LIBDIR" "$PKG_DIR/usr/share/fcitx5/addon" "$PKG_DIR/usr/share/fcitx5/inputmethod"
    install -m 644 "$FCITX5_SO" "$PKG_DIR/$FCITX5_LIBDIR/envi.so"
    install -m 644 "$ROOT_DIR/packaging/linux/fcitx5/envi-addon.conf" "$PKG_DIR/usr/share/fcitx5/addon/envi.conf"
    install -m 644 "$ROOT_DIR/packaging/linux/fcitx5/envi.conf" "$PKG_DIR/usr/share/fcitx5/inputmethod/envi.conf"
fi

dpkg-deb --build --root-owner-group "$PKG_DIR" "$DEB_OUT"
echo "SUCCESS: Built $DEB_OUT"
