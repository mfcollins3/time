// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import FirebaseCore
import FirebaseCrashlytics
import Foundation

/// The user's choice about whether Naked Time may send crash reports to
/// Firebase Crashlytics.
///
/// The choice is stored in `UserDefaults` and defaults to `false`: no crash
/// report is sent until the user opts in. Collection is also disabled in
/// `Info.plist` (`FirebaseCrashlyticsCollectionEnabled`) so that nothing is
/// collected between SDK start-up and `configure()`.
enum CrashReportingConsent {
    /// The `UserDefaults` key that stores the opt-in. Use with `@AppStorage`.
    static let defaultsKey = "crashReportingEnabled"

    /// The `UserDefaults` key that records that the first-launch prompt was
    /// answered, so that it is only shown once. Use with `@AppStorage`.
    static let promptedKey = "crashReportingPromptAnswered"

    /// Whether the user has opted in. `false` until they do.
    static func isEnabled(in defaults: UserDefaults = .standard) -> Bool {
        defaults.bool(forKey: defaultsKey)
    }

    /// Whether the prompt still needs to be shown. It is not needed once it
    /// has been answered, or once the user has already made a choice in the
    /// Settings app.
    static func needsPrompt(in defaults: UserDefaults = .standard) -> Bool {
        !defaults.bool(forKey: promptedKey) && defaults.object(forKey: defaultsKey) == nil
    }

    /// Applies the stored choice. Call once, right after
    /// `FirebaseApp.configure()`. Reports that were saved without consent are
    /// deleted so that they are never uploaded later.
    static func configure(defaults: UserDefaults = .standard) {
        let enabled = isEnabled(in: defaults)
        let crashlytics = Crashlytics.crashlytics()
        crashlytics.setCrashlyticsCollectionEnabled(enabled)
        if !enabled {
            crashlytics.deleteUnsentReports()
        }
    }

    /// Applies a change made by the user. Opting out also deletes any reports
    /// that have not been uploaded.
    static func setEnabled(_ enabled: Bool) {
        // Firebase is not configured when `GoogleService-Info.plist` is missing.
        guard FirebaseApp.app() != nil else { return }
        let crashlytics = Crashlytics.crashlytics()
        crashlytics.setCrashlyticsCollectionEnabled(enabled)
        if !enabled {
            crashlytics.deleteUnsentReports()
        }
    }
}
