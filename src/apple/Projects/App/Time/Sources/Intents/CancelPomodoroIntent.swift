// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import Foundation

/// Cancels the running Pomodoro. It adopts the Clock domain's `cancelTimer`
/// schema, so Siri answers "cancel the timer" with it.
@AppIntent(schema: .clock.cancelTimer)
struct CancelPomodoroIntent {
    var entities: [PomodoroEntity]

    @Dependency var timer: PomodoroTimer

    @MainActor
    func perform() async throws -> some IntentResult {
        for entity in entities {
            do {
                try timer.cancel(publicID: entity.id)
            } catch PomodoroTimer.CancelError.notRunning {
                throw PomodoroIntentError.notRunning
            }
        }
        return .result()
    }
}
