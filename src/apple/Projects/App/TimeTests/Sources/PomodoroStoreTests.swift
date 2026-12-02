// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import Foundation
import SwiftData
import Testing

@testable import Time

@MainActor
struct PomodoroStoreTests {
    private let container: ModelContainer
    private let store: PomodoroStore
    private let start = Date(timeIntervalSince1970: 1_800_000_000)

    /// A time before the scheduled end of a Pomodoro started at `start`.
    private var early: Date { start.addingTimeInterval(Pomodoro.duration / 2) }
    private var scheduledEnd: Date { start.addingTimeInterval(Pomodoro.duration) }
    private var late: Date { scheduledEnd.addingTimeInterval(3600) }

    init() throws {
        container = try .pomodoros(inMemory: true)
        store = PomodoroStore(context: container.mainContext)
    }

    private func records() throws -> [Pomodoro] {
        // A new context only sees what was saved.
        try ModelContext(container).fetch(
            FetchDescriptor<Pomodoro>(sortBy: [SortDescriptor(\.startTime)])
        )
    }

    private func onlyRecord() throws -> Pomodoro {
        let all = try records()
        try #require(all.count == 1)
        return all[0]
    }

    @Test func startRecordsStartOnly() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)

        let record = try onlyRecord()
        #expect(record.publicID == id)
        #expect(record.startTime == start)
        #expect(record.endTime == nil)
        #expect(!record.isCancelled)
    }

    @Test func pomodorosGetDistinctIDs() throws {
        let first = try store.start(publicID: .v7(), at: start)
        let second = try store.start(publicID: .v7(), at: late)

        #expect(first.persistentModelID != second.persistentModelID)
        #expect(first.publicID != second.publicID)
        #expect(
            try records().map(\.persistentModelID)
                == [first.persistentModelID, second.persistentModelID]
        )
    }

    @Test func completeSetsEndTime() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.complete(publicID: id, at: early)

        #expect(try onlyRecord().endTime == early)
    }

    @Test func completeSeenLateUsesScheduledEnd() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.complete(publicID: id, at: late)

        #expect(try onlyRecord().endTime == scheduledEnd)
    }

    @Test func completeKeepsFirstEndTime() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.complete(publicID: id, at: early)
        try store.complete(publicID: id, at: scheduledEnd)

        #expect(try onlyRecord().endTime == early)
    }

    @Test func reconcileCompletesAlertingPomodoro() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)

        let running = try store.reconcile(activeAlarms: [id: .alerting], now: late)

        #expect(running == nil)
        #expect(try onlyRecord().endTime == scheduledEnd)
    }

    @Test func reconcileCompletesPomodoroWhoseAlarmIsGoneAfterItsEnd() throws {
        try store.start(publicID: .v7(), at: start)

        try store.reconcile(activeAlarms: [:], now: late)

        #expect(try onlyRecord().endTime == scheduledEnd)
    }

    @Test func reconcileCancelsPomodoroWhoseAlarmIsGoneEarly() throws {
        try store.start(publicID: .v7(), at: start)

        try store.reconcile(activeAlarms: [:], now: early)
        // A later pass must not mistake it for a finished Pomodoro.
        try store.reconcile(activeAlarms: [:], now: late)

        let record = try onlyRecord()
        #expect(record.endTime == nil)
        #expect(record.isCancelled)
    }

    @Test(arguments: [Alarm.State.countdown, .paused])
    func reconcileReturnsRunningPomodoro(state: Alarm.State) throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)

        let running = try store.reconcile(activeAlarms: [id: state], now: early)

        #expect(running?.publicID == id)
        #expect(try onlyRecord().endTime == nil)
        #expect(try !onlyRecord().isCancelled)
    }

    @Test func historyIsMostRecentFirst() throws {
        let ids = (0..<3).map { _ in UUID.v7() }
        for (offset, id) in ids.enumerated() {
            let date = start.addingTimeInterval(Double(offset) * 3600)
            try store.start(publicID: id, at: date)
            try store.complete(publicID: id, at: date.addingTimeInterval(60))
        }

        #expect(try store.history().map(\.publicID) == ids.reversed())
    }

    @Test func historyExcludesRunningPomodoro() throws {
        let done = UUID.v7()
        try store.start(publicID: done, at: start)
        try store.complete(publicID: done, at: early)
        try store.start(publicID: .v7(), at: late)

        #expect(try store.history().map(\.publicID) == [done])
    }

    @Test func historyIncludesCancelledPomodoro() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.reconcile(activeAlarms: [:], now: early)

        let history = try store.history()
        #expect(history.map(\.publicID) == [id])
        #expect(history.first?.isCompleted == false)
    }

    @Test func historyIncludesCompletedPomodoro() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.complete(publicID: id, at: early)

        #expect(try store.history().first?.isCompleted == true)
    }
}
