// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation

/// The Naked Time privacy policy. It opens in the device's web browser.
enum PrivacyPolicy {
    // The string is a valid URL literal, so this cannot fail.
    static let url = URL(string: "https://www.iubenda.com/privacy-policy/70595770")!
}
