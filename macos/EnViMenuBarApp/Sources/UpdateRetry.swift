// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>

import Foundation

/// Nhịp tự thử cài lại một bản cập nhật.
///
/// Trước 02/01/2027 bản nào cài hỏng thì cứ 2 phút tải lại nguyên tệp DMG, không bao giờ dừng. Nay mỗi
/// bản chỉ được tự thử `maxAttempts` lần, lần sau cách lần trước gấp bốn (2, 8, 32, 128 phút). Hết lượt thì
/// chờ bản mới hơn hoặc người dùng tự bấm cập nhật.
struct UpdateRetry {
    static let maxAttempts = 5
    static let firstDelay: TimeInterval = 120
    static let longestDelay: TimeInterval = 6 * 3600

    private(set) var tag = ""
    private(set) var attempts = 0
    private(set) var notBefore = Date.distantPast

    /// Khoảng chờ sau lượt thử thứ `attempt` (tính từ 1).
    static func delay(afterAttempt attempt: Int) -> TimeInterval {
        let exponent = min(max(attempt - 1, 0), 10)
        return min(firstDelay * pow(4, Double(exponent)), longestDelay)
    }

    func hasGivenUp(on candidate: String) -> Bool {
        candidate == tag && attempts >= Self.maxAttempts
    }

    /// Xin một lượt tự cài lúc `now`. Được thì ghi luôn lượt đó và hẹn mốc cho lượt sau.
    mutating func claim(tag candidate: String, now: Date) -> Bool {
        if candidate != tag {
            tag = candidate
            attempts = 0
            notBefore = .distantPast
        }
        guard attempts < Self.maxAttempts, now >= notBefore else { return false }
        attempts += 1
        notBefore = now.addingTimeInterval(Self.delay(afterAttempt: attempts))
        return true
    }
}
