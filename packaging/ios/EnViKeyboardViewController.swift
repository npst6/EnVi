// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

#if canImport(UIKit)
import UIKit

/// Bản nháp bàn phím tùy biến iOS nối với `libadapter_mobile.a` (`envi_mobile.h`).
///
/// Tình trạng thật (02/01/2027): CHƯA phải sản phẩm phát hành. Thư mục này chỉ có vài tệp nguồn, chưa
/// có dự án Xcode, chưa có ứng dụng chứa, chưa từng chạy trên iPhone/iPad hay nộp App Store. Mã mới chỉ
/// được kiểm kiểu bằng `swiftc -typecheck` với SDK iOS. UNVERIFIED_ON_HOST.
///
/// Gồm bố cục QWERTY UIKit gọn (0 phụ thuộc ngoài, `RequestsOpenAccess = false`, trần từ điển 256 KiB,
/// tự `PassThrough` khi `isSecureTextEntry`).
final class EnViKeyboardViewController: UIInputViewController {
    private var handle: OpaquePointer?
    private var shifted = false
    private var symbolMode = false
    private var vietnameseEnabled = true
    private var letterButtons: [UIButton] = []
    private let impactFeedback = UIImpactFeedbackGenerator(style: .light)
    private let alphaRows = [
        ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
        ["a", "s", "d", "f", "g", "h", "j", "k", "l"],
        ["⇧", "z", "x", "c", "v", "b", "n", "m", "⌫"],
        ["123", "🌐", "V", "EnVi · Tiếng Việt", ".", "⏎"],
    ]
    private let symbolRows = [
        ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
        ["-", "/", ":", ";", "(", ")", "@", "&", "\"", "?"],
        ["ABC", ".", ",", "!", "'", "+", "=", "_", "⌫"],
        ["ABC", "🌐", "V", "EnVi · Tiếng Việt", ".", "⏎"],
    ]

    override func viewDidLoad() {
        super.viewDidLoad()
        self.handle = envi_mobile_new(1, 0, 1) // iOS Extension, Telex, Modern
        buildQwertyLayout()
    }

    deinit {
        if let h = handle {
            envi_mobile_free(h)
            handle = nil
        }
    }

    private var isInsertingFromEngine: Bool = false
    private var lastSecureFlag: UInt8? = nil
    private var caret = EnViCaretTracker()

    override func textWillChange(_ textInput: UITextInput?) {
        super.textWillChange(textInput)
        if !isInsertingFromEngine { syncFieldState() }
    }

    override func textDidChange(_ textInput: UITextInput?) {
        super.textDidChange(textInput)
        if !isInsertingFromEngine { syncFieldState() }
    }

