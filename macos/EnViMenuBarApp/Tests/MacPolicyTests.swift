// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
// Kiểm các quyết định thuần của bản macOS: phím tắt, nhịp tự cập nhật, sao lưu Clipboard, nhật ký, LaunchAgent.

import Carbon
import Foundation

var failures = 0
func check<T: Equatable>(_ name: String, _ got: T, _ want: T) {
    if got != want {
        failures += 1
        print("FAIL \(name): got \(got), want \(want)")
    }
}

/// Bố cục có sẵn trong macOS, đọc được mà không cần bật nó lên.
func layout(_ id: String) -> Data? {
    let filter = [kTISPropertyInputSourceID as String: id] as CFDictionary
    guard let sources = TISCreateInputSourceList(filter, true)?.takeRetainedValue() as? [TISInputSource],
          let source = sources.first else { return nil }
    return HotkeyMatch.layoutData(of: source)
}

func testHotkey() {
    let z = UInt8(ascii: "z"), e = UInt8(ascii: "e")
    func isZ(_ keyCode: UInt16, _ produced: UInt32, ctrl: Bool = false, opt: Bool = false, layout: UInt16? = nil) -> Bool {
        HotkeyMatch.isLetter(z, keyCode: keyCode, produced: produced, isCtrl: ctrl, isOpt: opt, layoutKeyCode: layout, ansiKeyCode: 6)
    }
    // AZERTY: phím in chữ W nằm ở mã 6, phím in chữ Z ở mã 13.
    check("azerty phim W khong phai Z", isZ(6, 119), false)
    check("azerty phim Z", isZ(13, 122), true)
    check("azerty Option+W khong chuyen", isZ(6, 0x2039, opt: true, layout: 13), false)
    check("azerty Option+Z chuyen", isZ(13, 0xC2, opt: true, layout: 13), true)
    check("ansi Option+Z ra omega", isZ(6, 0x3A9, opt: true, layout: 6), true)
    check("chu hoa", isZ(6, 90), true)
    check("phim tu xa khong kem ky tu", isZ(6, 0), true)
    check("chua biet bo cuc thi theo ANSI", isZ(6, 0x3A9, opt: true), true)
    check("Ctrl+E la ma 5", HotkeyMatch.isLetter(e, keyCode: 14, produced: 5, isCtrl: true, isOpt: false, layoutKeyCode: nil, ansiKeyCode: 14), true)
    check("Ctrl+D khong phai E", HotkeyMatch.isLetter(e, keyCode: 14, produced: 4, isCtrl: true, isOpt: false, layoutKeyCode: nil, ansiKeyCode: 14), false)
    check("bo cuc khong co chu Z thi theo ANSI", isZ(6, 0x44F), true)

    let kind = UInt32(LMGetKbdType())
    if let abc = layout("com.apple.keylayout.ABC") {
        check("ABC: z o ma 6", HotkeyMatch.keyCode(for: z, layoutData: abc, keyboardType: kind), 6)
        check("ABC: e o ma 14", HotkeyMatch.keyCode(for: e, layoutData: abc, keyboardType: kind), 14)
    } else {
        failures += 1
        print("FAIL khong doc duoc bo cuc ABC")
    }
    if let french = layout("com.apple.keylayout.French") {
        check("AZERTY: z o ma 13", HotkeyMatch.keyCode(for: z, layoutData: french, keyboardType: kind), 13)
        check("AZERTY: w o ma 6", HotkeyMatch.keyCode(for: UInt8(ascii: "w"), layoutData: french, keyboardType: kind), 6)
    } else {
        failures += 1
        print("FAIL khong doc duoc bo cuc French")
    }
    if let russian = layout("com.apple.keylayout.Russian") {
        check("ban phim Nga khong co z", HotkeyMatch.keyCode(for: z, layoutData: russian, keyboardType: kind), nil)
    }
}

func testUpdateRetry() {
    var retry = UpdateRetry()
    let start = Date(timeIntervalSince1970: 1_000_000)
    check("lan dau duoc thu", retry.claim(tag: "v1.0.87", now: start), true)
    check("1 phut sau chua duoc", retry.claim(tag: "v1.0.87", now: start + 60), false)
    check("2 phut sau duoc", retry.claim(tag: "v1.0.87", now: start + 120), true)
    check("lan ba phai cho 8 phut", retry.claim(tag: "v1.0.87", now: start + 120 + 479), false)
    check("du 8 phut", retry.claim(tag: "v1.0.87", now: start + 120 + 480), true)
    var now = start + 600
    var extra = 0
    for _ in 0..<1000 {
        now += 3600
        if retry.claim(tag: "v1.0.87", now: now) { extra += 1 }
    }
    check("moi ban toi da 5 luot", retry.attempts, UpdateRetry.maxAttempts)
    check("sau do thoi han", extra, 2)
    check("da thoi", retry.hasGivenUp(on: "v1.0.87"), true)
    check("ban khac chua thoi", retry.hasGivenUp(on: "v1.0.88"), false)
    check("ban moi hon duoc thu ngay", retry.claim(tag: "v1.0.88", now: now), true)
    check("khoang cho co tran", UpdateRetry.delay(afterAttempt: 99), UpdateRetry.longestDelay)
    check("khoang cho gap bon", [1, 2, 3, 4].map(UpdateRetry.delay), [120, 480, 1920, 7680])
}

