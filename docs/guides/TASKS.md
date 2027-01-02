# Bảng việc của EnVi

Chỉ tệp này ghi việc cần làm. Mở phiên: đọc bảng, chọn việc trên cùng làm được trên máy đang ngồi. Xong việc: xóa dòng ở đây trong cùng commit; lỗi đã sửa ghi vào `LESSONS.md`, tính năng đã có xem `CHANGELOG.md` (tự sinh).

## Cần máy Windows thật

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Gõ thử trong Word, Zalo và khởi động lại máy | Máy CI không có hai app này và không khởi động lại được | Gõ đúng câu mẫu, đăng nhập lại là EnVi tự chạy |
| Thử gợi ý tự điền không ảnh hưởng Google Docs/Notion (`CONTROL_EDIT`) | Thanh địa chỉ Chrome/Edge đã đạt trên máy CI Windows Server 26/12; Docs/Notion cần đăng nhập nên chưa thử | Gõ trong Docs/Notion không mất chữ, không nhân đôi |
| Nghe thử Cài đặt bằng Narrator và kéo sang màn hình 150% | Cây MSAA trên máy CI đã đúng (nút, nhận phím, tên kèm trạng thái); chưa nghe thật, chưa thử DPI kép | Narrator đọc đúng tên mục, kéo sang màn hình 150% sắc nét không vỡ |

## Điều khiển máy khác

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Thử thật từng cặp: Safari, Chrome, Edge, app riêng × Mac, Windows | Mới có ca kiểm bằng cây giả và một tab Safari thật | Hai máy cùng bật tiếng Việt, gõ `tieengs vieetj` ra `tiếng việt` |

