// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Testing

@testable import Time

struct CrashReportingConsentTests {
    private func makeDefaults() throws -> UserDefaults {
        let name = "CrashReportingConsentTests-\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: name))
        defaults.removePersistentDomain(forName: name)
        return defaults
    }

    @Test func crashReportingIsOffUntilTheUserOptsIn() throws {
        let defaults = try makeDefaults()

        #expect(CrashReportingConsent.isEnabled(in: defaults) == false)
    }

    @Test func promptIsNeededUntilItIsAnswered() throws {
        let defaults = try makeDefaults()
        #expect(CrashReportingConsent.needsPrompt(in: defaults))

        defaults.set(true, forKey: CrashReportingConsent.promptedKey)

        #expect(CrashReportingConsent.needsPrompt(in: defaults) == false)
    }

    @Test func promptIsNotNeededOnceTheChoiceIsMadeInTheSettingsApp() throws {
        let defaults = try makeDefaults()

        defaults.set(false, forKey: CrashReportingConsent.defaultsKey)

        #expect(CrashReportingConsent.needsPrompt(in: defaults) == false)
    }

    @Test func optInIsReadFromUserDefaults() throws {
        let defaults = try makeDefaults()

        defaults.set(true, forKey: CrashReportingConsent.defaultsKey)

        #expect(CrashReportingConsent.isEnabled(in: defaults))
    }

    @Test func crashReportingIsIndependentOfAnalytics() throws {
        let defaults = try makeDefaults()

        defaults.set(true, forKey: AnalyticsConsent.defaultsKey)
        defaults.set(true, forKey: AnalyticsConsent.promptedKey)

        #expect(CrashReportingConsent.isEnabled(in: defaults) == false)
        #expect(CrashReportingConsent.needsPrompt(in: defaults))
    }
}
