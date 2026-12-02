// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import FirebaseCore
import OSLog
import UIKit

class AppDelegate: NSObject, UIApplicationDelegate {
    typealias LaunchOptions = [UIApplication.LaunchOptionsKey: Any]

    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: LaunchOptions? = nil
    ) -> Bool {
        // `GoogleService-Info.plist` is not in the repository. Without it
        // the app runs with Firebase turned off.
        if Bundle.main.path(forResource: "GoogleService-Info", ofType: "plist") != nil {
            FirebaseApp.configure()
            AnalyticsConsent.configure()
            CrashReportingConsent.configure()
        } else {
            Logger(subsystem: "software.naked.time", category: "Firebase")
                .warning("GoogleService-Info.plist not found; Firebase is disabled")
        }
        return true
    }
}