## Bản Mac

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Thu quyền Trợ năng rồi cấp lại lúc app đang chạy | Chưa thử thật, có thể phải mở lại app | Gõ lại được mà không cần mở lại app |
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
| ✔ Chặn phát hành bằng kiểm thử trong `release.yml` | `publish-release` chỉ chờ các job build, không có `cargo test`/clippy; `verify-windows-e2e` không nằm trong `needs`; tự cập nhật mặc định bật nên thẻ lỗi tới máy người dùng | Thẻ có ca kiểm đỏ thì không tạo được release |
| ✔ `scripts/release_fast.py` phát hành bản chưa kiểm, thiếu tệp | Dựng exe trước khi nâng phiên bản, không chạy verify, release chỉ có một zip; link `latest` của `.dmg`/`.deb`/`Setup.exe` 404 và chưa có chữ ký cho tới khi CI xong | Release chỉ công khai khi đủ tệp, đủ `SHA256SUMS` và chữ ký; exe mang đúng số phiên bản |
| Xác định khóa Ed25519 nằm ở secret mức repo hay environment `release` | `release.py:109` và `bootstrap-dev.py:45` dò bằng `gh secret list --repo`; nếu ở mức repo thì lớp người duyệt vô tác dụng, mọi thẻ `v*` đều được ký tự động | Khóa chỉ ở environment có người duyệt, tài liệu ghi đúng |
| ✔ Bản Mac không bật Hardened Runtime | `build_menubar_app.sh:150` bỏ `--options runtime` với chứng chỉ tự ký, tiến trình khác chèn được mã vào app có quyền Trợ năng; script cài tự gỡ kiểm dịch | Có ký Developer ID + notarize (cần secret ở mục Để sau), hoặc ghi rõ rủi ro trong `SECURITY.md` |
| Guard bài học và lá chắn chỉ dò chuỗi con | `check-lessons-guard.py` có 114 phép `needle in txt`, `autopilot.py:157-185` tương tự; comment cũng thỏa (vd `"macos-15"` khớp `macos-15-intel`) | Guard của lỗi hành vi được thay bằng ca kiểm chạy thật; phần dò chuỗi còn lại khớp theo ngữ cảnh |
| ✔ Dấu nối sau từ không dấu khóa cả cụm thành chữ thô | `core-ime/src/engine.rs:537,629`: `anh/chij`, `nam/nuwx`, `TP.DDaf`, `Anh-Vieetj` không ra dấu; ca kiểm chỉ có `vieetj/anh` | Các cụm trên ra đúng, `e-sim`, `U-23`, URL, email vẫn giữ nguyên |
| ✔ Nguyên âm đơn viết hoa bị trả về tiếng Anh | `smart_restore.rs:393`: `AS/OS/US/IS/OF/IF/OR` luôn trả chữ thô nên `CHAAU AS` ra `CHÂU AS` | Dòng toàn chữ hoa tiếng Việt ra `CHÂU Á`; `OS`, `US` trong câu tiếng Anh vẫn giữ |
| ✔ Bộ chuyển RTF có thể panic | `rtf.rs:115` nhảy `j += 4` sau dấu nháy thoát không kiểm hai byte hex ASCII; đầu vào như `\u7871\'ế` cắt giữa UTF-8 | Có ca đỏ với đầu vào đó, hàm trả kết quả không panic |
| Từ điển âm tiết hợp lệ là tổ hợp sinh máy | `sync-dictionaries.py:205-228` sinh 21.479 mục, có `bứp`, `thyn`, `đym`; âm tiết vô nghĩa chặn việc trả về tiếng Anh; `test`→`tét`, `list`→`lít` sau từ tiếng Việt | Danh sách lấy từ nguồn có thật; có số đo tỉ lệ từ Anh thường gặp bị đổi trước và sau |
| Windows ghi "TSF-first" nhưng chưa có TSF | `hook.rs:333` luôn `tsf_available: false`; `EnViTsfDll.cpp` không đăng ký, không được build, bị bộ cài xóa | Hoặc làm TSF chạy thật, hoặc sửa mọi tài liệu thành hook + `SendInput` và bỏ DLL |
| Hook phím, hook chuột, khay và Cài đặt chung một luồng | `win32_tray/window.rs:557-582`: đọc cấu hình + DPAPI, hộp chọn tệp, chuyển mã clipboard 2 triệu ký tự làm đứng phím toàn máy | Việc chậm chạy ở luồng khác; có số đo thời gian hook khi mở hộp chọn tệp |
| ✔ Bộ canh hook chết bị chuột che | `hook_helpers.rs:114-119`: hook chuột cũng cập nhật `LAST_HOOK_TICK`; Windows gỡ riêng hook bàn phím thì rê chuột là không cài lại | Nhịp bàn phím và chuột tách riêng, có ca kiểm cho hàm quyết định |
| ✔ Nhận diện điều khiển từ xa theo tiêu đề và chuỗi con URL | `RemoteTab.swift:39,71` (tiêu đề chứa `teamviewer`, `anydesk`…) và `ibus-engine-ev:37-71` (`github.com/rustdesk`) làm trang thường ra chữ thô | Mọi nền tảng dùng chung `url_is_remote_desktop` của `envi-runtime`; trang tìm kiếm có các từ đó vẫn gõ được dấu |
| ✔ Mặc định tự tắt bộ gõ khác không hỏi | `quitRivals = true` (`EnViConfig.swift:25`, `envi-runtime/src/lib.rs:136`): khớp tên chứa `viet`/`telex`, buộc thoát sau 2 giây | CẦN CHỦ DỰ ÁN QUYẾT: đổi mặc định thành tắt hoặc hỏi trước |
| ✔ Linux: nhớ V/E theo app lệch với daemon | `ibus-engine-ev:462-465` khôi phục `_vn_enabled` nhưng chỉ gửi `FOCUS`, không gửi `MODE` | Đổi app xong gõ đúng chế độ đã nhớ, có ca kiểm với daemon thật |
| Linux: giao thức dòng không có số thứ tự | `ibus-engine-ev:389-400`: daemon khởi động chậm hơn 0,6 giây thì câu trả lời lệch một nhịp (chưa tái hiện) | Mỗi lệnh có mã, trả lời lệch bị bỏ; có ca kiểm daemon chậm |

