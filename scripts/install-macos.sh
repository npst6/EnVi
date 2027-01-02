#!/usr/bin/env bash
set -euo pipefail

# --- Kiểm bản mới có chạy được không; không thì lùi về bản cũ (rà soát 02/01/2027) ---
# Trước đây EnVi.app.prev bị xóa ngay sau `codesign --verify`. Bản mới ký đúng mà mở lên là sập thì máy
# mất bộ gõ và không còn bản cũ để lùi. Nay giữ bản cũ tới khi bản mới sống ổn định vài giây.
HEALTH_STABLE_SECS="${ENVI_HEALTH_STABLE_SECS:-5}"
HEALTH_LIMIT_SECS="${ENVI_HEALTH_LIMIT_SECS:-40}"
HEALTH_TICK="${ENVI_HEALTH_TICK:-1}"

envi_running_pid() { pgrep -u "$(id -u)" -x EnVi 2>/dev/null | head -n 1 || true; }
envi_open_app() { open -g "$1" 2>/dev/null || true; }
envi_stop_app() { pkill -x EnVi 2>/dev/null || true; }

# Đạt khi CÙNG một tiến trình EnVi sống liền HEALTH_STABLE_SECS nhịp. App sập rồi được mở lại thì đổi
# pid và đếm lại từ đầu, nên bản cứ mở là sập không bao giờ đạt.
# Mở ngay sau khi thay tệp có lúc bị macOS từ chối (lỗi -600, gặp 25/12): chưa thấy tiến trình thì mở lại.
envi_wait_healthy() {
    local app="$1" elapsed=0 stable=0 pid="" last=""
    while [ "$elapsed" -lt "$HEALTH_LIMIT_SECS" ]; do
        sleep "$HEALTH_TICK"
        elapsed=$((elapsed + 1))
        pid="$(envi_running_pid)"
        if [ -z "$pid" ]; then
            stable=0
            envi_open_app "$app"
        elif [ "$pid" = "$last" ]; then
            stable=$((stable + 1))
            if [ "$stable" -ge "$HEALTH_STABLE_SECS" ]; then
                return 0
            fi
        else
            stable=0
        fi
        last="$pid"
    done
    return 1
}

# Trả 0 nếu đã đưa bản cũ về chỗ và mở lại; 1 nếu không có bản cũ để lùi (lần cài đầu), khi đó giữ nguyên.
envi_rollback() {
    local app="$1" prev="$2"
    if [ ! -d "$prev" ]; then
        return 1
    fi
    envi_stop_app
    rm -rf "$app"
    mv "$prev" "$app"
    envi_open_app "$app"
    return 0
}

