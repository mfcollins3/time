// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import Foundation
import SwiftData
import TimeShare

extension PomodoroStore {
    /// Settles the open Pomodoros against the alarms that exist now, for those
    /// that finished or were cancelled while nothing was watching.
    ///
    /// - Returns: The Pomodoro that is still running, if any.
    @discardableResult
    func reconcile(activeAlarms: [UUID: Alarm.State], now: Date) throws -> Pomodoro? {
        let open = try context.fetch(
            FetchDescriptor<Pomodoro>(
                predicate: #Predicate { $0.endTime == nil && !$0.isCancelled },
                sortBy: [SortDescriptor(\.startTime)]
            )
        )
        var running: Pomodoro?

        for pomodoro in open {
            switch activeAlarms[pomodoro.publicID] {
            case .alerting:
                pomodoro.endTime = pomodoro.scheduledEndTime

            case nil:
                // A finished alarm is gone once it has been dismissed.
                if now >= pomodoro.scheduledEndTime {
                    pomodoro.endTime = pomodoro.scheduledEndTime
                } else {
                    pomodoro.isCancelled = true
                }

            default:
                running = pomodoro
            }
        }

        try context.save()
        return running
    }
}
