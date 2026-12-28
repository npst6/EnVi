# Lịch sử phiên bản EnVi (Changelog)

> Tài liệu này được sinh tự động bởi `scripts/update-changelog.py` từ Git tags & commits.

## [v1.0.83](https://github.com/npst6/EnVi/releases/tag/v1.0.83) — 2026-12-28

- Phát hành EnVi v1.0.83 (phát hành đa runner song song và sửa đóng gói Android APK) (`2c38cf4`)
- Chia release.yml ra nhiều runner song song (2 macOS, 2 Windows E2E, tách Android độc lập) và sửa src/main/kotlin cho Android APK (`857070c`)
- docs: tự động cập nhật README, phiên bản và thông tin dự án [skip ci] (`ffd0e99`)

## [v1.0.82](https://github.com/npst6/EnVi/releases/tag/v1.0.82) — 2026-12-28

- Phát hành EnVi v1.0.82 (vá lỗi c\\ nh\\ khi Mac điều khiển Windows, vá 4 lỗi remote Windows, từ điển Việt-Anh mới và tự cập nhật 30 phút) (`c54f69d`)
- Sửa lỗi c\\ nh\\ khi máy Mac điều khiển Windows (tăng maxNodes=600, lọc leafRoles và đối chiếu remoteHosts) (`8df6530`)
- Sửa 4 lỗi chữ khi điều khiển từ xa trên Windows (LLKHF_INJECTED, app native remote, VK_PACKET Unicode, hết hạn key_is_down 200ms) (`5c7df5a`)
- Nâng cấp toàn bộ từ điển Việt–Anh: +383 thuật ngữ Anh/AI/Dev/ngân hàng VN, +356 cụm từ Việt (+61% vn_pairs), giảm 7x dương tính giả Bloom filter và vá đồng bộ sidecar envi.dict (`a70f3a7`)
- Thêm biểu tượng mipmap/ic_launcher cho Android APK (`300ee17`)
- Rút chu kỳ tự cập nhật ngầm xuống 30 phút (3 HĐH) và kích kiểm tra khi bấm icon khay Windows (`9f19e9f`)
- docs: tự động cập nhật README, phiên bản và thông tin dự án [skip ci] (`e4acbb1`)

## [v1.0.81](https://github.com/npst6/EnVi/releases/tag/v1.0.81) — 2026-12-28

- Phát hành EnVi v1.0.81 (xác nhận xanh 4 nền tảng Windows, Linux, macOS và Android APK) (`0babad2`)
- Sửa 3 lỗi CI phát hành v1.0.80: trả về macos-15, ép JDK 17 cho Gradle Android và giữ 600ms settle cho phím dồn Edge (`04c7f9d`)
- docs: tự động cập nhật README, phiên bản và thông tin dự án [skip ci] (`f0bab0a`)

## [v1.0.80](https://github.com/npst6/EnVi/releases/tag/v1.0.80) — 2026-12-28

- Phát hành EnVi v1.0.80 (tách gọn UI dưới 510 dòng, tăng tốc stress test lõi, hỗ trợ đóng gói Android APK và chuyển runner macOS sang macos-14) (`a4c5ebf`)
- Dùng pub(crate) cho kiểu nội bộ quick_menu để triệt tiêu cảnh báo is private trên rust-analyzer (`ca06945`)
- Đưa quick_menu_paint.rs làm module con của quick_menu để sạch 0 cảnh báo rust-analyzer (`8463390`)
- Tăng tốc stress test lõi (tái dùng Engine + 4 luồng) và chuyển runner macOS sang macos-14 (`5e12be0`)
- Gỡ 4 tham chiếu secret ANDROID_* chưa tạo khỏi release.yml để sạch cảnh báo YAML (`ac5a7da`)
- Ghim Gradle 8.11.1 (SHA 40 ký tự) và hỗ trợ ký release Android APK trong release.yml (`5edaf1c`)
- Hoàn thiện đóng gói Android APK (arm64-v8a) bằng Gradle + NDK trong release.yml (`a34d3c4`)
- Gộp 2 job macOS vào 1 runner macos-15 để giảm một nửa nghẽn hàng đợi CI (`9c40924`)
- Tách quick_menu.rs và SettingsPages.swift dưới 510 dòng để tránh chạm trần 800 dòng (`dab9708`)
- Tăng tốc CI: bỏ cài thừa rust-toolchain trên Windows, tối ưu mutate-core (2,3x), cắt sleep thừa E2E và lọc vùng thay đổi (`0b56d0f`)
- docs: tự động cập nhật README, phiên bản và thông tin dự án [skip ci] (`a694da8`)