# Chạy: bash scripts/install-macos.sh --self-test  (không đụng tới /Applications, không mở app nào).
envi_self_test() {
    local dir fails=0
    dir="$(mktemp -d)"
    HEALTH_TICK=0
    HEALTH_STABLE_SECS=3
    HEALTH_LIMIT_SECS=12
    envi_open_app() { echo open >> "$dir/opened"; }
    envi_stop_app() { echo stop >> "$dir/stopped"; }
    # Mỗi lần hỏi lấy dòng kế tiếp của kịch bản ("-" là không có tiến trình); hết thì lặp lại dòng cuối.
    envi_running_pid() {
        local n line
        n=$(( $(cat "$dir/tick" 2>/dev/null || echo 0) + 1 ))
        echo "$n" > "$dir/tick"
        line="$(sed -n "${n}p" "$dir/script")"
        if [ -z "$line" ]; then line="$(tail -n 1 "$dir/script")"; fi
        if [ "$line" != "-" ]; then echo "$line"; fi
    }
    expect() {
        local name="$1" want="$2" got=0
        shift 2
        rm -f "$dir/tick"
        "$@" || got=$?
        if [ "$got" -ne "$want" ]; then
            echo "FAIL $name: got $got, want $want" >&2
            fails=$((fails + 1))
        fi
    }

    printf '100\n' > "$dir/script"
    expect "app song on dinh" 0 envi_wait_healthy "$dir/App"
    printf -- '-\n-\n200\n' > "$dir/script"
    expect "app mo cham van dat" 0 envi_wait_healthy "$dir/App"
    printf -- '-\n' > "$dir/script"
    rm -f "$dir/opened"
    expect "app khong mo duoc" 1 envi_wait_healthy "$dir/App"
    if [ ! -s "$dir/opened" ]; then echo "FAIL khong thu mo lai app" >&2; fails=$((fails + 1)); fi
    seq 1 40 > "$dir/script"
    expect "app sap lien tuc (doi pid moi nhip)" 1 envi_wait_healthy "$dir/App"
    printf -- '7\n7\n-\n8\n8\n-\n9\n9\n-\n' > "$dir/script"
    expect "app song 2 nhip roi sap" 1 envi_wait_healthy "$dir/App"

    mkdir -p "$dir/App" "$dir/App.prev"
    echo new > "$dir/App/ban"
    echo old > "$dir/App.prev/ban"
    expect "lui ve ban cu" 0 envi_rollback "$dir/App" "$dir/App.prev"
    if [ "$(cat "$dir/App/ban" 2>/dev/null)" != "old" ] || [ -e "$dir/App.prev" ] || [ ! -s "$dir/stopped" ]; then
        echo "FAIL lui ve ban cu: tep khong ve dung cho" >&2
        fails=$((fails + 1))
    fi
    echo new > "$dir/App/ban"
    expect "khong co ban cu de lui" 1 envi_rollback "$dir/App" "$dir/App.prev"
    if [ "$(cat "$dir/App/ban" 2>/dev/null)" != "new" ]; then
        echo "FAIL khong co ban cu ma van xoa ban moi" >&2
        fails=$((fails + 1))
    fi
    # Chốt thứ tự trong chính tệp này: từ lúc chép bản mới tới lúc kiểm xong không được xóa bản cũ.
    if ! awk '
        /cp -R "\$MOUNT_POINT\/EnVi.app"/ { copied = 1 }
        /^if envi_wait_healthy / { checked = 1 }
        copied && !checked && /rm -rf "\/Applications\/EnVi.app.prev"/ { early = 1 }
        END { exit (early || !checked) ? 1 : 0 }
    ' "$0"; then
        echo "FAIL ban cu bi xoa truoc khi kiem ban moi chay duoc" >&2
        fails=$((fails + 1))
    fi
    rm -rf "$dir"
    if [ "$fails" -ne 0 ]; then
        echo "INSTALL_MACOS_SELFTEST_FAILED $fails" >&2
        return 1
    fi
    echo "INSTALL_MACOS_SELFTEST_OK"
}

if [ "${1:-}" = "--self-test" ]; then
    envi_self_test
    exit $?
fi

REPO="npst6/EnVi"
ARCH="$(uname -m)"
if [ "$ARCH" = "x86_64" ]; then
    DMG_NAME="EnVi-macos-x86_64.dmg"
else
    DMG_NAME="EnVi-macos-arm64.dmg"
fi
echo "==> Detected macOS $(uname -m) (Universal EnVi.app binary supports both Apple Silicon & Intel)"
LOCK_DIR="${TMPDIR:-/tmp}/envi-update-$(id -u).lock"
if ! mkdir "$LOCK_DIR" 2>/dev/null; then
    OLD_PID="$(cat "$LOCK_DIR/pid" 2>/dev/null || true)"
    if [ -n "$OLD_PID" ] && kill -0 "$OLD_PID" 2>/dev/null; then
        echo "EnVi installer is already running (pid $OLD_PID) — skipping duplicate invocation." >&2
        exit 0
    fi
    rm -rf "$LOCK_DIR" 2>/dev/null || true
    if ! mkdir "$LOCK_DIR" 2>/dev/null; then
        echo "EnVi installer is already running — skipping duplicate invocation." >&2
        exit 0
    fi
