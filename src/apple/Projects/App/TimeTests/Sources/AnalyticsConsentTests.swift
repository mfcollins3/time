// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Testing

@testable import Time

struct AnalyticsConsentTests {
    private func makeDefaults() throws -> UserDefaults {
        let name = "AnalyticsConsentTests-\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: name))
        defaults.removePersistentDomain(forName: name)
        return defaults
    }

    @Test func analyticsIsOffUntilTheUserOptsIn() throws {
        let defaults = try makeDefaults()

        #expect(AnalyticsConsent.isEnabled(in: defaults) == false)
    }

    @Test func promptIsNeededUntilItIsAnswered() throws {
        let defaults = try makeDefaults()
        #expect(AnalyticsConsent.needsPrompt(in: defaults))

        defaults.set(true, forKey: AnalyticsConsent.promptedKey)

        #expect(AnalyticsConsent.needsPrompt(in: defaults) == false)
    }

    @Test func promptIsNotNeededOnceTheChoiceIsMadeInTheSettingsApp() throws {
        let defaults = try makeDefaults()

        defaults.set(false, forKey: AnalyticsConsent.defaultsKey)

        #expect(AnalyticsConsent.needsPrompt(in: defaults) == false)
    }

    @Test func optInIsReadFromUserDefaults() throws {
        let defaults = try makeDefaults()

        defaults.set(true, forKey: AnalyticsConsent.defaultsKey)

        #expect(AnalyticsConsent.isEnabled(in: defaults))
    }
}
