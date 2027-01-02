// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

// Ca kiểm cho `EnViCaretTracker` (phần quyết định thuần, không cần UIKit nên chạy được trên macOS):
//   swiftc -o /tmp/envi-caret-test packaging/ios/EnViCaretTracker.swift packaging/ios/tests/main.swift \
//     && /tmp/envi-caret-test

import Foundation

var failures = 0
func check(_ ok: Bool, _ what: String) {
    if !ok {
        failures += 1
        print("FAIL: \(what)")
    }
}

var caret = EnViCaretTracker()
check(!caret.movedSinceLastEdit(actualBefore: "bat ky"), "chưa gõ gì thì chưa có gì để so")

// Gõ "cha" rồi phím dấu: bộ lõi xóa lùi 1 và chèn "à". Chữ trước con trỏ đúng như dự tính -> không đặt lại.
caret.recordEdit(before: "xin ", deleteBackward: 0, insert: "c")
check(!caret.movedSinceLastEdit(actualBefore: "xin c"), "gõ liền tay")
caret.recordEdit(before: "xin c", deleteBackward: 0, insert: "h")
caret.recordEdit(before: "xin ch", deleteBackward: 0, insert: "a")
caret.recordEdit(before: "xin cha", deleteBackward: 1, insert: "à")
check(!caret.movedSinceLastEdit(actualBefore: "xin chà"), "sau phím dấu")

// Rà soát 02/01/2027: người dùng chạm dời con trỏ về sau chữ "xin". Trước đây bộ lõi vẫn nhớ từ "chà",
// phím dấu kế tiếp xóa lùi vào chữ không liên quan. Nay phải báo đặt lại.
check(caret.movedSinceLastEdit(actualBefore: "xin"), "dời con trỏ giữa hai lần chạm")
check(caret.movedSinceLastEdit(actualBefore: nil), "dời con trỏ về đầu ô (không còn chữ phía trước)")
// Ứng dụng tự sửa chữ (tự viết hoa, tự thay từ) cũng là thay đổi từ bên ngoài.
check(caret.movedSinceLastEdit(actualBefore: "Xin chà"), "ứng dụng tự sửa chữ")

// Xóa lùi quá số ký tự đang thấy (hệ thống chỉ cho xem một đoạn ngắn trước con trỏ) không được lỗi.
caret.recordEdit(before: "a", deleteBackward: 3, insert: "")
check(!caret.movedSinceLastEdit(actualBefore: nil), "xóa hết đoạn đang thấy")
check(!caret.movedSinceLastEdit(actualBefore: ""), "rỗng và không có là một")

// Sang ô khác: bỏ dự tính cũ để lần chạm đầu ở ô mới không bị coi là dời con trỏ.
caret.recordEdit(before: "", deleteBackward: 0, insert: "a")
caret.forget()
check(!caret.movedSinceLastEdit(actualBefore: "chu o moi"), "ô mới bắt đầu sạch")

// Chữ ghép dấu tính là một ký tự, giống một lần `deleteBackward()`.
caret.recordEdit(before: "to\u{0061}\u{0301}", deleteBackward: 1, insert: "")
check(!caret.movedSinceLastEdit(actualBefore: "to"), "xóa lùi một chữ ghép dấu")

if failures > 0 {
    exit(1)
}
print("IOS_CARET_TRACKER_SELF_TEST_OK")
