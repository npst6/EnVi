# Chuẩn giao diện EnVi (Mac, Windows, Linux)

Bản Mac dùng thẳng khung của Apple (SwiftUI `Form`, `NavigationSplitView`), không tự vẽ; số đo dưới đây dành cho Windows và Linux dựng theo cho giống.

Một thiết kế, ba bản dựng. Đổi ở đây trước rồi mới đổi mã, và đổi cả ba nơi trong cùng đợt.
Chữ Việt / Anh lấy nguyên từ `macos/EnViMenuBarApp/Sources/SettingsPages.swift`; chỉ khác tên phím
(`Control + Option` thành `Ctrl + Alt`), "thanh menu" thành "khay hệ thống", "máy Mac" thành "máy tính".

## Màu (sáng / tối)

| Tên | Sáng | Tối |
|---|---|---|
| nền cửa sổ | F5F5F7 | 1E1E1E |
| tấm cột trái | ECECEF | 252527 |
| thẻ | FFFFFF | 2B2B2E |
| đường kẻ | đen 7,5% | trắng 12% |
| chữ chính | 000000 90% | FFFFFF 92% |
| chữ phụ | 000000 66% | FFFFFF 70% |
| rê chuột lên hàng | đen 3% | trắng 4,5% |
| nút phụ | đen 6% | trắng 10% |
| công tắc tắt | đen 12% | trắng 18% |
| nhấn (công tắc bật, nút chính) | 0A66D6 | 3B82F6 |

Ô biểu tượng: Gõ phím xanh lam sâu 0A66D6 / 3B82F6 · Gõ tắt chàm 6155F5 / 6D7CFF · Ứng dụng lục 34C759 / 30D158 ·
Hệ thống xám 8E8E93 / 98989D · Thông tin lam 00C3D0 / 00D2E0. Màu chuyển nhẹ: trên pha 22% trắng, dưới nguyên màu.

## Kích thước (điểm, nhân theo tỉ lệ màn hình)

- Cửa sổ rộng rãi **728 × 500** theo phong cách **Apple System Settings / Raycast**, không đổi cỡ khi chuyển trang.
- **Cột trái Sidebar cố định rộng `188px`** có đường kẻ ngăn mảnh bên phải:
  - Trên cùng: logo EnVi `26×26` + tên `EnVi` đậm + phiên bản `vX.Y.Z`.
  - Giữa: **5 mục điều hướng** (`Gõ phím · Gõ tắt · Ứng dụng · Hệ thống · Thông tin`, cao `34px`, bo `8px`), mỗi mục có **ô biểu tượng màu bo góc `22×22`**; mục đang chọn có **vạch nhấn dọc `3px`** bên trái cùng nền màu nhấn dịu (`12–16%`) và chữ đậm.
  - Dưới đáy: chấm trạng thái lấy từ tình trạng thật của bộ bắt phím (xanh lá `Đang hoạt động`; cam khi thiếu quyền hoặc không bắt được phím). macOS đã làm từ 02/01/2027; Windows và Linux còn vẽ chấm cố định.
- **Vùng nội dung bên phải (`540px`)**: lề trái `24px`, lề phải `24px`, bề rộng thẻ **như nhau ở mọi trang (`492px`)**; đầu trang có **tiêu đề trang lớn `22pt`** tạo nhịp thở thoáng mắt.
- Tên nhóm 13 nửa đậm, cách thẻ 6; nhóm cách nhóm 14.
- Thẻ bo 12, nền trắng tinh ở Sáng (`#FFFFFF`) nổi trên nền `#F5F5F7` có viền mảnh 1px dịu (`7,5%`); ở Tối thêm viền sáng mảnh ở mép trên thẻ tạo chiều sâu bề mặt. Hàng cao 52 (có dòng phụ) hoặc 40; lề trong 16; kẻ thụt 16 hai bên.
- Cột trái dùng nền kính mờ hệ thống (Windows 11 Mica / macOS Vibrancy) khi hỗ trợ; nút phụ có viền mảnh cùng tông; ô biểu tượng có viền sáng mảnh bên trong để không chìm vào thanh chọn.
- Thanh chọn phân đoạn (`Telex · VNI · VIQR`, `Sáng · Tối · Hệ thống`) và danh sách xổ xuống đều dùng **bề rộng chuẩn thống nhất `216px`** (chia đều từng nút trong thanh phân đoạn) để mép trái/phải thẳng hàng trên mọi trang và cả 3 hệ; nút hành động tối thiểu rộng `72px`, cao `26px`, bo `7px`.
- Chữ hàng 13 thường; dòng phụ 11. Công tắc 38 × 22. Ô nhập cao 28, bo 7.

## Trang

1. **Gõ phím**: thẻ đầu trang (ô biểu tượng 40, "Gõ tiếng Việt", một câu mô tả, công tắc lớn), rồi Cơ bản, Đặt dấu và
   chính tả, Nâng cao.
2. **Gõ tắt**: hai công tắc; danh sách từ gõ tắt, mỗi mục một hàng (từ tắt nửa đậm, nội dung chữ phụ); hàng nhập mới
   ngay dưới danh sách; Nhập…, Xuất…, Xóa ở góc phải tên nhóm.
3. **Ứng dụng**: một câu giải thích; danh sách app có **biểu tượng thật** và tên, nút xóa ở cuối hàng khi rê chuột hoặc
   chọn; hàng cuối là chọn app đang mở và nút Thêm.
4. **Hệ thống**: giao diện, ngôn ngữ, khởi động cùng máy, quyền, cập nhật, chuyển bảng mã.
5. **Thông tin**: biểu tượng app 96 ở giữa, tên, phiên bản, một câu về riêng tư; thẻ cập nhật phần mềm và báo lỗi gõ bên dưới.

Danh sách trống thì thẻ co lại, hiện một câu hướng dẫn; không để khung trống lớn.

## Cách hoạt động

- Đổi gì có hiệu lực ngay, không có nút Lưu.
- Công tắc trượt 0,18 giây, đổi trang mờ dần 0,12 giây; hệ thống bật "giảm chuyển động" thì bỏ hết.
- Dùng được hoàn toàn bằng bàn phím: Tab, phím cách, mũi tên, ⌘ / Ctrl + 1…5 đổi trang, Esc đóng. Có vòng chọn thấy rõ.
- Trình đọc màn hình đọc được tên và trạng thái từng mục. Tương phản cao thì thẻ có viền.
- Theo chế độ Sáng / Tối của hệ thống và đổi ngay khi hệ thống đổi.

## Nghiệm thu

Chụp đủ 5 trang × Việt / Anh × Sáng / Tối trên từng hệ điều hành và **xem tận mắt từng ảnh**. Không cắt chữ, không
lẫn ngôn ngữ, mép thẻ thẳng hàng giữa các trang.
