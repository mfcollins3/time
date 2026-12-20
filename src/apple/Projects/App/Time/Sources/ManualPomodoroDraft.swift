// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import TimeShare

/// The times entered for a Pomodoro that was done outside Naked Time, or for
/// a recorded Pomodoro being edited. Until the user edits the end time of a new
/// Pomodoro, it follows the start time at the standard Pomodoro duration.
struct ManualPomodoroDraft {
    private(set) var startTime: Date?
    private(set) var endTime: Date?
    private(set) var endTimeEdited = false

    /// An empty draft for a new Pomodoro.
    init() {}

    /// A draft of a recorded Pomodoro. Its end time, or the lack of one for a
    /// cancelled Pomodoro, stays put when the start time changes.
    init(startTime: Date, endTime: Date?) {
        self.startTime = startTime
        self.endTime = endTime
        endTimeEdited = true
    }

    mutating func setStartTime(_ date: Date) {
        startTime = date
        if !endTimeEdited {
            endTime = date.addingTimeInterval(Pomodoro.defaultDuration)
        }
    }

    mutating func setEndTime(_ date: Date) {
        endTime = date
        endTimeEdited = true
    }

    /// Whether both times are set and the start is before the end.
    var isValid: Bool {
        guard let startTime, let endTime else { return false }
        return startTime < endTime
    }

    /// Whether both times are set but the end is not after the start.
    var hasInvalidRange: Bool {
        startTime != nil && endTime != nil && !isValid
    }
}
