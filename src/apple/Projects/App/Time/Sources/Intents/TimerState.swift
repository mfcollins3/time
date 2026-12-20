// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents

/// The state of a timer, as the Clock schema describes it.
@AppEnum(schema: .clock.timerState)
enum TimerState: String {
    case firing
    case paused
    case running
    case undefined

    static let caseDisplayRepresentations: [Self: DisplayRepresentation] = [
        .firing: "Firing",
        .paused: "Paused",
        .running: "Running",
        .undefined: "Undefined"
    ]
}