func testClipboardBackup() {
    let mib = 1024 * 1024
    check("clipboard trong", ClipboardBackup.canBackUpFully([]), true)
    check("chu ngan", ClipboardBackup.canBackUpFully([[12, 40]]), true)
    check("anh 5 MiB khong chup tron duoc", ClipboardBackup.canBackUpFully([[12, 5 * mib]]), false)
    check("dung tran mot muc", ClipboardBackup.canBackUpFully([[4 * mib]]), true)
    check("tong qua 8 MiB", ClipboardBackup.canBackUpFully([[3 * mib, 3 * mib], [3 * mib]]), false)
    check("dung tran tong", ClipboardBackup.canBackUpFully([[4 * mib], [4 * mib]]), true)
    check("kieu khong doc duoc", ClipboardBackup.canBackUpFully([[12, nil]]), false)
}

func testEventLog() {
    let lines = (0..<100).map { "dong-\($0)\n" }.joined()
    let half = String(decoding: EventLogFile.newestHalf(Data(lines.utf8), maxBytes: 400), as: UTF8.self)
    check("giu dong moi nhat", half.hasSuffix("dong-99\n"), true)
    check("bat dau tu dau dong", half.hasPrefix("dong-"), true)
    check("khong qua nua tran", half.utf8.count <= 200 && half.utf8.count > 150, true)
    check("tep nho giu nguyen", EventLogFile.newestHalf(Data("a\n".utf8), maxBytes: 400), Data("a\n".utf8))

    let folder = FileManager.default.temporaryDirectory.appendingPathComponent("envi-nhat-ky-\(UUID().uuidString)")
    try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: folder) }
    let url = folder.appendingPathComponent("events.log")
    for index in 0..<60 { EventLogFile.append(Data("su-kien-\(index)\n".utf8), to: url, maxBytes: 400) }
    let text = (try? String(contentsOf: url, encoding: .utf8)) ?? ""
    let kept = text.split(separator: "\n")
    check("day thi van con lich su", kept.count >= 10, true)
    check("dong cuoi la dong moi nhat", kept.last.map(String.init), "su-kien-59")
    check("cac dong lien nhau", kept.first.map(String.init), "su-kien-\(60 - kept.count)")
    check("khong vuot tran", text.utf8.count <= 400, true)
    let mode = (try? FileManager.default.attributesOfItem(atPath: url.path))?[.posixPermissions] as? Int
    check("chi chu may doc duoc", mode, 0o600)
}

func testLaunchAgent() {
    let standard = LaunchAgent.installedExecutable
    check("ban cai chuan", LaunchAgent.executable(bundlePath: "/Applications/EnVi.app", executablePath: standard), standard)
    check(
        "ban o thu muc nha",
        LaunchAgent.executable(bundlePath: "/Users/a/Applications/EnVi.app", executablePath: "/Users/a/Applications/EnVi.app/Contents/MacOS/EnVi"),
        "/Users/a/Applications/EnVi.app/Contents/MacOS/EnVi"
    )
    check(
        "ban bi cach ly",
        LaunchAgent.executable(
            bundlePath: "/private/var/folders/x/T/AppTranslocation/ABC/d/EnVi.app",
            executablePath: "/private/var/folders/x/T/AppTranslocation/ABC/d/EnVi.app/Contents/MacOS/EnVi"
        ),
        standard
    )
    check("chay tu o DMG", LaunchAgent.executable(bundlePath: "/Volumes/EnVi/EnVi.app", executablePath: "/Volumes/EnVi/EnVi.app/Contents/MacOS/EnVi"), standard)
    check("khong ro tep chay", LaunchAgent.executable(bundlePath: "/Applications/EnVi.app", executablePath: nil), standard)
    let plist = LaunchAgent.plist(executable: "/x/EnVi.app/Contents/MacOS/EnVi")
    check("plist ghi dung tep chay", plist["ProgramArguments"] as? [String], ["/x/EnVi.app/Contents/MacOS/EnVi"])
    check("plist dung nhan", plist["Label"] as? String, "io.github.npst6.EnVi")
    check("mo tu Finder khong phai job", LaunchAgent.isRunningAsJob(xpcServiceName: "application.io.github.npst6.EV.1.2"), false)
    check("launchd mo la job", LaunchAgent.isRunningAsJob(xpcServiceName: "io.github.npst6.EnVi"), true)
    check("tat thi go job", LaunchAgent.shouldBootout(enabling: false, runningAsJob: false), true)
    check("dang chay duoi job thi khong tu giet", LaunchAgent.shouldBootout(enabling: false, runningAsJob: true), false)
    check("bat thi khong go", LaunchAgent.shouldBootout(enabling: true, runningAsJob: false), false)
    check("lenh go job", LaunchAgent.bootoutArguments(uid: 501), ["bootout", "gui/501/io.github.npst6.EnVi"])
}

@main
enum Runner {
    static func main() {
        testHotkey()
        testUpdateRetry()
        testClipboardBackup()
        testEventLog()
        testLaunchAgent()
        print(failures == 0 ? "MAC_POLICY_OK" : "MAC_POLICY_FAILED \(failures)")
        exit(failures == 0 ? 0 : 1)
    }
}
