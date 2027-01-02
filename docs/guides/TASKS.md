# Bảng việc của EnVi

Chỉ tệp này ghi việc cần làm. Mở phiên: đọc bảng, chọn việc trên cùng làm được trên máy đang ngồi. Xong việc: xóa dòng ở đây trong cùng commit; lỗi đã sửa ghi vào `LESSONS.md`, tính năng đã có xem `CHANGELOG.md` (tự sinh).

## Cần máy Windows thật

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Gõ thử trong Word, Zalo và khởi động lại máy | Máy CI không có hai app này và không khởi động lại được | Gõ đúng câu mẫu, đăng nhập lại là EnVi tự chạy |
| Thử gợi ý tự điền không ảnh hưởng Google Docs/Notion (`CONTROL_EDIT`) | Thanh địa chỉ Chrome/Edge đã đạt trên máy CI Windows Server 26/12; Docs/Notion cần đăng nhập nên chưa thử | Gõ trong Docs/Notion không mất chữ, không nhân đôi |
| Nghe thử Cài đặt bằng Narrator và kéo sang màn hình 150% | Cây MSAA trên máy CI đã đúng (nút, nhận phím, tên kèm trạng thái); chưa nghe thật, chưa thử DPI kép | Narrator đọc đúng tên mục, kéo sang màn hình 150% sắc nét không vỡ |
| Bật bộ gõ tiếng Việt có sẵn của Windows (Telex) rồi gõ trong Notepad, Chrome, Word | `leave_vietnamese_layout` mới kiểm biên dịch và hàm chọn bố cục (02/01/2027), chưa chạy trên máy thật | EnVi tự chuyển sang bố cục Latin, gõ `tieengs vieetj` ra `tiếng việt` không lặp chữ; tắt "Tự tắt bộ gõ khác" thì không chuyển |

## Điều khiển máy khác

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Thử thật từng cặp: Safari, Chrome, Edge, app riêng × Mac, Windows | Mới có ca kiểm bằng cây giả và một tab Safari thật | Hai máy cùng bật tiếng Việt, gõ `tieengs vieetj` ra `tiếng việt` |

## Bản Mac

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Thu quyền Trợ năng rồi cấp lại lúc app đang chạy | Chưa thử thật, có thể phải mở lại app | Gõ lại được mà không cần mở lại app |
| Thêm bộ gõ tiếng Việt có sẵn của macOS rồi chọn nó | `leaveSystemVietnamese` chưa thử thật vì máy phát triển chỉ bật bố cục ABC (02/01/2027) | EnVi tự chuyển về ABC và gõ được dấu; chọn lại quá 3 lần trong 10 phút thì EnVi nhường |
| Bộ gõ đăng ký chính thức với macOS (InputMethodKit) làm đường thứ hai | Khung `macos/EnViIMK/` đã dựng được trên CI; chưa thử thật trên máy Mac khi app khác giữ khóa bàn phím | Thử thật trên máy Mac: app khác giữ khóa mà vẫn gõ được dấu |

## Gõ trên web (đo bằng phím thật trên Mac, 26/12)

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Trang nặng (mỗi lần nhập bận 60 ms) làm dấu cách nhảy chỗ | Đã đổi sang `kVK_Space (0x31)` khi chèn dấu cách trong `EnViEventTap.swift`; cần đo lại trên máy Mac thật | Câu mẫu đúng ở nhịp 60 ms/phím trên trang thử chậm |
| Gõ dồn 0–12 ms/phím đôi khi mất chữ cuối; ô gợi ý còn sai ở 30 ms | Đã rút nhịp dò gợi ý sang `[4, 12, 25]` ms; cần đo lại trên máy Mac thật ở 30 ms và 0–12 ms | Không sai ở 30 ms/phím, và có kết luận cho mức 0–12 ms |
| Gõ thử trên Gemini thật (không bấm gửi) | Chủ dự án báo còn lỗi, mới kiểm bằng trang thử | Gõ đúng bộ câu mẫu trong ô soạn của Gemini |