    private func buildQwertyLayout() {
        view.subviews.forEach { $0.removeFromSuperview() }
        letterButtons.removeAll()
        view.backgroundColor = .systemGroupedBackground
        let rootStack = UIStackView()
        rootStack.axis = .vertical
        rootStack.spacing = 8
        rootStack.distribution = .fillEqually
        rootStack.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(rootStack)

        NSLayoutConstraint.activate([
            rootStack.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 4),
            rootStack.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -4),
            rootStack.topAnchor.constraint(equalTo: view.topAnchor, constant: 6),
            rootStack.bottomAnchor.constraint(equalTo: view.bottomAnchor, constant: -6),
            rootStack.heightAnchor.constraint(equalToConstant: 216),
        ])

        let activeRows = symbolMode ? symbolRows : alphaRows
        for row in activeRows {
            let rowStack = UIStackView()
            rowStack.axis = .horizontal
            rowStack.spacing = 5
            rowStack.distribution = .fillProportionally
            for rawTitle in row {
                let isModeKey = (rawTitle == "V")
                let title = isModeKey ? (vietnameseEnabled ? "V" : "E") : rawTitle
                let btn = UIButton(type: .system)
                btn.tag = isModeKey ? 9001 : 0
                btn.setTitle(title, for: .normal)
                btn.titleLabel?.font = UIFont.systemFont(ofSize: 17, weight: .medium)
                btn.backgroundColor = .secondarySystemBackground
                btn.setTitleColor(.label, for: .normal)
                btn.layer.cornerRadius = 6
                btn.layer.shadowColor = UIColor.black.cgColor
                btn.layer.shadowOpacity = 0.14
                btn.layer.shadowOffset = CGSize(width: 0, height: 1)
                btn.layer.shadowRadius = 0.5
                btn.addTarget(self, action: #selector(keyButtonTapped(_:)), for: .touchUpInside)
                if !isModeKey, title.count == 1, title.first?.isLetter == true {
                    letterButtons.append(btn)
                }
                rowStack.addArrangedSubview(btn)
            }
            rootStack.addArrangedSubview(rowStack)
        }
    }

    private func syncLetterCaps() {
        for btn in letterButtons {
            if let cur = btn.currentTitle {
                btn.setTitle(shifted ? cur.uppercased() : cur.lowercased(), for: .normal)
            }
        }
    }

    @objc private func keyButtonTapped(_ sender: UIButton) {
        guard let label = sender.currentTitle else { return }
        impactFeedback.impactOccurred()
        if sender.tag == 9001 {
            vietnameseEnabled.toggle()
            syncFieldState(force: true)
            buildQwertyLayout()
            return
        }
        switch label {
        case "⇧":
            shifted.toggle()
            syncLetterCaps()
        case "123":
            symbolMode = true
            buildQwertyLayout()
        case "ABC":
            symbolMode = false
            buildQwertyLayout()
        case "⌫":
            handleKeyTap(keyKind: 1)
        case "🌐":
            advanceToNextInputMode()
        case "EnVi · Tiếng Việt":
            handleKeyTap(keyKind: 2)
        case "⏎":
            handleKeyTap(keyKind: 3)
        default:
            let ch = shifted ? label.uppercased() : label.lowercased()
            if shifted {
                shifted = false
                syncLetterCaps()
            }
            if let first = ch.first {
                handleKeyTap(keyKind: 0, character: first)
            }
        }
    }

    func handleKeyTap(keyKind: UInt8, character: Character? = nil) {
        guard let h = handle else { return }
        // Con trỏ bị dời hoặc chữ bị sửa từ ngoài kể từ lần chạm trước: bộ lõi phải quên từ cũ trước khi
        // nhận phím này, nếu không phím dấu sẽ xóa lùi vào chữ không liên quan (02/01/2027).
        let before = textDocumentProxy.documentContextBeforeInput
        if caret.movedSinceLastEdit(actualBefore: before) {
            syncFieldState(force: true)
        }
        var deleted = 0
        var inserted = ""
        defer { caret.recordEdit(before: before, deleteBackward: deleted, insert: inserted) }
        let scalar: UInt32 = character?.unicodeScalars.first?.value ?? 0
        let ts = UInt64(Date().timeIntervalSince1970 * 1000.0)
        let res = envi_mobile_on_tap(h, keyKind, scalar, ts)
        defer {
            if res.text_utf8 != nil {
                envi_mobile_free_string(res.text_utf8)
            }
        }

        isInsertingFromEngine = true
        defer { isInsertingFromEngine = false }

        switch res.kind {
        case ENVI_MOBILE_PASS_THROUGH:
            if keyKind == 1 {
                deleted = 1
            } else if keyKind == 2 {
                inserted = " "
            } else if keyKind == 3 {
                inserted = "\n"
            } else if let ch = character {
                inserted = String(ch)
            }
        case ENVI_MOBILE_IOS_PROXY_DELTA:
            deleted = Int(res.delete_backward_count)
            if let ptr = res.text_utf8 {
                inserted = String(cString: ptr)
            }
            if keyKind == 3 {
                inserted += "\n"
            }
        case ENVI_MOBILE_COMMIT_TEXT, ENVI_MOBILE_SET_COMPOSING_TEXT:
            if let ptr = res.text_utf8 {
                inserted = String(cString: ptr)
            }
            if keyKind == 3 {
                inserted += "\n"
            }
        default:
            break
        }
        // Một chỗ duy nhất sửa ô nhập, để điều ghi cho `caret` luôn đúng với điều đã làm.
        for _ in 0..<deleted {
            textDocumentProxy.deleteBackward()
        }
        if !inserted.isEmpty {
            textDocumentProxy.insertText(inserted)
        }
    }

    private func syncFieldState(force: Bool = false) {
        guard let h = handle else { return }
        let isSecure: UInt8 = ((textDocumentProxy.isSecureTextEntry ?? false) || !vietnameseEnabled) ? 1 : 0
        if !force, lastSecureFlag == isSecure { return }
        lastSecureFlag = isSecure
        _ = envi_mobile_field_changed(h, isSecure)
        caret.forget()
    }
}
#endif
