// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation

// https://gist.github.com/niw/9d3a201b165495fd3ccde48e1b75a49c

extension UUID {
    public static func v7() -> Self {
        let timestamp = Int(
            Date.now.timeIntervalSince1970 * 1000
        )

        var randomBytes = [UInt8](repeating: 0, count: 10)
        if SecRandomCopyBytes(kSecRandomDefault, randomBytes.count, &randomBytes) != errSecSuccess {
            fatalError("Failed to generate secure random bytes")
        }

        let uuidBytes: uuid_t = (
            UInt8((timestamp >> 40) & 0xFF),
            UInt8((timestamp >> 32) & 0xFF),
            UInt8((timestamp >> 24) & 0xFF),
            UInt8((timestamp >> 16) & 0xFF),
            UInt8((timestamp >> 8) & 0xFF),
            UInt8(timestamp & 0xFF),
            randomBytes[0] & 0x0F | 0x70, // version 7
            randomBytes[1],
            randomBytes[2] & 0x3F | 0x80, // variant
            randomBytes[3],
            randomBytes[4],
            randomBytes[5],
            randomBytes[6],
            randomBytes[7],
            randomBytes[8],
            randomBytes[9]
        )

        return UUID(uuid: uuidBytes)
    }
}