## Rà soát toàn dự án 02/01/2027

Nguồn: đọc mã, chưa chạy. Mục có ✔ đã mở mã đối chiếu; mục còn lại phải tái hiện bằng ca kiểm đỏ trước khi sửa (luật 5). Mỗi AI nhận một dòng, sửa xong xóa dòng trong cùng commit và ghi `LESSONS.md`.

### Nghiêm trọng

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Khóa Ed25519 đang là secret mức repo, environment `release` không có người duyệt | Đã kiểm 02/01/2027 bằng `gh secret list` và `gh api .../environments`: `ENVI_SIGNING_KEY_PEM` ở mức repo, environment `release` không có secret và không có luật bảo vệ, nên mọi thẻ `v*` đều được ký tự động. AI không đọc được giá trị khóa nên không tự chuyển được | Chủ dự án đặt khóa vào environment `release`, bật người duyệt, rồi xóa secret mức repo |
| ✔ Bản Mac không bật Hardened Runtime | `build_menubar_app.sh:150` bỏ `--options runtime` với chứng chỉ tự ký, tiến trình khác chèn được mã vào app có quyền Trợ năng; script cài tự gỡ kiểm dịch | Có ký Developer ID + notarize (cần secret ở mục Để sau), hoặc ghi rõ rủi ro trong `SECURITY.md` |
| Guard bài học vẫn là dò chuỗi, chưa phải ca kiểm hành vi | Từ 02/01/2027 chữ trong comment không còn thỏa guard (`code_only` trong `check-lessons-guard.py`), nhưng 126 guard và 14 lá chắn của `autopilot.py` vẫn chỉ xác nhận một chuỗi có mặt trong mã | Guard của lỗi hành vi được thay dần bằng ca kiểm chạy thật |
| Từ điển âm tiết hợp lệ là tổ hợp sinh máy | `sync-dictionaries.py:205-228` sinh 21.479 mục, có `bứp`, `thyn`, `đym`; âm tiết vô nghĩa chặn việc trả về tiếng Anh; `test`→`tét`, `list`→`lít` sau từ tiếng Việt | Danh sách lấy từ nguồn có thật; có số đo tỉ lệ từ Anh thường gặp bị đổi trước và sau |
| Windows ghi "TSF-first" nhưng chưa có TSF | `hook.rs:333` luôn `tsf_available: false`; `EnViTsfDll.cpp` không đăng ký, không được build, bị bộ cài xóa | Hoặc làm TSF chạy thật, hoặc sửa mọi tài liệu thành hook + `SendInput` và bỏ DLL |
| Hook phím, hook chuột, khay và Cài đặt chung một luồng | `win32_tray/window.rs:557-582`: đọc cấu hình + DPAPI, hộp chọn tệp, chuyển mã clipboard 2 triệu ký tự làm đứng phím toàn máy | Việc chậm chạy ở luồng khác; có số đo thời gian hook khi mở hộp chọn tệp |
| Linux: giao thức dòng không có số thứ tự | `ibus-engine-ev:389-400`: daemon khởi động chậm hơn 0,6 giây thì câu trả lời lệch một nhịp (chưa tái hiện) | Mỗi lệnh có mã, trả lời lệch bị bỏ; có ca kiểm daemon chậm |

