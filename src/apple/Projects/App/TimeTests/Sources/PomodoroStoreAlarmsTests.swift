// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import Foundation
import SwiftData
import Testing

import TimeShare
@testable import Time

@MainActor
struct PomodoroStoreAlarmsTests {
    private let container: ModelContainer
    private let store: PomodoroStore
    private let start = Date(timeIntervalSince1970: 1_800_000_000)

    /// A time before the scheduled end of a Pomodoro started at `start`.
    private var early: Date { start.addingTimeInterval(Pomodoro.defaultDuration / 2) }
    private var scheduledEnd: Date { start.addingTimeInterval(Pomodoro.defaultDuration) }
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
}
