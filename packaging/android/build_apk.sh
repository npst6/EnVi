#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
# Đóng gói APK Android arm64 (Rust adapter-mobile + JNI C + Kotlin IME).
#
# Có đủ ba biến ANDROID_KEYSTORE_BASE64, ANDROID_KEYSTORE_PASSWORD, ANDROID_KEY_ALIAS thì ra bản release
# đã ký: dist/EnVi-android-arm64.apk. Thiếu thì chỉ ra được BẢN THỬ (debug) ký bằng khóa tạm của máy
# dựng: dist/EnVi-android-arm64-debug.apk. Bản thử không cập nhật đè lên nhau giữa hai máy dựng và không
# được gọi là bản phát hành (rà soát 02/01/2027: trước đây bản debug mang tên của bản phát hành).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
ANDROID_DIR="$ROOT/packaging/android"
DIST_DIR="$ROOT/dist"

# 1. Tìm Android NDK clang cho aarch64 (API 26+).
NDK_ROOT="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
if [ -z "$NDK_ROOT" ] && [ -n "${ANDROID_SDK_ROOT:-${ANDROID_HOME:-}}" ]; then
    SDK_BASE="${ANDROID_SDK_ROOT:-$ANDROID_HOME}"
    NDK_ROOT="$(ls -1d "$SDK_BASE"/ndk/* 2>/dev/null | sort -V | tail -n 1 || true)"
fi
if [ -z "$NDK_ROOT" ] || [ ! -d "$NDK_ROOT" ]; then
    echo "ERROR: Không tìm thấy Android NDK (ANDROID_NDK_HOME / ANDROID_HOME/ndk)." >&2
    exit 1
fi

CC_BIN="$(find "$NDK_ROOT/toolchains/llvm/prebuilt" -name "aarch64-linux-android26-clang" -type f | head -n 1)"
if [ -z "$CC_BIN" ]; then
    echo "ERROR: Không tìm thấy aarch64-linux-android26-clang trong $NDK_ROOT." >&2
    exit 1
fi

# 2. Biên dịch lõi Rust adapter-mobile cho aarch64-linux-android.
echo "==> Building adapter-mobile (aarch64-linux-android)..."
(cd "$ROOT" && CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_BIN" \
    cargo build --locked --release --target aarch64-linux-android -p adapter-mobile --lib)

LIB_A="$ROOT/target/aarch64-linux-android/release/libadapter_mobile.a"
JNI_OUT="$ANDROID_DIR/jniLibs/arm64-v8a"
mkdir -p "$JNI_OUT" "$DIST_DIR"

# 3. Liên kết envi_jni.c + libadapter_mobile.a thành 1 tệp libadapter_mobile.so duy nhất.
echo "==> Linking libadapter_mobile.so (JNI + Rust staticlib)..."
"$CC_BIN" -shared -O2 -fPIC -Wl,--gc-sections \
    -I "$ROOT/crates/adapter-mobile/include" \
    "$ANDROID_DIR/jni/envi_jni.c" \
    "$LIB_A" \
    -llog -lm \
    -o "$JNI_OUT/libadapter_mobile.so"

# 4. Đóng gói APK bằng Gradle (ưu tiên JDK 17/21 có sẵn trên ubuntu-latest vì Gradle 8.11 chưa hỗ trợ JDK 25).
if [ -n "${JAVA_HOME_17_X64:-}" ] && [ -d "$JAVA_HOME_17_X64" ]; then
    export JAVA_HOME="$JAVA_HOME_17_X64"
    export PATH="$JAVA_HOME/bin:$PATH"
elif [ -n "${JAVA_HOME_21_X64:-}" ] && [ -d "$JAVA_HOME_21_X64" ]; then
    export JAVA_HOME="$JAVA_HOME_21_X64"
    export PATH="$JAVA_HOME/bin:$PATH"
fi

KEYSTORE_TMP=""
cleanup() {
    rm -rf "$ANDROID_DIR/jniLibs" "$ANDROID_DIR/src" "$ANDROID_DIR/build" "$ANDROID_DIR/.gradle"
    [ -n "$KEYSTORE_TMP" ] && rm -f "$KEYSTORE_TMP" || true
}
trap cleanup EXIT

# Chép 2 tệp Kotlin vào `src/main/kotlin` tạm để Gradle không quét nhầm thư mục `build/`.
KT_DIR="$ANDROID_DIR/src/main/kotlin/io/github/npst6/ev"
mkdir -p "$KT_DIR"
cp "$ANDROID_DIR/EnViInputMethodService.kt" "$ANDROID_DIR/EnViSetupActivity.kt" "$KT_DIR/"

if [ -n "${ANDROID_KEYSTORE_BASE64:-}" ] && [ -n "${ANDROID_KEYSTORE_PASSWORD:-}" ] && [ -n "${ANDROID_KEY_ALIAS:-}" ]; then
    echo "==> Assembling signed release APK via Gradle..."
    KEYSTORE_TMP="$(mktemp)"
    printf '%s' "$ANDROID_KEYSTORE_BASE64" | base64 -d > "$KEYSTORE_TMP"
    (cd "$ANDROID_DIR" && gradle --no-daemon assembleRelease \
        "-Pandroid.injected.signing.store.file=$KEYSTORE_TMP" \
        "-Pandroid.injected.signing.store.password=$ANDROID_KEYSTORE_PASSWORD" \
        "-Pandroid.injected.signing.key.alias=$ANDROID_KEY_ALIAS" \
        "-Pandroid.injected.signing.key.password=${ANDROID_KEY_PASSWORD:-$ANDROID_KEYSTORE_PASSWORD}")
    APK_SRC="$(find "$ANDROID_DIR/build/outputs/apk/release" -name '*.apk' | head -n 1)"
    APK_OUT="$DIST_DIR/EnVi-android-arm64.apk"
    APK_KIND="release, đã ký"
else
    echo "==> Assembling debug APK via Gradle (no keystore secret configured)..."
    (cd "$ANDROID_DIR" && gradle --no-daemon assembleDebug)
    APK_SRC="$(find "$ANDROID_DIR/build/outputs/apk/debug" -name '*.apk' | head -n 1)"
    APK_OUT="$DIST_DIR/EnVi-android-arm64-debug.apk"
    APK_KIND="BẢN THỬ debug, khóa tạm của máy dựng, không phải bản phát hành"
fi
cp "$APK_SRC" "$APK_OUT"
echo "ANDROID_APK_OK: $APK_OUT ($(du -h "$APK_OUT" | cut -f1)) [$APK_KIND]"
