// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import SwiftData

public enum PomodoroStoreError: Error, Equatable {
    /// The start time is not before the end time.
    case invalidTimeRange
    /// The duration is not greater than zero.
    case invalidDuration
}

/// Records Pomodoros in the history.
@MainActor
public struct PomodoroStore {
    public let context: ModelContext

    public init(context: ModelContext) {
        self.context = context
    }

    /// The finished Pomodoros (completed or cancelled), most recent first.
    public static var historyDescriptor: FetchDescriptor<Pomodoro> {
        FetchDescriptor(
            predicate: #Predicate { $0.endTime != nil || $0.isCancelled },
            sortBy: [SortDescriptor(\.startTime, order: .reverse)]
        )
    }

    public func history() throws -> [Pomodoro] {
        try context.fetch(Self.historyDescriptor)
    }

    /// Records a new Pomodoro. Saving also makes its `persistentModelID`
    /// permanent.
    ///
    /// - Throws: `PomodoroStoreError.invalidDuration` unless `duration` is
    ///   greater than zero.
    @discardableResult
    public func start(
        publicID: UUID,
        at date: Date,
        duration: TimeInterval = Pomodoro.defaultDuration
    ) throws -> Pomodoro {
        guard duration > 0 else {
            throw PomodoroStoreError.invalidDuration
        }

        let pomodoro = Pomodoro(publicID: publicID, startTime: date, duration: duration)
        context.insert(pomodoro)
        try context.save()
        return pomodoro
    }

    /// Records a completed Pomodoro that was done outside Naked Time.
    ///
    /// - Throws: `PomodoroStoreError.invalidTimeRange` unless `startTime` is
    ///   before `endTime`.
    @discardableResult
    public func add(publicID: UUID = .v7(), startTime: Date, endTime: Date) throws -> Pomodoro {
        guard startTime < endTime else {
            throw PomodoroStoreError.invalidTimeRange
        }

        let pomodoro = Pomodoro(publicID: publicID, startTime: startTime)
        pomodoro.endTime = endTime
        context.insert(pomodoro)
        try context.save()
        return pomodoro
    }

    /// Changes the times of a recorded Pomodoro. Giving an end time to a
    /// cancelled Pomodoro makes it completed. A `publicID` that is not stored
    /// is ignored.
    ///
    /// - Throws: `PomodoroStoreError.invalidTimeRange` unless `startTime` is
    ///   before `endTime`.
    public func update(publicID: UUID, startTime: Date, endTime: Date?) throws {
        if let endTime, startTime >= endTime {
            throw PomodoroStoreError.invalidTimeRange
        }
        guard let pomodoro = try pomodoro(publicID: publicID) else {
            return
        }

        pomodoro.startTime = startTime
        if let endTime {
            pomodoro.endTime = endTime
            pomodoro.isCancelled = false
        }
        try context.save()
    }

    /// Records that a Pomodoro was seen to finish at `date`. A Pomodoro seen
    /// late finished at its scheduled end.
    public func complete(publicID: UUID, at date: Date) throws {
        guard let pomodoro = try pomodoro(publicID: publicID), pomodoro.endTime == nil else {
            return
        }

        pomodoro.endTime = min(date, pomodoro.scheduledEndTime)
        try context.save()
    }

    /// Records that a Pomodoro was cancelled. A Pomodoro that already finished
    /// stays finished.
    public func cancel(publicID: UUID) throws {
        guard let pomodoro = try pomodoro(publicID: publicID),
            pomodoro.endTime == nil, !pomodoro.isCancelled
        else {
            return
        }

        pomodoro.isCancelled = true
        try context.save()
    }

    /// Settles the open Pomodoros by the clock alone, for a device with no
    /// alarms to ask (the watch). One whose scheduled end has passed finished
    /// then.
    ///
    /// - Returns: The Pomodoro that is still running, if any.
    @discardableResult
    public func settleExpired(now: Date) throws -> Pomodoro? {
        let open = try context.fetch(
            FetchDescriptor<Pomodoro>(
                predicate: #Predicate { $0.endTime == nil && !$0.isCancelled },
                sortBy: [SortDescriptor(\.startTime)]
            )
        )
        var running: Pomodoro?

        for pomodoro in open {
            if now >= pomodoro.scheduledEndTime {
                pomodoro.endTime = pomodoro.scheduledEndTime
            } else {
                running = pomodoro
            }
        }

        try context.save()
        return running
    }

    /// Stores a Pomodoro sent from another device. One whose `publicID` is
    /// already stored is left as it is, so a transfer can safely arrive twice.
    ///
    /// - Returns: Whether a record was added.
    @discardableResult
    public func receive(_ transfer: PomodoroTransfer) throws -> Bool {
        guard try pomodoro(publicID: transfer.publicID) == nil else {
            return false
        }

        let pomodoro = Pomodoro(
            publicID: transfer.publicID,
            startTime: transfer.startTime,
            duration: transfer.duration
        )
        pomodoro.endTime = transfer.endTime
        pomodoro.isCancelled = transfer.isCancelled
        context.insert(pomodoro)
        try context.save()
        return true
    }

    /// Removes a Pomodoro, such as one the watch has handed to the iPhone.
    public func delete(publicID: UUID) throws {
        guard let pomodoro = try pomodoro(publicID: publicID) else {
            return
        }

        context.delete(pomodoro)
        try context.save()
    }

    private func pomodoro(publicID: UUID) throws -> Pomodoro? {
        var descriptor = FetchDescriptor<Pomodoro>(
            predicate: #Predicate { $0.publicID == publicID }
        )
        descriptor.fetchLimit = 1
        return try context.fetch(descriptor).first
    }
}