### Trung bình

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Windows phát hiện ô mật khẩu muộn và hỏng im lặng | `win32_focus.rs:206-229`: cờ đặt sau 30–150 ms, `CoCreateInstance` lỗi thì luồng thoát không báo | Trong lúc chưa biết thì coi là mật khẩu; lỗi UIA được ghi nhật ký |
| Chữ "100% Offline" sai với mặc định | Tự cập nhật bật sẵn, gọi GitHub lúc mở app và mỗi 30 phút (README, `ev.xml`, metainfo, màn hình iOS) | Mọi chỗ ghi "lõi gõ offline, cập nhật tắt được" như `SECURITY.md` |
| Mac xóa bản cũ trước khi bản mới chạy được | `install-macos.sh:193,240-244` xóa `EnVi.app.prev` ngay sau `codesign --verify` | Bản cũ chỉ xóa sau khi bản mới khởi động ổn, hỏng thì tự lùi |
| Mac tải lại DMG mỗi 2 phút khi cập nhật lỗi | `EnViUpdaterAndActions.swift:206-214,343-349`: `pendingUpdateTag` không xóa, chờ chỉ 120 giây | Lỗi thì giãn dần, có trần số lần thử |
| Linux chạy `ibus restart` không kiểm lại đang rảnh | `ev_updater.py:422-424` chỉ kiểm trước khi tải | Kiểm rảnh ngay trước khi khởi động lại |
| Đường gõ từ xa làm mất clipboard lớn | `EnViKeyInjector.swift:151-166`, `win32_tray/clipboard.rs:15-155`: mục trên 4 MB hoặc không phải HGLOBAL không được trả lại | Không sao lưu đủ thì không dùng đường dán |
| Mac: trạng thái dùng chung giữa luồng chính và luồng tap không khóa | `EnViMenuBarMain.swift:530-533` với `EnViEventTap.swift:203,221,266`; `reconnectTap` có thể tạo luồng tap thứ hai | Chạy Thread Sanitizer không báo |
| Windows: ghi cấu hình từ nhiều luồng không khóa | `hook.rs:499-517`, `window.rs:224-234`, `actions.rs:43-46`: thay đổi đồng thời bị mất | Một hàng đợi ghi duy nhất, có ca kiểm |
| Bảo vệ UIPI trên Windows là mã chết | `win_os.rs:107-111` luôn trả `SameIntegrity` | Đọc mức toàn vẹn thật hoặc bỏ nhánh và sửa tài liệu |
| Self-test Windows đi đường bản thật không dùng | `src/bin/envi.rs:31-55` đặt `tsf_available: true`; `install-windows.ps1:216` bỏ qua mã thoát; `test-windows-host.ps1:24` in PASS cả khi thiếu exe | Self-test đi đúng đường hook, lỗi thì bộ cài báo |
| Phím tắt toàn cục bị nuốt, không đổi được | `hook_helpers.rs:16-83`, `EnViEventTap.swift:354-393`: Ctrl+Alt+L, Ctrl+Shift+F5/F6/F9 trùng phím của IDE | Tắt hoặc đổi được trong Cài đặt |
| Danh sách app điều khiển từ xa có 5 bản đã lệch | `adapter-linux/src/lib.rs:85`, `ibus-engine-ev`, `envi_fcitx5.cpp:183`, `EnViInputMethodService.kt:171`, `EnViKeyInjector.swift:215`, `imk_controller.rs:46` | Một nguồn trong `envi-runtime`, các bản khác sinh ra hoặc có ca kiểm so khớp |
| `config.json` là symlink: Rust bỏ qua, Python vẫn đọc | `envi-runtime/src/config_json.rs:13-16` từ chối symlink, `ev_settings_data.py` thì theo symlink nên hai bên thấy hai cấu hình | Phần Cài đặt Linux cũng từ chối symlink và báo lý do |
| Từ tự học chỉ Windows ghi xuống đĩa | `take_newly_learned_never_accent` chỉ được gọi ở `adapter-win/src/win32_tray/hook.rs`; Mac và Linux quên khi thoát | Ba nền tảng cùng ghi vào `neverAccentWords` |
| Macro khi ở tiếng Anh không chạy trên Linux | `ibus-engine-ev:609` thoát trước khi gửi phím cho daemon | Gõ tắt chạy ở chế độ E, có ca kiểm |
| Linux chặn lặp phím cả ở ô mật khẩu và terminal | `ibus-engine-ev:650` nuốt phím lặp 0,7 giây | Ô mật khẩu và app luôn tiếng Anh không bị chặn |
| fcitx5 cài tệp cấu hình nhưng thiếu `envi.so` | `install-linux.sh:156-160`; `build_deb.sh:65` tìm sai thư mục so với `ci.yml:204` | Hoặc đóng gói đủ, hoặc không cài tệp cấu hình và bỏ chữ fcitx5 khỏi README |
| APK Android luôn là bản debug, đường release chưa từng chạy | `build_apk.sh:67-81`; `build.gradle.kts:36-41` bật minify không có luật giữ cho JNI | Có bản release ký ổn định, hoặc ghi rõ là bản thử |
| iOS và EnViIMK ghi quá thực tế | `packaging/ios/` chỉ 3 tệp, không có dự án Xcode; `EnViIMKController.swift:3-4` nói chạy khi bị khóa bàn phím nhưng `imk_controller.rs:395` vẫn nhường | Tiêu đề tệp và README ghi đúng trạng thái |
| Ca kiểm yếu ở chỗ rủi ro nhất | Hook/updater/clipboard Windows và khoảng 2.700 dòng Swift không có ca hành vi; `adversarial_100_cases_tests.rs:411-420,610-615` không khẳng định gì | Fuzz vào tới lõi cho cả ba kiểu gõ; tách hàm quyết định của hook/updater ra để kiểm |
| Lõi còn 157 chỗ dùng chỉ số mảng và cắt chuỗi chưa được lint chặn | Đo 02/01/2027 bằng `cargo clippy -p core-ime -- -W clippy::indexing_slicing -W clippy::string_slice`. `verify.sh` đã chặn thêm `unreachable!`, `todo!`, `unimplemented!`; ca fuzz nay thử đủ ba kiểu gõ | Đổi dần sang `.get()` rồi bật hai lint ở mức deny cho `core-ime` |

