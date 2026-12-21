// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import Foundation

/// Opens a finished Pomodoro in the app, for a tap on a Spotlight result or on
/// the card Siri shows for a Pomodoro.
@AppIntent(schema: .system.open)
struct OpenPomodoroRecordIntent: OpenIntent, TargetContentProvidingIntent {
    var target: PomodoroRecordEntity

    @Dependency var navigator: AppNavigator

    @MainActor
    func perform() async throws -> some IntentResult {
        navigator.open(pomodoro: target.id)
        return .result()
    }
}
