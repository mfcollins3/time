// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents

/// Why a Pomodoro could not be started, cancelled, or recorded. The message is read to
/// the user and, when Siri's model is in the loop, to the model, so each says
/// what happened and what would fix it.
enum PomodoroIntentError: Error, CustomLocalizedStringResourceConvertible {
    case sleepTimer
    case invalidDuration
    case alreadyRunning
    case alarmsDenied
    case notRunning
    case invalidTimeRange
    case endsInTheFuture

    var localizedStringResource: LocalizedStringResource {
        switch self {
        case .sleepTimer:
            "pomodoro_error_sleep_timer"
        case .invalidDuration:
            "pomodoro_error_invalid_duration"
        case .alreadyRunning:
            "pomodoro_error_already_running"
        case .alarmsDenied:
            "pomodoro_error_alarms_denied"
        case .notRunning:
            "pomodoro_error_not_running"
        case .invalidTimeRange:
            "pomodoro_error_invalid_time_range"
        case .endsInTheFuture:
            "pomodoro_error_ends_in_the_future"
        }
    }
}