fi
printf '%s\n' "$$" > "$LOCK_DIR/pid" 2>/dev/null || true
TMP_DIR="$(mktemp -d)"
MOUNT_POINT="$TMP_DIR/mnt"
INSTALL_OK=0
cleanup() {
    # Nếu bị ngắt giữa chừng khi đang thay /Applications/EnVi.app, tự động khôi phục bản cũ.
    if [ "$INSTALL_OK" -ne 1 ] && [ ! -d "/Applications/EnVi.app" ] && [ -d "/Applications/EnVi.app.prev" ]; then
        mv "/Applications/EnVi.app.prev" "/Applications/EnVi.app" 2>/dev/null || true
    fi
    hdiutil detach "$MOUNT_POINT" -quiet 2>/dev/null || true
    rm -rf "$TMP_DIR" "$LOCK_DIR"
}
trap cleanup EXIT

# App gọi kèm đường dẫn DMG đã kiểm chữ ký thì không tải lại.
if [ -n "${1:-}" ]; then
    cp "$1" "$TMP_DIR/$DMG_NAME"
else
    # Chốt đúng số phiên bản (tag) mới nhất trước khi tải để tránh lệch giữa DMG, SHA256SUMS và chữ ký.
    LATEST_URL="$(curl --proto '=https' --tlsv1.2 -fsSIL -o /dev/null -w '%{url_effective}' "https://github.com/${REPO}/releases/latest")"
    TAG="${LATEST_URL##*/}"
    if ! printf '%s' "$TAG" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$'; then
        echo "ERROR: Could not resolve latest release tag ($TAG). Aborting safely." >&2
        exit 1
    fi
    BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
    echo "==> Downloading $DMG_NAME, SHA256SUMS.txt & SHA256SUMS.sig ($TAG)..."
    curl --proto '=https' --tlsv1.2 -fsSL "${BASE_URL}/${DMG_NAME}" -o "$TMP_DIR/$DMG_NAME"
    curl --proto '=https' --tlsv1.2 -fsSL "${BASE_URL}/SHA256SUMS.txt" -o "$TMP_DIR/SHA256SUMS.txt"
    curl --proto '=https' --tlsv1.2 -fsSL "${BASE_URL}/SHA256SUMS.sig" -o "$TMP_DIR/SHA256SUMS.sig"

    echo "==> Verifying Ed25519 signature of SHA256SUMS.txt ($TAG)..."
    # Khóa công khai phát hành EnVi (trùng UPDATE_PUBLIC_KEY trong crates/envi-runtime/src/update.rs).
    # Chỉ dùng python3 thật (tránh stub /usr/bin/python3 trên macOS mới chưa cài Xcode CLT bật hộp thoại đòi cài).
    REAL_PY=""
    for cand in /opt/homebrew/bin/python3 /usr/local/bin/python3 /Library/Frameworks/Python.framework/Versions/Current/bin/python3; do
        if [ -x "$cand" ]; then REAL_PY="$cand"; break; fi
    done
    if [ -z "$REAL_PY" ] && xcode-select -p >/dev/null 2>&1 && command -v python3 >/dev/null 2>&1; then
        REAL_PY="$(command -v python3)"
    fi
    if [ -n "$REAL_PY" ]; then
        "$REAL_PY" - "$TMP_DIR/SHA256SUMS.txt" "$TMP_DIR/SHA256SUMS.sig" "$TAG" <<'PY'
