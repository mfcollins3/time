// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import FirebaseAnalytics
import FirebaseCore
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

    /// The `UserDefaults` key that records that the first-launch prompt was
    /// answered, so that it is only shown once. Use with `@AppStorage`.
    static let promptedKey = "analyticsPromptAnswered"

    /// Whether the user has opted in. `false` until they do.
    static func isEnabled(in defaults: UserDefaults = .standard) -> Bool {
        defaults.bool(forKey: defaultsKey)
    }

    /// Whether the first-launch prompt still needs to be shown. It is not
    /// needed once it has been answered, or once the user has already made a
    /// choice in the Settings app.
    static func needsPrompt(in defaults: UserDefaults = .standard) -> Bool {
        !defaults.bool(forKey: promptedKey) && defaults.object(forKey: defaultsKey) == nil
    }

    /// Applies the stored choice. Call once, right after
    /// `FirebaseApp.configure()`.
    static func configure(defaults: UserDefaults = .standard) {
        Analytics.setAnalyticsCollectionEnabled(isEnabled(in: defaults))
    }

    /// Applies a change made by the user. Opting out also clears the analytics
    /// identifier and any events that have not been uploaded.
    static func setEnabled(_ enabled: Bool) {
        // Firebase is not configured when `GoogleService-Info.plist` is missing.
        guard FirebaseApp.app() != nil else { return }
        Analytics.setAnalyticsCollectionEnabled(enabled)
        if !enabled {
            Analytics.resetAnalyticsData()
        }
    }
}