### Trung bình

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Bộ ghi phím Mac lưu chữ thật ở mọi app | `adapter-mac/src/imk_controller.rs:417-451` giữ 400 phím, Ctrl+Opt+L xuất ra `loi-go/` không bao giờ dọn; trái luật che phím mặc định | CẦN CHỦ DỰ ÁN QUYẾT: che mặc định hoặc tự dọn tệp sau N ngày |
| Windows phát hiện ô mật khẩu muộn và hỏng im lặng | `win32_focus.rs:206-229`: cờ đặt sau 30–150 ms, `CoCreateInstance` lỗi thì luồng thoát không báo | Trong lúc chưa biết thì coi là mật khẩu; lỗi UIA được ghi nhật ký |
| Chữ "100% Offline" sai với mặc định | Tự cập nhật bật sẵn, gọi GitHub lúc mở app và mỗi 30 phút (README, `ev.xml`, metainfo, màn hình iOS) | Mọi chỗ ghi "lõi gõ offline, cập nhật tắt được" như `SECURITY.md` |
| Mac xóa bản cũ trước khi bản mới chạy được | `install-macos.sh:193,240-244` xóa `EnVi.app.prev` ngay sau `codesign --verify` | Bản cũ chỉ xóa sau khi bản mới khởi động ổn, hỏng thì tự lùi |
| Mac tải lại DMG mỗi 2 phút khi cập nhật lỗi | `EnViUpdaterAndActions.swift:206-214,343-349`: `pendingUpdateTag` không xóa, chờ chỉ 120 giây | Lỗi thì giãn dần, có trần số lần thử |
| Linux chạy `ibus restart` không kiểm lại đang rảnh | `ev_updater.py:422-424` chỉ kiểm trước khi tải | Kiểm rảnh ngay trước khi khởi động lại |
| Homebrew và AUR không kiểm chữ ký | `packaging/macos/ev.rb:5` `sha256 :no_check`, `PKGBUILD:19` `SKIP` | Có SHA thật do bước phát hành điền |
| Đường gõ từ xa làm mất clipboard lớn | `EnViKeyInjector.swift:151-166`, `win32_tray/clipboard.rs:15-155`: mục trên 4 MB hoặc không phải HGLOBAL không được trả lại | Không sao lưu đủ thì không dùng đường dán |
| Mac: trạng thái dùng chung giữa luồng chính và luồng tap không khóa | `EnViMenuBarMain.swift:530-533` với `EnViEventTap.swift:203,221,266`; `reconnectTap` có thể tạo luồng tap thứ hai | Chạy Thread Sanitizer không báo |
| Windows: ghi cấu hình từ nhiều luồng không khóa | `hook.rs:499-517`, `window.rs:224-234`, `actions.rs:43-46`: thay đổi đồng thời bị mất | Một hàng đợi ghi duy nhất, có ca kiểm |
| Bảo vệ UIPI trên Windows là mã chết | `win_os.rs:107-111` luôn trả `SameIntegrity` | Đọc mức toàn vẹn thật hoặc bỏ nhánh và sửa tài liệu |
| Self-test Windows đi đường bản thật không dùng | `src/bin/envi.rs:31-55` đặt `tsf_available: true`; `install-windows.ps1:216` bỏ qua mã thoát; `test-windows-host.ps1:24` in PASS cả khi thiếu exe | Self-test đi đúng đường hook, lỗi thì bộ cài báo |
| Phím tắt toàn cục bị nuốt, không đổi được | `hook_helpers.rs:16-83`, `EnViEventTap.swift:354-393`: Ctrl+Alt+L, Ctrl+Shift+F5/F6/F9 trùng phím của IDE | Tắt hoặc đổi được trong Cài đặt |
| Danh sách app điều khiển từ xa có 5 bản đã lệch | `adapter-linux/src/lib.rs:85`, `ibus-engine-ev`, `envi_fcitx5.cpp:183`, `EnViInputMethodService.kt:171`, `EnViKeyInjector.swift:215`, `imk_controller.rs:46` | Một nguồn trong `envi-runtime`, các bản khác sinh ra hoặc có ca kiểm so khớp |
| Hai bộ đọc JSON cho cùng `config.json` khác nhau | `envi-runtime/src/config_json.rs`: thoát `\b`/`\f` thành chữ `b`/`f` (571), rác sau phần tử vẫn nhận (20-30), một macro không phải chuỗi làm rơi các macro sau (631), symlink bị bỏ qua (13-16) | Bộ ca kiểm chung chạy cho cả Rust và Python cho cùng kết quả |
| Tự học từ ngoại lệ đếm cả lần tự trả về tiếng Anh, chỉ Windows ghi đĩa | `engine/boundary.rs:101-103`, `recall.rs:319-347`; tài liệu ghi "chủ động hoàn tác" | Chỉ đếm hoàn tác của người dùng; ba nền tảng xử lý như nhau |
| Macro khi ở tiếng Anh không chạy trên Linux | `ibus-engine-ev:609` thoát trước khi gửi phím cho daemon | Gõ tắt chạy ở chế độ E, có ca kiểm |
| Linux chặn lặp phím cả ở ô mật khẩu và terminal | `ibus-engine-ev:650` nuốt phím lặp 0,7 giây | Ô mật khẩu và app luôn tiếng Anh không bị chặn |
| fcitx5 cài tệp cấu hình nhưng thiếu `envi.so` | `install-linux.sh:156-160`; `build_deb.sh:65` tìm sai thư mục so với `ci.yml:204` | Hoặc đóng gói đủ, hoặc không cài tệp cấu hình và bỏ chữ fcitx5 khỏi README |
| APK Android luôn là bản debug, đường release chưa từng chạy | `build_apk.sh:67-81`; `build.gradle.kts:36-41` bật minify không có luật giữ cho JNI | Có bản release ký ổn định, hoặc ghi rõ là bản thử |
| iOS và EnViIMK ghi quá thực tế | `packaging/ios/` chỉ 3 tệp, không có dự án Xcode; `EnViIMKController.swift:3-4` nói chạy khi bị khóa bàn phím nhưng `imk_controller.rs:395` vẫn nhường | Tiêu đề tệp và README ghi đúng trạng thái |
| Bản gõ thử web mất từ cuối trước mỗi lần xuống dòng | `envi-wasm/src/lib.rs:169-201`: `envi_wasm_finalize_word` không nối vào `st.committed` | Có ca kiểm nhiều dòng đạt |
| Ca kiểm yếu ở chỗ rủi ro nhất | Hook/updater/clipboard Windows và khoảng 2.700 dòng Swift không có ca hành vi; `fuzz_stress_tests.rs:39,61` lệch epoch nên VNI/VIQR không vào lõi; `adversarial_100_cases_tests.rs:411-420,610-615` không khẳng định gì | Fuzz vào tới lõi cho cả ba kiểu gõ; tách hàm quyết định của hook/updater ra để kiểm |
| Quét đủ `ENVI_QUET_DU` không chạy ở đâu | `delete_retype_tests.rs:232`, `human_typing_tests.rs:273` mặc định chỉ chạy mẫu | Chạy trong job đêm |
| CI chỉ xét commit cuối, bot đẩy thẳng main | `ci.yml:45` dùng `HEAD~1..HEAD`; `auto-format.yml`, `update-readme.yml` đẩy kèm `[skip ci]`; action ngoài `release.yml` chưa ghim SHA; build phát hành thiếu `--locked` | So với commit đã kiểm gần nhất; mọi action ghim SHA |
| Job Mac/ARM/Android hỏng vẫn xanh, bước gắn tệp muộn có thể ghi đè checksum | `release.yml:21,249,280` `continue-on-error`; `:404` `touch SHA256SUMS.txt` khi tải lỗi; `release.py:226-243` và CI cùng ghi một release | Tải lỗi thì dừng; chỉ một nơi ghi `SHA256SUMS` |
| "Zero panic" chỉ kiểm bằng grep | `verify.sh:80` bỏ sót chỉ số mảng, cắt chuỗi, `unreachable!`; bốn crate adapter không kế thừa lint của workspace | Bật `clippy::indexing_slicing` cho lõi hoặc fuzz có mục tiêu không panic |
| Tài liệu và luật mâu thuẫn nhau | Số cổng 8/10, số manifest 13/16/22, chu kỳ cập nhật 6 giờ/30 phút, cỡ từ điển 182.193/198.261, trần WASM 200/450 KB | Mỗi con số có một nguồn, các chỗ khác sinh ra từ đó |
| Phát hành cho nền tảng chưa gõ thật | `DEVELOPMENT_RULES.md:100` cấm, nhưng các việc máy Windows thật ở trên chưa xong mà vẫn phát hành | CẦN CHỦ DỰ ÁN QUYẾT: giữ luật hay nới luật |

