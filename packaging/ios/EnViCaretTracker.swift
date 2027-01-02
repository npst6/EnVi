// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

/// Nhận biết con trỏ bị dời (hoặc chữ bị sửa từ bên ngoài) giữa hai lần chạm phím trên iOS.
///
/// Quyết định 02/01/2027: bàn phím chỉ đặt lại bộ lõi khi cờ "ô mật khẩu" đổi, nên sau khi người
/// dùng chạm dời con trỏ, bộ lõi vẫn nhớ từ cũ và phím dấu kế tiếp xóa lùi vào chữ không liên quan.
/// iOS không báo tin cậy việc dời con trỏ cho bàn phím, nên so chữ đứng trước con trỏ: sau mỗi lần
/// tự sửa, tính sẵn chữ sẽ đứng trước con trỏ; lần chạm sau mà thấy khác thì đã có thay đổi từ ngoài.
/// Tính sẵn chứ không đọc lại ngay, vì ngay sau `insertText` hệ thống có thể chưa cập nhật kịp.
///
/// Phần này thuần (không cần UIKit) để kiểm được trên macOS: xem `tests/main.swift`.
/// UNVERIFIED_ON_HOST: chưa chạy trong một bàn phím iOS thật.
struct EnViCaretTracker {
    /// Chữ dự tính đứng trước con trỏ sau lần tự sửa gần nhất; `nil` khi chưa sửa gì ở ô này.
    private var expectedBefore: String?

    /// Gọi trước khi xử lý một lần chạm, với `documentContextBeforeInput` hiện tại.
    func movedSinceLastEdit(actualBefore: String?) -> Bool {
        guard let expected = expectedBefore else { return false }
        return expected != (actualBefore ?? "")
    }

    /// Ghi lại việc bàn phím vừa xóa lùi `deleteBackward` ký tự rồi chèn `insert`.
    mutating func recordEdit(before: String?, deleteBackward: Int, insert: String) {
        expectedBefore = String((before ?? "").dropLast(max(0, deleteBackward))) + insert
    }

    /// Sang ô khác hoặc vừa đặt lại bộ lõi: dự tính cũ không còn giá trị.
    mutating func forget() {
        expectedBefore = nil
    }
}
