# Lịch sử phiên bản EnVi (Changelog)

> Tài liệu này được sinh tự động bởi `scripts/update-changelog.py` từ Git tags & commits.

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

## [v1.0.63](https://github.com/npst6/EnVi/releases/tag/v1.0.63) — 2026-12-27

- Phát hành EnVi v1.0.63: đồng bộ 100% UI, UX, bảo mật và tính năng trên Windows, macOS và Linux (`67e16c4`)
- Đồng bộ 100% Linux (x86_64 + ARM64) với Windows & macOS (#92) (`b68dfc4`)

## [v1.0.62](https://github.com/npst6/EnVi/releases/tag/v1.0.62) — 2026-12-27

- Phát hành EnVi v1.0.62: menu gọn, tự nhường game VN, fix 5 lỗi tầng sâu, nhúng envi.dict 182k từ & ARM64 (`7e9a6ab`)
- Hồ sơ tương thích game & app VN, Scoop manifest, SLSA Attestation và README v5 (#91) (`bb17672`)
- Dọn gọn menu khay hệ thống Windows và thanh menu macOS: bỏ các nút chuyển mã & đổi chữ ít dùng (#90) (`a77d881`)

## [v1.0.61](https://github.com/npst6/EnVi/releases/tag/v1.0.61) — 2026-12-27

- Phát hành EnVi v1.0.61: cập nhật tàng hình 100% trên Windows (0 nháy bảng, 0 Inno Setup) (`507c673`)
- Cập nhật tàng hình 100% trên Windows: thay tại chỗ bằng .zip (0 nháy bảng, 0 Inno Setup) và thêm -WindowStyle Hidden vào EnVi.iss (#89) (`348f2e3`)

## [v1.0.60](https://github.com/npst6/EnVi/releases/tag/v1.0.60) — 2026-12-27

- Phát hành EnVi v1.0.60 (Sửa lỗi bấm các tab Sidebar trên macOS & Linux, đồng bộ tiêu đề cửa sổ) (`9fdf14b`)
- Sửa lỗi bấm vùng trống các tab Sidebar không ăn click trên macOS (.contentShape) và giữ sáng tab trên Linux (#88) (`4297d6b`)

## [v1.0.59](https://github.com/npst6/EnVi/releases/tag/v1.0.59) — 2026-12-27

- Phát hành EnVi v1.0.59 (Cài đặt v5 Apple/Raycast 3 hệ, Smart Transient Clipboard Remote, Gõ tắt động {date}/{time}, từ điển rời envi.dict 182k từ và PKGBUILD/Winget) (`2aa6181`)
- Bổ sung Gõ tắt động {date}/{time}/{datetime} đồng bộ 3 hệ và tự nạp từ điển mở rộng envi.dict trên macOS (#87) (`04ffda5`)
- Tự động đóng gói từ điển mở rộng envi.dict (182k từ, 284 KB) vào Release kèm Arch PKGBUILD và Winget manifest (#86) (`b7f06f0`)
- Hỗ trợ Smart Transient Clipboard cho chế độ Gõ trực tiếp trong Remote Desktop (macOS & Windows) (#85) (`c4003c4`)

## [v1.0.58](https://github.com/npst6/EnVi/releases/tag/v1.0.58) — 2026-12-27

- Phát hành EnVi v1.0.58 (Cài đặt v5 Apple/Raycast đồng bộ 3 hệ, mượt 120fps macOS, lazy-load Linux, ghim SHA release.yml, stress-fuzz 31k ca) (`40e63c2`)
- Tối ưu mượt UI/UX macOS: bỏ shadow/blur nặng GPU, cache AppLabel và gỡ nghẽn Main Thread (#84) (`305283f`)

## [v1.0.57](https://github.com/npst6/EnVi/releases/tag/v1.0.57) — 2026-12-27

- Phát hành EnVi v1.0.57 (Cài đặt v4 2 cột 0 cuộn đồng bộ 3 hệ, lõi gõ v3, WinPE-native, từ điển rời envi.dict và giảm 45 KB icon) (`96487aa`)
- Kiến trúc từ điển rời envi.dict (FNV-1a) cho WinPE/Desktop và bỏ nhúng trùng 45 KB EnVi.ico (#82) (`726453f`)
- Thiết kế lại Cài đặt v4: 2 cột đối xứng 0 cuộn, xanh lam sâu và Tab Apple Segmented đồng bộ 3 hệ (#83) (`09090d2`)
- Lõi gõ v3 (ngữ cảnh Anh-Việt, chat kéo dài, horn_swap), WinPE-native và trang trí lại README Sáng/Tối (#80) (`a58a789`)
- Tinh chỉnh UI/UX Cài đặt v3 đa nền tảng: căn thẳng tiêu đề nhóm, sửa lỗi cuộn khi đổi Sáng/Tối, nút gạt cân đối và ô gõ thử trực tiếp (#81) (`82d36d7`)

## [v1.0.56](https://github.com/npst6/EnVi/releases/tag/v1.0.56) — 2026-12-27

- Phát hành EnVi v1.0.56 (Cài đặt v2 584x468 đồng bộ 3 hệ, Alt+Shift, ESC hoàn tác 1 chạm, bảng mã trực tiếp TCVN3/VNI, tối ưu pin và bảo mật) (`3f9b9f0`)
- Bổ sung chọn bảng mã gõ trực tiếp (Unicode, TCVN3, VNI Windows) đồng bộ 3 hệ điều hành (#79) (`5f89633`)
- Đồng bộ Cài đặt v2 (584x468, 5 Tab ngang) cho macOS và Linux GTK (#74) (`73e0230`)
- Đồng bộ khóa cấu hình 3 hệ (remoteHosts/Linux defaults) và thêm danh sách từ ngoại lệ riêng neverAccentWords (#78) (`d368a6a`)
- Vá escape AppleScript cập nhật macOS, tối ưu timer tiết kiệm pin và tách hook_helpers.rs (#77) (`e4ee3e3`)
- Bổ sung tùy chọn phím chuyển Alt+Shift (Option+Shift) đồng bộ 3 hệ điều hành, giữ mặc định Ctrl+Shift (#75) (`890cc66`)
- Bổ sung tùy chọn bấm ESC hoàn tác 1 chạm về chữ gốc ASCII đồng bộ 3 hệ điều hành (#76) (`56360cc`)

## [v1.0.55](https://github.com/npst6/EnVi/releases/tag/v1.0.55) — 2026-12-27

- Cài đặt v2: cửa sổ gọn 584x468 với 5 Tab ngang viên thuốc, chữ sắc nét, thẻ nổi và xoay khóa kép 3 hệ (v1.0.55) (`1997c54`)
- Thiết kế lại Cài đặt v2: cửa sổ gọn 584x468, 5 Tab ngang viên thuốc, chữ sắc nét và thẻ nổi khối (#73) (`adc9b4b`)
- Nâng cấp UI kết hợp tinh hoa gọn 1 màn hình & nổi khối Win11 Fluent + Apple HIG (#72) (`462ddc3`)
- Nối verify_update_trusted (xoay khóa kép) đồng bộ cả 3 hệ điều hành và hiện phiên bản cập nhật trên Windows (#71) (`bb73634`)
- Sửa tự cập nhật nền trên macOS/Windows/Linux (0% rate limit api.github.com và không bị launchd giết) (v1.0.54) (`10f6e80`)
- Sửa tự cập nhật đa nền tảng: bỏ api.github.com rate limit và chặn launchd giết trình cài macOS (#70) (`a4d9a62`)
- Dùng OpenSSL 3 của Homebrew khi ký lại SHA256SUMS.sig trên runner macOS (`46462be`)
- Bổ sung sparse-checkout update.rs cho job publish-release để tự ký Ed25519 trên CI (`15aac1e`)
- Theo dõi modifier WH_KEYBOARD_LL, sửa install-windows.ps1, macOS DMG UDZO + Homebrew Cask và deploy đa máy (v1.0.53) (`65c6b1b`)
- Theo dõi trực tiếp phím modifier trong WH_KEYBOARD_LL chống race SendInput (#69) (`c94d976`)
- Bịt nốt kẽ hở phím tắt đa nền tảng và bổ sung bộ kiểm thử 120 trường hợp xấu (v1.0.52) (`fc42886`)
- Bịt nốt kẽ hở phím tắt đa nền tảng (Win/macOS/Linux) (#68) (`39203c3`)
