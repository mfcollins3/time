// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents

/// How a finished Pomodoro ended.
enum PomodoroOutcome: String, AppEnum {
    case completed
    case cancelled

    static let typeDisplayRepresentation: TypeDisplayRepresentation = "pomodoro_outcome_type"

    static let caseDisplayRepresentations: [Self: DisplayRepresentation] = [
        .completed: "pomodoro_outcome_completed",
        .cancelled: "pomodoro_outcome_cancelled"
    ]

    var localizedName: LocalizedStringResource {
        switch self {
        case .completed: "pomodoro_outcome_completed"
        case .cancelled: "pomodoro_outcome_cancelled"
        }
    }
}
