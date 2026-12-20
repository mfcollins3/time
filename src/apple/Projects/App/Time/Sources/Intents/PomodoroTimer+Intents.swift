// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import TimeShare

extension PomodoroTimer {
    /// Starts a Pomodoro for an App Intent, turning what can go wrong into
    /// errors that are fit to say aloud.
    @MainActor
    func startForIntent(duration: TimeInterval) async throws -> PomodoroEntity {
        do {
            return PomodoroEntity(try await start(duration: duration))
        } catch StartError.invalidDuration {
            throw PomodoroIntentError.invalidDuration
        } catch StartError.alreadyRunning {
            throw PomodoroIntentError.alreadyRunning
        } catch StartError.alarmsDenied {
            throw PomodoroIntentError.alarmsDenied
        }
    }
}

extension Duration {
    /// The duration in seconds.
    var timeInterval: TimeInterval {
        let (seconds, attoseconds) = components
        return TimeInterval(seconds) + TimeInterval(attoseconds) / 1e18
    }
}