## [v1.0.79](https://github.com/npst6/EnVi/releases/tag/v1.0.79) — 2026-12-28

- Phát hành EnVi v1.0.79 (phát hành siêu tốc mục tiêu 5 giây) (`555f6ac`)
- Tối ưu release_fast.py mục tiêu ~5s (build trước khi đổi version, zip 430 KB, đo từng pha) (`a383219`)
- docs: tự động cập nhật README, phiên bản và thông tin dự án [skip ci] (`fdaa374`)

## [v1.0.78](https://github.com/npst6/EnVi/releases/tag/v1.0.78) — 2026-12-28

- Phát hành EnVi v1.0.78 (ép tốc độ phát hành nhanh xuống dưới 10 giây) (`a8b7c37`)
- Ép phát hành nhanh cục bộ xuống <= 10s (opt-level=0 + tải 1 tệp zip) (`73be0e2`)
- docs: tự động cập nhật README, phiên bản và thông tin dự án [skip ci] (`ba4fc33`)

## [v1.0.77](https://github.com/npst6/EnVi/releases/tag/v1.0.77) — 2026-12-28

- Phát hành EnVi v1.0.77 (phát hành siêu nhanh dưới 10 giây và sửa đường dẫn E2E hậu kiểm) (`fafc39e`)
- Tối ưu release_fast.py xuống <= 10s (build tăng dần song song git push) và sửa đường dẫn E2E hậu kiểm (`318fad6`)
- docs: tự động cập nhật README, phiên bản và thông tin dự án [skip ci] (`26709a8`)

## [v1.0.76](https://github.com/npst6/EnVi/releases/tag/v1.0.76) — 2026-12-28

- Phát hành EnVi v1.0.76 (tối ưu tốc độ phát hành CI và thêm phát hành nhanh cục bộ dưới 30 giây) (`fd9dc1d`)
- Tăng tốc phát hành EnVi: tách E2E song song trên CI (~80s) và thêm release_fast.py cục bộ (<= 30s) (`d24951e`)
- chore(autopilot): cập nhật báo cáo tự kiểm toán 14 lá chắn và đề xuất tối ưu tuần (`08c7bdd`)

## [v1.0.75](https://github.com/npst6/EnVi/releases/tag/v1.0.75) — 2026-12-28

- Phát hành EnVi v1.0.75 (huy hiệu nổi V/E thoáng qua 0,7s, nút Khôi phục mặc định, ô gõ thử nhanh & thẻ TCVN3/VNI trên Windows) (`124dab3`)
- Thêm huy hiệu nổi V/E thoáng qua 0,7s (0 cướp tiêu điểm), nút Khôi phục mặc định và cập nhật ảnh chụp Cài đặt mới nhất (`4f05e34`)
- Hoàn thiện UI đợt cuối: ô Gõ thử nhanh trong thẻ Hero Windows, huy hiệu bảng mã TCVN3/VNI trên Menu nhanh và ví dụ song ngữ web demo (`d16e18e`)

## [v1.0.74](https://github.com/npst6/EnVi/releases/tag/v1.0.74) — 2026-12-28