import hashlib, sys
P = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = (-121665 * pow(121666, P - 2, P)) % P
I = pow(2, (P - 1) // 4, P)
PUB = bytes.fromhex("9116b5988c868df98b873da29a5a281ff6eaf39ccd65ab24c986ef5cd4d2b63e")
def add(p, q):
    x1, y1, z1, t1 = p; x2, y2, z2, t2 = q
    a = ((y1 - x1) * (y2 - x2)) % P; b = ((y1 + x1) * (y2 + x2)) % P
    c = (2 * D * t1 * t2) % P; d = (2 * z1 * z2) % P
    e, f, g, h = (b - a) % P, (d - c) % P, (d + c) % P, (b + a) % P
    return ((e * f) % P, (g * h) % P, (f * g) % P, (e * h) % P)
def mul(p, n):
    r = (0, 1, 1, 0)
    while n > 0:
        if n & 1: r = add(r, p)
        p = add(p, p); n >>= 1
    return r
def dec(b):
    y = int.from_bytes(b, "little") & ((1 << 255) - 1)
    if y >= P: raise ValueError("invalid y")
    x2 = ((y * y - 1) * pow((D * y * y + 1) % P, P - 2, P)) % P
    x = pow(x2, (P + 3) // 8, P)
    if (x * x - x2) % P != 0: x = (x * I) % P
    if (x * x - x2) % P != 0: raise ValueError("no root")
    if x == 0 and (b[31] >> 7) == 1: raise ValueError("non-canonical zero")
    if (x & 1) != (b[31] >> 7): x = (-x) % P
    return (x, y, 1, (x * y) % P)
def eq(p, q):
    return (p[0] * q[2] - q[0] * p[2]) % P == 0 and (p[1] * q[2] - q[1] * p[2]) % P == 0
sums = open(sys.argv[1], "rb").read()
sig = open(sys.argv[2], "rb").read()
msg = f"EnVi {sys.argv[3]}\n".encode() + sums
if len(sig) != 64: sys.exit(1)
R, A = dec(sig[:32]), dec(PUB)
S = int.from_bytes(sig[32:], "little")
if S >= L: sys.exit(1)
By = (4 * pow(5, P - 2, P)) % P
Bx = 15112221349535400772501151409588531511454012693041857206046113283949847762202
B = (Bx, By, 1, (Bx * By) % P)
k = int.from_bytes(hashlib.sha512(sig[:32] + PUB + msg).digest(), "little") % L
if not eq(mul(B, S), add(R, mul(A, k))):
    sys.exit(1)
PY
    else
        # Dự phòng 0 phụ thuộc cho máy Mac mới tinh chưa cài Xcode CLT: osascript (JavaScriptCore BigInt) + shasum -a 512.
        SIG_HEX="$(xxd -p -c 128 "$TMP_DIR/SHA256SUMS.sig" | tr -d '\n')"
        PUB_HEX="9116b5988c868df98b873da29a5a281ff6eaf39ccd65ab24c986ef5cd4d2b63e"
        printf 'EnVi %s\n' "$TAG" | cat - "$TMP_DIR/SHA256SUMS.txt" > "$TMP_DIR/msg.bin"
        head -c 32 "$TMP_DIR/SHA256SUMS.sig" > "$TMP_DIR/hash_in.bin"
        printf '%s' "$PUB_HEX" | xxd -r -p >> "$TMP_DIR/hash_in.bin"
        cat "$TMP_DIR/msg.bin" >> "$TMP_DIR/hash_in.bin"
        K_HEX="$(shasum -a 512 "$TMP_DIR/hash_in.bin" | awk '{print $1}')"
        /usr/bin/osascript -l JavaScript - "$PUB_HEX" "$SIG_HEX" "$K_HEX" <<'JXA' >/dev/null
function run(argv) {
  const P = (1n << 255n) - 19n;
  const L = (1n << 252n) + 27742317777372353535851937790883648493n;
  const mod = (x) => ((x % P) + P) % P;
  const pow = (b, e) => { let r = 1n; b = mod(b); while (e > 0n) { if (e & 1n) r = mod(r * b); b = mod(b * b); e >>= 1n; } return r; };
  const D = mod(-121665n * pow(121666n, P - 2n));
  const I = pow(2n, (P - 1n) / 4n);
  const fromHexLe = (h) => { let v = 0n; for (let i = 0; i < h.length; i += 2) v |= BigInt(parseInt(h.slice(i, i + 2), 16)) << BigInt((i / 2) * 8); return v; };
  const add = (p, q) => {
    const a = mod((p[1] - p[0]) * (q[1] - q[0])), b = mod((p[1] + p[0]) * (q[1] + q[0]));
    const c = mod(2n * D * p[3] * q[3]), d = mod(2n * p[2] * q[2]);
    const e = mod(b - a), f = mod(d - c), g = mod(d + c), h = mod(b + a);
    return [mod(e * f), mod(g * h), mod(f * g), mod(e * h)];
  };
  const mul = (p, n) => { let r = [0n, 1n, 1n, 0n]; while (n > 0n) { if (n & 1n) r = add(r, p); p = add(p, p); n >>= 1n; } return r; };
  const dec = (h) => {
    const raw = fromHexLe(h), sign = (raw >> 255n) & 1n, y = raw & ((1n << 255n) - 1n);
    if (y >= P) throw new Error("y>=P");
    const x2 = mod((y * y - 1n) * pow(mod(D * y * y + 1n), P - 2n));
    let x = pow(x2, (P + 3n) / 8n);
    if (mod(x * x - x2) !== 0n) x = mod(x * I);
    if (mod(x * x - x2) !== 0n) throw new Error("no root");
    if (x === 0n && sign === 1n) throw new Error("non-canonical zero");
    if ((x & 1n) !== sign) x = mod(-x);
    return [x, y, 1n, mod(x * y)];
  };
  const [pubH, sigH, kH] = argv;
  if (sigH.length !== 128) throw new Error("bad sig len");
  const R = dec(sigH.slice(0, 64)), A = dec(pubH), S = fromHexLe(sigH.slice(64));
  if (S >= L) throw new Error("S>=L");
  const By = mod(4n * pow(5n, P - 2n)), Bx = 15112221349535400772501151409588531511454012693041857206046113283949847762202n;
  const B = [Bx, By, 1n, mod(Bx * By)], k = fromHexLe(kH) % L;
  const lhs = mul(B, S), rhs = add(R, mul(A, k));
  if (mod(lhs[0] * rhs[2] - rhs[0] * lhs[2]) !== 0n || mod(lhs[1] * rhs[2] - rhs[1] * lhs[2]) !== 0n) throw new Error("bad sig");
  return "OK";
}
JXA
    fi
    echo "Ed25519 signature OK ($TAG)"

    echo "==> Verifying SHA-256 checksum..."
    EXPECTED_SHA="$(awk -v f="$DMG_NAME" '$2 == f || $2 == "*"f {print $1; exit}' "$TMP_DIR/SHA256SUMS.txt")"
    ACTUAL_SHA="$(shasum -a 256 "$TMP_DIR/$DMG_NAME" | awk '{print $1}')"
    if [ -z "$EXPECTED_SHA" ] || [ "$EXPECTED_SHA" != "$ACTUAL_SHA" ]; then
        echo "ERROR: SHA-256 verification failed for $DMG_NAME (expected=$EXPECTED_SHA actual=$ACTUAL_SHA). Aborting safely." >&2
        exit 1
    fi
    echo "SHA-256 OK ($ACTUAL_SHA)"
fi

echo "==> Mounting $DMG_NAME..."
mkdir -p "$MOUNT_POINT"
hdiutil attach "$TMP_DIR/$DMG_NAME" -mountpoint "$MOUNT_POINT" -nobrowse -quiet

echo "==> Installing EnVi.app to /Applications/EnVi.app (with automatic rollback guard)..."
pkill -x EV 2>/dev/null || true
pkill -x EnVi 2>/dev/null || true
pkill -x VnKey 2>/dev/null || true
rm -rf "/Applications/EV.app" "/Applications/EnVi.app.prev"
if [ -d "/Applications/EnVi.app" ]; then
    mv "/Applications/EnVi.app" "/Applications/EnVi.app.prev"
fi
if ! cp -R "$MOUNT_POINT/EnVi.app" "/Applications/EnVi.app" || ! codesign --verify --deep --strict "/Applications/EnVi.app" 2>/dev/null; then
    echo "WARN: New EnVi.app failed verification — rolling back to previous version..." >&2
    rm -rf "/Applications/EnVi.app"
    if [ -d "/Applications/EnVi.app.prev" ]; then
        mv "/Applications/EnVi.app.prev" "/Applications/EnVi.app"
    fi
    open -g "/Applications/EnVi.app" 2>/dev/null || true
    exit 1
fi
# EnVi.app.prev còn giữ tới khi bản mới chạy ổn định (xem cuối tệp).
# Gỡ cờ quarantine & provenance (macOS Sequoia 15+) sau khi đã xác thực Ed25519 + SHA-256 + codesign
# để lần mở đầu không bao giờ bị Gatekeeper báo "damaged / Move to Trash".
xattr -dr com.apple.quarantine "/Applications/EnVi.app" 2>/dev/null || true
xattr -cr "/Applications/EnVi.app" 2>/dev/null || true
INSTALL_OK=1
# Tên cũ VnKey (đổi 24/12): chỉ gỡ sau khi bản EnVi đã cài và qua kiểm chữ ký.
rm -rf "/Applications/VnKey.app"
rm -f "$HOME/Library/LaunchAgents/io.github.npst6.VnKey.plist"
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "/Applications/EnVi.app" 2>/dev/null || true
mdimport "/Applications/EnVi.app" 2>/dev/null || true

# Khi gọi từ tự cập nhật trong app (`$1` khác rỗng), KHÔNG chạy `launchctl bootout` vì `launchd`
# sẽ giết chính tiến trình con `install-macos.sh` trước khi kịp mở lại bản mới.
if [ -z "${1:-}" ]; then
    echo "==> Registering LaunchAgent for automatic startup after reboot..."
    PLIST_DIR="$HOME/Library/LaunchAgents"
    PLIST_PATH="$PLIST_DIR/io.github.npst6.EnVi.plist"
    mkdir -p "$PLIST_DIR"
    rm -f "$PLIST_DIR/io.github.npst6.ev.plist" 2>/dev/null || true
    cat > "$PLIST_PATH" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>io.github.npst6.EnVi</string>
    <key>ProgramArguments</key>
    <array>
        <string>/Applications/EnVi.app/Contents/MacOS/EnVi</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <dict>
        <key>SuccessfulExit</key>
        <false/>
    </dict>
</dict>
</plist>
EOF
    launchctl bootout "gui/$(id -u)" "$PLIST_PATH" 2>/dev/null || true
    launchctl bootstrap "gui/$(id -u)" "$PLIST_PATH" 2>/dev/null || launchctl load "$PLIST_PATH" 2>/dev/null || true
fi

echo "==> Launching EnVi.app quietly in the menu bar (look for 'V' in your top-right menu bar)..."
if envi_wait_healthy "/Applications/EnVi.app"; then
    rm -rf "/Applications/EnVi.app.prev"
else
    if envi_rollback "/Applications/EnVi.app" "/Applications/EnVi.app.prev"; then
        echo "ERROR: The new EnVi.app did not stay running — rolled back to the previous version." >&2
    else
        echo "ERROR: EnVi.app did not stay running and there is no previous version to roll back to." >&2
    fi
    exit 1
fi

echo ""
echo "Installed & launched /Applications/EnVi.app (auto-start after reboot enabled)."
echo "Toggle Vietnamese/English: Ctrl+Shift (keep Apple keyboard on ABC)."
