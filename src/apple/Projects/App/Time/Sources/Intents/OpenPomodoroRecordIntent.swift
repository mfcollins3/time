// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import Foundation

/// Opens a finished Pomodoro in the app, for a tap on a Spotlight or Siri
/// result.
struct OpenPomodoroRecordIntent: OpenIntent, TargetContentProvidingIntent {
    static let title: LocalizedStringResource = "pomodoro_open_record_intent_title"
    static let supportedModes: IntentModes = .foreground

    @Parameter(title: "pomodoro_record_type")
    var target: PomodoroRecordEntity

    @Dependency var navigator: AppNavigator

    @MainActor
    func perform() async throws -> some IntentResult {
        navigator.open(pomodoro: target.id)
        return .result()
    }
}
