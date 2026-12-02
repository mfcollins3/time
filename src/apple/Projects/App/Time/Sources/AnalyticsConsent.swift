// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import FirebaseAnalytics
import Foundation

/// The user's choice about whether Naked Time may record anonymous product
/// usage with Google Analytics.
///
/// The choice is stored in `UserDefaults` and defaults to `false`: nothing is
/// collected until the user opts in. Collection is also disabled in
/// `Info.plist` (`FIREBASE_ANALYTICS_COLLECTION_ENABLED`) so that no data is
/// recorded between SDK start-up and `configure()`.
enum AnalyticsConsent {
    /// The `UserDefaults` key that stores the opt-in. Use with `@AppStorage`.
    static let defaultsKey = "analyticsCollectionEnabled"

    /// Whether the user has opted in. `false` until they do.
    static func isEnabled(in defaults: UserDefaults = .standard) -> Bool {
        defaults.bool(forKey: defaultsKey)
    }

    /// Applies the stored choice. Call once, right after
    /// `FirebaseApp.configure()`.
    static func configure(defaults: UserDefaults = .standard) {
        Analytics.setAnalyticsCollectionEnabled(isEnabled(in: defaults))
    }

    /// Applies a change made by the user. Opting out also clears the analytics
    /// identifier and any events that have not been uploaded.
    static func setEnabled(_ enabled: Bool) {
        Analytics.setAnalyticsCollectionEnabled(enabled)
        if !enabled {
            Analytics.resetAnalyticsData()
        }
    }
}