### Nhẹ

- Tách hook Windows theo trách nhiệm: `win32_tray.rs` gộp 8 tệp bằng `include!`, `ll_keyboard_proc` dài khoảng 590 dòng; tương tự `adapter-mac/src/ffi.rs` + `ffi_extra.rs`, `ibus-engine-ev`; cờ `reverted_raw` trong `engine.rs` mang nhiều nghĩa.
- Thiếu `// SAFETY:` và `catch_unwind`: `win32_focus.rs` (22 `unsafe`, 5 chú thích), `hook.rs` (16, 4), callback `on_focus_changed` và `collect`.
- Mã chết: `transformClipboard`, `exportDiagnostics`, `toggleLaunchAtLogin` (Swift); `plan_clipboard_fallback`, `report_conflict` (Windows, Linux); `libadapter_linux.so` không ai nạp; trường `scan_code`, `virtual_key`, `legacy_inject_pacing_us` trong `ime-protocol`.
- Lõi: `bypassed_apps` không có trần và không gỡ được (`engine.rs:115,242`); `last_seq` về 0 sau mỗi ranh giới từ (`engine.rs:312`); TCVN3 mất chữ hoa có dấu (`charset.rs:149-155`); VIQR + viết hoa đầu câu sai với `ma. toi`; macro có khóa chứa dấu không bao giờ chạy; `rush_typing_tests.rs:81` ghim kết quả sai `có đuợ`.
- Mac: tắt "mở cùng máy" không gọi `launchctl`; nhập macro bỏ qua kiểm khóa hợp lệ; `events.log` xoay là xóa hết; phím tắt khớp cả mã phím lẫn ký tự nên sai trên AZERTY.
- Windows: trình cập nhật báo "mới nhất" khi tải `SHA256SUMS` lỗi; `update.log` bị ghi đè; gỡ cài còn sót khóa Run và tệp; winget còn `REPLACE_WITH_RELEASE_SHA256`; mutex còn tên cũ ở `window.rs:390`.
- Phiên bản ghi cứng ở ít nhất 8 tệp Linux/Android/iOS, chỉ một tệp được so với `Cargo.toml`; bảng đồng bộ phiên bản có 3 bản (`autopilot.py`, `release_fast.py`, `update-readme.py`).
- `scripts/bench-guard.py` không chặn gì và không được gọi; `mutate-core.sh` báo "100%" trên 7 phép thay chuỗi và sửa tệp tại chỗ; ca đo p99 theo đồng hồ thật dễ trượt.
- `LESSONS.md` 95 KB bắt đọc mỗi phiên, nhiều dòng không nêu ca kiểm; `autopilot.py --audit-only` vẫn ghi tệp.

## Để sau

- Nạp secret tài khoản Apple Developer (`APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_SPECIFIC_PASSWORD`) và SignPath Windows (`SIGNPATH_API_TOKEN`, `SIGNPATH_ORG_ID`) để tự kích hoạt ký OS trong `release.yml`.
- Hoàn thiện bộ cài `.apk` Android / ứng dụng iOS App Store (hiện CI đã kiểm biên dịch `adapter-mobile` cho `aarch64-linux-android`).
- Đóng gói hoàn chỉnh addon C++ `fcitx5` (hiện đã có cầu nối `packaging/linux/fcitx5/` dùng chung `ev-ime-daemon` + self-test).
