// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import Foundation
import TimeShare

/// Starts a standard Pomodoro. It is a tool for Siri's model and backs the
/// App Shortcut phrases such as "Start a Pomodoro in Naked Time", where nothing
/// says how long it should be.
@AppIntent(.tool)
struct StartPomodoroIntent {
    static let title: LocalizedStringResource = "pomodoro_start_intent_title"
    static let description = IntentDescription("pomodoro_start_intent_description")
    static let searchKeywords: [LocalizedStringResource] = [
        "pomodoro_keyword_pomodoro", "pomodoro_keyword_focus", "pomodoro_keyword_timer"
    ]

    @Dependency var timer: PomodoroTimer

    @MainActor
    func perform() async throws -> some ReturnsValue<PomodoroEntity> {
        if timer.needsAlarmAuthorization {
            // The system asks for permission in front of the app.
            try await continueInForeground("pomodoro_continue_for_alarms", alwaysConfirm: false)
        }
        return .result(value: try await timer.startForIntent(duration: Pomodoro.defaultDuration))
    }
}
