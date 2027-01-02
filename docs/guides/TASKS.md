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
| Hook phím, hook chuột, khay và Cài đặt chung một luồng | Từ 02/01/2027 ghi cấu hình đã sang luồng riêng; `actions.rs::change()`, `IDM_RELOAD`, hộp chọn tệp và chuyển mã clipboard vẫn chạy trên luồng hook | Việc chậm chạy ở luồng khác, đo trên máy Windows thật hook trả về dưới 1 ms |

### Trung bình

| Việc | Vì sao | Coi là xong khi |
|---|---|---|
| Mac: chưa chạy Thread Sanitizer cho luồng chính và luồng tap | 02/01/2027 đã đưa `eventTap`, `listenTap`, `tapRunLoop`, `warmTimer` vào `tapStateLock` và chặn luồng tap thứ hai, nhưng chưa có lượt chạy TSan nào xác nhận | Chạy Thread Sanitizer trên máy thật không báo lỗi |
| Phím tắt toàn cục bị nuốt, không đổi được | `hook_helpers.rs`, `EnViEventTap.swift`: Ctrl+Alt+L, Ctrl+Shift+F5/F6/F9 trùng phím của IDE. Cần thêm một hàng vào Cài đặt của cả ba hệ (luật `GIAO-DIEN.md`), chủ dự án chốt đặt ở trang nào | Tắt hoặc đổi được trong Cài đặt, có ảnh chụp sáng + tối |
| fcitx5 chưa có trong bản phát hành | Từ 02/01/2027 tệp cấu hình chỉ cài khi có `envi.so` và CI kiểm `.deb` dựng ở CI chứa `envi.so`, nhưng `release.yml` chưa dựng phần bổ trợ nên bản tải về không có | `release.yml` dựng và đóng gói `envi.so`, hoặc bỏ chữ fcitx5 khỏi mô tả |
| APK Android vẫn là bản debug | Từ 02/01/2027 tệp tên `-debug`, có luật giữ JNI cho bản thu gọn, nhưng chưa có keystore release (chủ dự án phải tạo và giữ) nên đường release chưa từng chạy | Có bản release ký ổn định cài đè được |
| iOS chưa có dự án Xcode | Từ 02/01/2027 tiêu đề tệp đã ghi đúng thực tế và có ca kiểm `packaging/ios/tests/main.swift`, nhưng `packaging/ios/` vẫn chỉ là mã nguồn rời, chưa dựng được app | Có dự án dựng được, hoặc bỏ iOS khỏi danh sách nền tảng |
| `ll_keyboard_proc` và giao diện Swift chưa có ca hành vi | 02/01/2027 đã tách quyết định thuần ra để kiểm (`host_policy.rs`, `password_state.rs`, `MacPolicyTests.swift`) và sửa các ca không khẳng định gì; phần gọi Win32 / AppKit trực tiếp vẫn chỉ kiểm được trên máy thật | Có kịch bản gõ thật tự động trên Windows và macOS |
| Lõi còn 157 chỗ dùng chỉ số mảng và cắt chuỗi chưa được lint chặn | Đo 02/01/2027 bằng `cargo clippy -p core-ime -- -W clippy::indexing_slicing -W clippy::string_slice`. `verify.sh` đã chặn thêm `unreachable!`, `todo!`, `unimplemented!`; ca fuzz nay thử đủ ba kiểu gõ | Đổi dần sang `.get()` rồi bật hai lint ở mức deny cho `core-ime` |

### Nhẹ

- Tách hook Windows theo trách nhiệm: `win32_tray.rs` gộp 8 tệp bằng `include!`, `ll_keyboard_proc` dài khoảng 590 dòng; tương tự `adapter-mac/src/ffi.rs` + `ffi_extra.rs`, `ibus-engine-ev`; cờ `reverted_raw` trong `engine.rs` mang nhiều nghĩa.
- Mã chỉ ca kiểm dùng: `plan_clipboard_fallback`, `can_restore_clipboard`, `report_conflict` (`win_controller.rs`, `imk_controller.rs`); bỏ hoặc nối vào đường chạy thật.
- Mac: tắt "mở cùng máy" đã gỡ plist và gọi `launchctl` cho job khác, nhưng bỏ qua `bootout` khi job chính là tiến trình đang chạy (nếu không app tự tắt); chủ dự án chốt có chấp nhận job sống tới lúc đăng xuất không.
- Windows: mutex một phiên vẫn tên cũ ở `window.rs:351` (giữ để bản cũ và bản mới nhận ra nhau khi nâng cấp, theo `TEN-GOI.md`); thời gian coi ô chưa rõ là mật khẩu (1,5 giây) chưa đo trên máy thật.
- `LESSONS.md` hơn 100 KB bắt đọc mỗi phiên, nhiều dòng cũ không nêu ca kiểm; cần chủ dự án quyết có tách phần cũ sang tệp lưu trữ hay không.

## Để sau

- Nạp secret tài khoản Apple Developer (`APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_SPECIFIC_PASSWORD`) và SignPath Windows (`SIGNPATH_API_TOKEN`, `SIGNPATH_ORG_ID`) để tự kích hoạt ký OS trong `release.yml`.
- Hoàn thiện bộ cài `.apk` Android / ứng dụng iOS App Store (hiện CI đã kiểm biên dịch `adapter-mobile` cho `aarch64-linux-android`).
- Đóng gói hoàn chỉnh addon C++ `fcitx5` (hiện đã có cầu nối `packaging/linux/fcitx5/` dùng chung `ev-ime-daemon` + self-test).
