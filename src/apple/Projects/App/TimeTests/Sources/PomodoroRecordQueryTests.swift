// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import SwiftData
import Testing

import TimeShare
@testable import Time

@MainActor
struct PomodoroRecordQueryTests {
    private let container: ModelContainer
    private let store: PomodoroStore
    private let query: PomodoroRecordQuery
    private let morning = Date(timeIntervalSinceReferenceDate: 800_000_000)

    init() throws {
        let container = try ModelContainer.pomodoros(inMemory: true)
        self.container = container
        // Outside an intent run, a dependency must be set by hand.
        var query = PomodoroRecordQuery()
        query.container = container
        self.query = query
        store = PomodoroStore(context: container.mainContext)
    }

    @discardableResult
    private func addCompleted(hoursAfterMorning hours: Double) throws -> Pomodoro {
        let start = morning.addingTimeInterval(hours * 3600)
        return try store.add(startTime: start, endTime: start.addingTimeInterval(1500))
    }

    @discardableResult
    private func addCancelled(hoursAfterMorning hours: Double) throws -> Pomodoro {
        let pomodoro = try store.start(
            publicID: .v7(),
            at: morning.addingTimeInterval(hours * 3600),
            duration: 1500
        )
        try store.cancel(publicID: pomodoro.publicID)
        return pomodoro
    }

    @Test func entitiesForIdentifiersFindsFinishedPomodoros() async throws {
        let pomodoro = try addCompleted(hoursAfterMorning: 0)

        let found = try await query.entities(for: [pomodoro.publicID, .v7()])

        #expect(found.map(\.id) == [pomodoro.publicID])
    }

    @Test func entitiesForIdentifiersSkipsTheRunningPomodoro() async throws {
        let running = try store.start(publicID: .v7(), at: .now, duration: 1500)

        #expect(try await query.entities(for: [running.publicID]).isEmpty)
    }

    @Test func suggestionsAreFinishedPomodorosMostRecentFirst() async throws {
        let first = try addCompleted(hoursAfterMorning: 0)
        let second = try addCancelled(hoursAfterMorning: 2)
        try store.start(publicID: .v7(), at: morning.addingTimeInterval(9 * 3600), duration: 1500)

        let suggestions = try await query.suggestedEntities()

        #expect(suggestions.map(\.id) == [second.publicID, first.publicID])
    }

    @Test func suggestionsAreLimited() async throws {
        for hour in 0..<(PomodoroRecordQuery.suggestedLimit + 5) {
            try addCompleted(hoursAfterMorning: Double(hour))
        }

        #expect(try await query.suggestedEntities().count == PomodoroRecordQuery.suggestedLimit)
    }

    @Test func startTimeComparatorsSelectADay() async throws {
        try addCompleted(hoursAfterMorning: -30)
        let today = try addCompleted(hoursAfterMorning: 1)
        try addCompleted(hoursAfterMorning: 30)
        let dayStart = morning
        let dayEnd = morning.addingTimeInterval(24 * 3600)
        let comparators = [
            #Predicate<PomodoroRecordEntity> { $0.startTime >= dayStart },
            #Predicate<PomodoroRecordEntity> { $0.startTime <= dayEnd }
        ]

        let found = try await query.entities(
            matching: comparators,
            mode: .and,
            sortedBy: [],
            limit: nil
        )

        #expect(found.map(\.id) == [today.publicID])
    }

    @Test func outcomeComparatorSelectsCompletedPomodoros() async throws {
        let completed = try addCompleted(hoursAfterMorning: 0)
        try addCancelled(hoursAfterMorning: 1)
        let raw = PomodoroOutcome.completed.rawValue

        let found = try await query.entities(
            matching: [#Predicate<PomodoroRecordEntity> { $0.outcome.rawValue == raw }],
            mode: .and,
            sortedBy: [],
            limit: nil
        )

        #expect(found.map(\.id) == [completed.publicID])
    }

    @Test func modeOrMatchesEitherComparator() async throws {
        let early = try addCompleted(hoursAfterMorning: 0)
        let late = try addCompleted(hoursAfterMorning: 10)
        try addCompleted(hoursAfterMorning: 5)
        let cutoffEarly = morning.addingTimeInterval(1)
        let cutoffLate = morning.addingTimeInterval(9 * 3600)

        let found = try await query.entities(
            matching: [
                #Predicate<PomodoroRecordEntity> { $0.startTime <= cutoffEarly },
                #Predicate<PomodoroRecordEntity> { $0.startTime >= cutoffLate }
            ],
            mode: .or,
            sortedBy: [],
            limit: nil
        )

        #expect(Set(found.map(\.id)) == [early.publicID, late.publicID])
    }

    @Test func limitTruncatesTheResults() async throws {
        try addCompleted(hoursAfterMorning: 0)
        try addCompleted(hoursAfterMorning: 1)

        let found = try await query.entities(matching: [], mode: .and, sortedBy: [], limit: 1)

        #expect(found.count == 1)
    }
}
