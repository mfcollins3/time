// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Testing

@testable import TimeShare

struct UUIDExtensionsTests {
    @Test func v7SetsVersionAndVariant() {
        let bytes = UUID.v7().uuid

        #expect(bytes.6 >> 4 == 7)
        #expect(bytes.8 >> 6 == 0b10)
    }
}