### Nhẹ

- Tách hook Windows theo trách nhiệm: `win32_tray.rs` gộp 8 tệp bằng `include!`, `ll_keyboard_proc` dài khoảng 590 dòng; tương tự `adapter-mac/src/ffi.rs` + `ffi_extra.rs`, `ibus-engine-ev`; cờ `reverted_raw` trong `engine.rs` mang nhiều nghĩa.
- Thiếu `// SAFETY:` và `catch_unwind`: `win32_focus.rs` (22 `unsafe`, 5 chú thích), `hook.rs` (16, 4), callback `on_focus_changed` và `collect`.
- Mã chết: `transformClipboard`, `exportDiagnostics`, `toggleLaunchAtLogin` (Swift); `plan_clipboard_fallback`, `report_conflict` (Windows, Linux); `libadapter_linux.so` không ai nạp; trường `scan_code`, `virtual_key`, `legacy_inject_pacing_us` trong `ime-protocol`.
- Mac: tắt "mở cùng máy" không gọi `launchctl`; nhập macro bỏ qua kiểm khóa hợp lệ; `events.log` xoay là xóa hết; phím tắt khớp cả mã phím lẫn ký tự nên sai trên AZERTY.
- Windows: trình cập nhật báo "mới nhất" khi tải `SHA256SUMS` lỗi; `update.log` bị ghi đè; gỡ cài còn sót khóa Run và tệp; winget còn `REPLACE_WITH_RELEASE_SHA256`; mutex còn tên cũ ở `window.rs:390`.
- `LESSONS.md` hơn 100 KB bắt đọc mỗi phiên, nhiều dòng cũ không nêu ca kiểm; cần chủ dự án quyết có tách phần cũ sang tệp lưu trữ hay không.

## Để sau

- Nạp secret tài khoản Apple Developer (`APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_SPECIFIC_PASSWORD`) và SignPath Windows (`SIGNPATH_API_TOKEN`, `SIGNPATH_ORG_ID`) để tự kích hoạt ký OS trong `release.yml`.
- Hoàn thiện bộ cài `.apk` Android / ứng dụng iOS App Store (hiện CI đã kiểm biên dịch `adapter-mobile` cho `aarch64-linux-android`).
- Đóng gói hoàn chỉnh addon C++ `fcitx5` (hiện đã có cầu nối `packaging/linux/fcitx5/` dùng chung `ev-ime-daemon` + self-test).
