// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

import Carbon
import Foundation

/// Phím chữ trong phím tắt chuyển Việt/Anh (Option+Z, Ctrl+Shift+E…).
///
/// Trước 02/01/2027 chỉ cần đúng mã phím vật lý HOẶC đúng ký tự là ăn, nên trên bàn phím AZERTY cả phím
/// in chữ Z lẫn phím in chữ W cùng chuyển chế độ. Nay hỏi theo thứ tự: ký tự phím thật sự gõ ra, rồi vị trí
/// chữ đó trên bố cục đang dùng, cuối cùng mới tới vị trí trên bàn phím ANSI.
enum HotkeyMatch {
    /// `produced`: ký tự đi kèm sự kiện phím, 0 nếu không có (phím do công cụ điều khiển từ xa bơm vào).
    /// `layoutKeyCode`: mã phím của chữ này trên bố cục đang dùng, `nil` nếu chưa biết hoặc bố cục không có.
    static func isLetter(
        _ letter: UInt8, keyCode: UInt16, produced: UInt32, isCtrl: Bool, isOpt: Bool,
        layoutKeyCode: UInt16?, ansiKeyCode: UInt16
    ) -> Bool {
        if let typed = typedLetter(produced: produced, isCtrl: isCtrl, isOpt: isOpt) { return typed == letter }
        return keyCode == (layoutKeyCode ?? ansiKeyCode)
    }

    /// Chữ cái a–z mà phím gõ ra, `nil` khi ký tự không nói lên được chữ nào.
    static func typedLetter(produced: UInt32, isCtrl: Bool, isOpt: Bool) -> UInt8? {
        // Giữ Option thì macOS đổi chữ thành ký hiệu (Option+Z ra "Ω"), không đọc ngược lại được.
        guard !isOpt else { return nil }
        // Giữ Control thì chữ thành mã điều khiển: Ctrl+E là 5.
        if isCtrl, (1...26).contains(produced) { return UInt8(produced + 96) }
        if (97...122).contains(produced) { return UInt8(produced) }
        if (65...90).contains(produced) { return UInt8(produced + 32) }
        return nil
    }

    /// Mã phím gõ ra `letter` (không giữ phím bổ trợ) theo dữ liệu bố cục `uchr`. Hàm tính tại chỗ,
    /// không hỏi tiến trình nào khác.
    static func keyCode(for letter: UInt8, layoutData: Data, keyboardType: UInt32) -> UInt16? {
        layoutData.withUnsafeBytes { raw -> UInt16? in
            guard let layout = raw.bindMemory(to: UCKeyboardLayout.self).baseAddress else { return nil }
            // Chữ và số nằm trong 51 mã phím đầu của mọi bàn phím Apple.
            for code in UInt16(0)...50 {
                var deadKeys: UInt32 = 0
                var length = 0
                var chars = [UniChar](repeating: 0, count: 4)
                let status = UCKeyTranslate(
                    layout, code, UInt16(kUCKeyActionDown), 0, keyboardType,
                    OptionBits(kUCKeyTranslateNoDeadKeysMask), &deadKeys, chars.count, &length, &chars
                )
                if status == noErr, length == 1, chars[0] == UniChar(letter) { return code }
            }
            return nil
        }
    }

    /// Dữ liệu bố cục của một nguồn nhập; `nil` với bộ gõ không có bảng phím riêng.
    static func layoutData(of source: TISInputSource) -> Data? {
        guard let pointer = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData) else { return nil }
        return Unmanaged<CFData>.fromOpaque(pointer).takeUnretainedValue() as Data
    }

    /// Chỉ gọi trên luồng chính (quy định của Text Input Sources).
    static func currentLayoutKeyCode(for letter: UInt8) -> UInt16? {
        guard let source = TISCopyCurrentKeyboardLayoutInputSource()?.takeRetainedValue(),
              let data = layoutData(of: source) else { return nil }
        return keyCode(for: letter, layoutData: data, keyboardType: UInt32(LMGetKbdType()))
    }
}