- Phát hành EnVi v1.0.74 (nâng cấp UI/UX 3 HĐH: viên trượt động, Windows 11 Acrylic, Keycap pills, Toast HUD, 1 chạm bỏ qua app, khay V theo 5 màu nhấn) (`0257b93`)
- ci: bump actions/attest-build-provenance from 2.4.0 to 4.2.2 (#103) (`7fca899`)
- ci: bump dependabot/fetch-metadata from 2 to 3 (#102) (`e14c9d3`)
- Nâng cấp thẩm mỹ đợt 2: viên trượt động thanh phân đoạn, Windows 11 Acrylic menu nhanh, khay V theo 5 màu nhấn, sửa nhanh gõ tắt và dải tóm tắt trang Thông tin (`2d2828a`)
- Nâng cấp UI/UX 3 HĐH: đồng bộ nhãn, Keycap pills, Toast HUD nổi, nút 1 chạm bỏ qua app và kiểm hợp lệ/tìm nhanh gõ tắt (`a148b42`)

## [v1.0.73](https://github.com/npst6/EnVi/releases/tag/v1.0.73) — 2026-12-28

- Phát hành EnVi v1.0.73 (vá nóng đơ bàn phím điều khiển từ xa trên WH_KEYBOARD_LL + DPAPI neverAccentWords + Linux IBus/fcitx5) (`116798c`)
- Sửa đợt 3 (#115, #127, #31, #62, #120, #37/#52, web demo): niêm phong neverAccentWords, đồng bộ MODE/REVERT_RAW IBus, COMMIT_CURSOR fcitx5, ghim SHA CI (`2f80e76`)

## [v1.0.72](https://github.com/npst6/EnVi/releases/tag/v1.0.72) — 2026-12-28

- Phát hành EnVi v1.0.72 (28 bản sửa đợt 2: Remote Desktop FIFO, VNI Backspace, VIQR, CJK macOS, fcitx5, WASM) (`b8f851e`)
- Sửa lỗi gán sớm last_fg_hwnd trong adopt_foreground_app làm bỏ qua on_focus_changed (`097d5cd`)
- Sửa toàn bộ 12 lỗi mới phát hiện (Remote Desktop FIFO, adopt_foreground_app, Composition VNI, nhập macro URL, fcitx5, WASM, Linux TZ/clipboard) (`488995d`)
- Sửa thêm #75, #88, #117, #94 (VNI Windows Backspace, CSS GTK sidebar, Android 0 quyền mạng, verify.ps1) (`26b17e1`)
- Sửa thêm 12 nhược điểm đợt 2 (#79, #128, #72, #107, #108, #83, #109, #50, #110, #106, #102, #32/#113) (`fee04c6`)

## [v1.0.71](https://github.com/npst6/EnVi/releases/tag/v1.0.71) — 2026-12-28

- Phát hành EnVi v1.0.71 (sửa các lỗi High/Medium/Low từ rà soát 2026-12-28) (`001a033`)
- Sửa thêm 9 mục Low từ báo cáo rà soát (Windows, macOS, kiểm thử P99 và mutate-core) (`274a477`)
- Sửa lỗi Low (#130, #131, #98, #122, #124): chốt HotkeyRevertRaw sau ô mật khẩu, tính {cursor} theo bảng mã VNI, hỗ trợ UTF-16/= trên macOS, chừa Ctrl+Option+Z và chống rớt trạng thái khay V/E (`3f52de1`)
- Sửa lỗi Medium CI, bảo mật & tài liệu (#27, #29, #36, #40, #52/#87): chặn tự gộp github-actions, kiểm khớp tag Cargo.toml, lọc path install-* và đồng bộ AUTOPILOT.md (`d187f87`)
- Sửa lỗi Medium macOS & Mobile (#68, #60/#84, #89): chốt chữ trong EnViIMK, nhãn VoiceOver macOS, onUpdateSelection và KEYCODE_DEL trên Android (`3af95c9`)
- Sửa lỗi Medium Linux (#35, #56/#61/#64, #65, #38/#67): bảo vệ sealed khi thiếu secret.key, gửi lại TZ/FOCUS khi dựng daemon, sửa unescape IPC và tên envi.so (`f6f7fea`)
- Sửa lỗi Medium Windows (#73, #82): đồng bộ đường dẫn config.json Portable cho Cài đặt và nhả INSTANCE_MUTEX trước khi chạy quyền quản trị (`1461534`)
- Sửa lỗi Medium lõi IME (#77, #80, #76, #78, #42): chống panic RTF UTF-8, chặn dấu nhảy qua dấu gạch nối, bung macro trước dấu chấm và giữ thứ tự chuỗi >64 ký tự (`fade623`)
- Chốt mục High chính sách (#1, #2, #7, #11): đồng bộ AGENTS.md luật 9 và thêm environment: release bảo vệ khóa ký (`5e6cacb`)
- Sửa lỗi High CI & Release (#5, #6, #8, #9): đẩy --atomic, đủ 2 DMG macOS, chặn nuốt lỗi -Exe và typecheck Swift trong verify.sh (`2dbabe3`)
- Sửa lỗi High macOS & Mobile (#4/#18, #12-#15, #25): tôn trọng autoUpdate trên macOS, sửa V/E hoa, ô mật khẩu, Enter và composing trên Android/iOS (`f54e7bc`)
- Sửa lỗi High Linux (#16, #17, #24): chặn vòng tự cập nhật .deb, thêm -L cho curl và chốt preedit trong do_reset (`a1fd167`)

## [v1.0.70](https://github.com/npst6/EnVi/releases/tag/v1.0.70) — 2026-12-28

- Phát hành EnVi v1.0.70 (khắc phục tổng kiểm toán đa nền tảng: lõi IME, {cursor}, tùy chọn tắt tự cập nhật, Linux IPC/IBus/fcitx5, Windows/TSF, macOS IMK, Android/iOS và thứ tự ký SignPath) (`4ffb4d8`)
- Bổ sung KEY_Tab và KEY_KP_0..9 vào FakeIBus trong kiểm thử đơn vị Linux (`ad5f212`)
- Khắc phục toàn bộ nhược điểm kiểm toán đa nền tảng (lõi IME, Windows/TSF, Linux IPC/IBus/fcitx5, macOS IMK, Android/iOS, tự cập nhật opt-out và thứ tự ký SignPath) (`3d37a90`)
- Tăng tốc CI/CD: tách nhỏ và chạy song song Windows (3 runner) & macOS (2 runner) (#101) (`e9f72f4`)

## [v1.0.69](https://github.com/npst6/EnVi/releases/tag/v1.0.69) — 2026-12-28

- Phát hành EnVi v1.0.69 (tự học từ không bỏ dấu, gõ tắt {cursor} + nhập UTF-16, chuyển mã RTF Linux, chuẩn Apple HIG 216px, 3 thẻ giao diện & 5 màu nhấn đồng bộ 3 nền tảng) (`f56653f`)
- Thêm 5 màu nhấn (accentColor) và 3 thẻ xem trước giao diện thu nhỏ đồng bộ Windows, macOS, Linux (#100) (`0d9fb56`)
- Nâng cấp giao diện đồng bộ 3 nền tảng và đổi thứ tự Sáng - Tối - Hệ thống (#99) (`72c0f84`)
- Tự học từ không bỏ dấu cục bộ, gõ tắt {cursor} + nhập tệp UTF-16 cũ, chuyển mã RTF cho Linux và xả RAM WinHTTP (#98) (`04eff35`)

## [v1.0.68](https://github.com/npst6/EnVi/releases/tag/v1.0.68) — 2026-12-27

- Phát hành EnVi v1.0.68 (nạp nóng từ điển mở rộng envi.dict trên mọi nền tảng) (`432ebbb`)
- Cho phép nạp nóng từ điển mở rộng envi.dict bằng RwLock thay vì OnceLock để lưu và đồng bộ bản mới trên mọi nền tảng (#97) (`0dd15eb`)

## [v1.0.67](https://github.com/npst6/EnVi/releases/tag/v1.0.67) — 2026-12-27

- Phát hành EnVi v1.0.67 (cắt RAM Working Set Windows và ưu tiên nạp envi.dict mới nhất) (`bb21f7a`)
- Tối ưu RAM Windows (Working Set trim + 128KB stack) và ưu tiên nạp envi.dict mới (#96) (`b741043`)

## [v1.0.66](https://github.com/npst6/EnVi/releases/tag/v1.0.66) — 2026-12-27

- Phát hành EnVi v1.0.66: chuyển mã RTF giữ định dạng Word/Excel (Win+Mac), Portable USB, mở rộng envi.dict & hỗ trợ Mac Intel/Apple Silicon (`2133b68`)
- Chuyển mã RTF giữ định dạng Word/Excel, Portable USB, mở rộng từ điển envi.dict & hướng dẫn phân phối OSS (#95) (`9ebeb1e`)

## [v1.0.65](https://github.com/npst6/EnVi/releases/tag/v1.0.65) — 2026-12-27

- Phát hành EnVi v1.0.65: tối ưu dung lượng triệt để trên cả 3 hệ (macOS ULMO <1MB, Win zip ~578KB, Linux deb ~471KB) + tự đồng bộ envi.dict theo SHA-256 (`ad89475`)
- Tối ưu dung lượng triệt để + tự đồng bộ từ điển envi.dict theo SHA-256 & Ed25519 trên cả 3 hệ (#94) (`87c23c5`)

## [v1.0.64](https://github.com/npst6/EnVi/releases/tag/v1.0.64) — 2026-12-27

- Phát hành EnVi v1.0.64: ép tự cập nhật nhanh 5 giây trên cả 3 hệ và tối ưu kiến trúc 0-allocation (`e33d27d`)
- Ép tự cập nhật nhanh sau 5 giây ngơi tay trên cả 3 hệ (Windows, macOS, Linux) (#93) (`10858f8`)
- Phát hành EnVi v1.0.63: đồng bộ 100% UI, UX, bảo mật và tính năng trên Windows, macOS và Linux (`67e16c4`)
- Đồng bộ 100% Linux (x86_64 + ARM64) với Windows & macOS (#92) (`b68dfc4`)
- Phát hành EnVi v1.0.62: menu gọn, tự nhường game VN, fix 5 lỗi tầng sâu, nhúng envi.dict 182k từ & ARM64 (`7e9a6ab`)
- Hồ sơ tương thích game & app VN, Scoop manifest, SLSA Attestation và README v5 (#91) (`bb17672`)
- Dọn gọn menu khay hệ thống Windows và thanh menu macOS: bỏ các nút chuyển mã & đổi chữ ít dùng (#90) (`a77d881`)
- Phát hành EnVi v1.0.61: cập nhật tàng hình 100% trên Windows (0 nháy bảng, 0 Inno Setup) (`507c673`)
- Cập nhật tàng hình 100% trên Windows: thay tại chỗ bằng .zip (0 nháy bảng, 0 Inno Setup) và thêm -WindowStyle Hidden vào EnVi.iss (#89) (`348f2e3`)
- Phát hành EnVi v1.0.60 (Sửa lỗi bấm các tab Sidebar trên macOS & Linux, đồng bộ tiêu đề cửa sổ) (`9fdf14b`)
- Sửa lỗi bấm vùng trống các tab Sidebar không ăn click trên macOS (.contentShape) và giữ sáng tab trên Linux (#88) (`4297d6b`)
- Phát hành EnVi v1.0.59 (Cài đặt v5 Apple/Raycast 3 hệ, Smart Transient Clipboard Remote, Gõ tắt động {date}/{time}, từ điển rời envi.dict 182k từ và PKGBUILD/Winget) (`2aa6181`)
