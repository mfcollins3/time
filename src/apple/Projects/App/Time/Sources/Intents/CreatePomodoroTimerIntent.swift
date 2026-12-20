// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import Foundation

/// Starts a Pomodoro of a requested length. It adopts the Clock domain's
/// `createTimer` schema, so Siri answers "start a 10 minute timer in
/// Naked Time" with it. (Starting a standard Pomodoro, with no length to
/// say, is `StartPomodoroIntent`.)
@AppIntent(schema: .clock.createTimer)
struct CreatePomodoroTimerIntent {
    var duration: Duration
    /// Not used: a Pomodoro has no label.
    var label: String?
    /// A Pomodoro is never a sleep timer.
    var isSleepTimer: Bool

    @Dependency var timer: PomodoroTimer

    @MainActor
    func perform() async throws -> some ReturnsValue<PomodoroEntity> {
        guard !isSleepTimer else {
            throw PomodoroIntentError.sleepTimer
        }

        if timer.needsAlarmAuthorization {
            // The system asks for permission in front of the app.
            try await continueInForeground("pomodoro_continue_for_alarms", alwaysConfirm: false)
        }
        return .result(value: try await timer.startForIntent(duration: duration.timeInterval))
    }
}
