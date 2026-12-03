// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import Foundation
import SwiftData

/// Records Pomodoros in the history.
@MainActor
struct PomodoroStore {
    let context: ModelContext

    /// The finished Pomodoros (completed or cancelled), most recent first.
    static var historyDescriptor: FetchDescriptor<Pomodoro> {
        FetchDescriptor(
            predicate: #Predicate { $0.endTime != nil || $0.isCancelled },
            sortBy: [SortDescriptor(\.startTime, order: .reverse)]
        )
    }

    func history() throws -> [Pomodoro] {
        try context.fetch(Self.historyDescriptor)
    }

    /// Records a new Pomodoro. Saving also makes its `persistentModelID`
    /// permanent.
    @discardableResult
    func start(publicID: UUID, at date: Date) throws -> Pomodoro {
        let pomodoro = Pomodoro(publicID: publicID, startTime: date)
        context.insert(pomodoro)
        try context.save()
        return pomodoro
    }

    /// Records that a Pomodoro was seen to finish at `date`. A Pomodoro seen
    /// late finished at its scheduled end.
    func complete(publicID: UUID, at date: Date) throws {
        var descriptor = FetchDescriptor<Pomodoro>(
            predicate: #Predicate { $0.publicID == publicID }
        )
        descriptor.fetchLimit = 1
        guard let pomodoro = try context.fetch(descriptor).first, pomodoro.endTime == nil else {
            return
        }

        pomodoro.endTime = min(date, pomodoro.scheduledEndTime)
        try context.save()
    }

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
