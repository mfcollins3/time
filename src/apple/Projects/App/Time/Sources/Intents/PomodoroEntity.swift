// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import Foundation
import SwiftData
import TimeShare

/// A Pomodoro, as Siri and Shortcuts see it: a timer. It is a snapshot of a
/// `Pomodoro` record, which is a SwiftData model and so cannot be an entity.
@AppEntity(schema: .clock.timer)
struct PomodoroEntity {
    static let defaultQuery = PomodoroEntityQuery()

    let id: UUID

    var duration: Duration
    var durationRemaining: Duration
    var state: TimerState
    var label: String?
    /// A Pomodoro is never a sleep timer.
    var isSleepTimer: Bool

    var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(
            title: "pomodoro_entity_title",
            subtitle: "\(durationRemaining.formatted(.time(pattern: .minuteSecond)))"
        )
    }

    init(_ pomodoro: Pomodoro, now: Date = .now) {
        let isRunning = pomodoro.endTime == nil && !pomodoro.isCancelled
        let remaining = isRunning ? max(pomodoro.scheduledEndTime.timeIntervalSince(now), 0) : 0

        id = pomodoro.publicID
        duration = .seconds(pomodoro.duration)
        durationRemaining = .seconds(remaining)
        state = isRunning ? .running : .undefined
        label = nil
        isSleepTimer = false
    }

    /// Finds Pomodoros for Siri and Shortcuts. Only the one that is running
    /// can be acted on, so whatever is asked for, that is what is found.
    struct PomodoroEntityQuery: EntityStringQuery {
        @Dependency var container: ModelContainer

        @MainActor
        func entities(for identifiers: [PomodoroEntity.ID]) async throws -> [PomodoroEntity] {
            let now = Date.now
            return try ModelContext(container).fetch(
                FetchDescriptor<Pomodoro>(
                    predicate: #Predicate { identifiers.contains($0.publicID) }
                )
            )
            .map { PomodoroEntity($0, now: now) }
        }

        @MainActor
        func entities(matching string: String) async throws -> [PomodoroEntity] {
            try await suggestedEntities()
        }

        @MainActor
        func suggestedEntities() async throws -> [PomodoroEntity] {
            let now = Date.now
            return try ModelContext(container).fetch(
                FetchDescriptor<Pomodoro>(
                    predicate: #Predicate { $0.endTime == nil && !$0.isCancelled },
                    sortBy: [SortDescriptor(\.startTime, order: .reverse)]
                )
            )
            .filter { $0.scheduledEndTime > now }
            .map { PomodoroEntity($0, now: now) }
        }
    }
}
