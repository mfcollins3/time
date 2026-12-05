// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import Foundation
import SwiftData
import Testing

import TimeShare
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

    // MARK: - Watch outbox and transfer

    @Test func cancelSetsFlagAndKeepsEndTimeNil() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.cancel(publicID: id)

        let record = try onlyRecord()
        #expect(record.isCancelled)
        #expect(record.endTime == nil)
    }

    @Test func cancelDoesNotUndoACompletedPomodoro() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.complete(publicID: id, at: early)
        try store.cancel(publicID: id)

        let record = try onlyRecord()
        #expect(!record.isCancelled)
        #expect(record.endTime == early)
    }

    @Test func settleExpiredCompletesAtScheduledEnd() throws {
        try store.start(publicID: .v7(), at: start)

        let running = try store.settleExpired(now: late)

        #expect(running == nil)
        #expect(try onlyRecord().endTime == scheduledEnd)
    }

    @Test func settleExpiredLeavesRunningPomodoroOpen() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)

        let running = try store.settleExpired(now: early)

        #expect(running?.publicID == id)
        #expect(try onlyRecord().endTime == nil)
        #expect(try !onlyRecord().isCancelled)
    }

    @Test func settleExpiredIgnoresCancelledPomodoro() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.cancel(publicID: id)

        try store.settleExpired(now: late)

        let record = try onlyRecord()
        #expect(record.isCancelled)
        #expect(record.endTime == nil)
    }

    @Test func receiveStoresCompletedPomodoro() throws {
        let id = UUID.v7()
        let transfer = PomodoroTransfer(publicID: id, startTime: start, endTime: scheduledEnd)

        #expect(try store.receive(transfer))

        let record = try onlyRecord()
        #expect(record.publicID == id)
        #expect(record.startTime == start)
        #expect(record.endTime == scheduledEnd)
        #expect(!record.isCancelled)
    }

    @Test func receiveStoresCancelledPomodoro() throws {
        let transfer = PomodoroTransfer(publicID: .v7(), startTime: start, isCancelled: true)

        try store.receive(transfer)

        let record = try onlyRecord()
        #expect(record.isCancelled)
        #expect(record.endTime == nil)
    }

    @Test func receiveIgnoresDuplicate() throws {
        let transfer = PomodoroTransfer(publicID: .v7(), startTime: start, endTime: scheduledEnd)

        #expect(try store.receive(transfer))
        #expect(try !store.receive(transfer))

        #expect(try records().count == 1)
    }

    @Test func receiveDoesNotOverwriteExistingRecord() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.complete(publicID: id, at: early)

        try store.receive(PomodoroTransfer(publicID: id, startTime: start, isCancelled: true))

        let record = try onlyRecord()
        #expect(record.endTime == early)
        #expect(!record.isCancelled)
    }

    @Test func deleteRemovesOnlyThatPomodoro() throws {
        let keep = UUID.v7()
        let drop = UUID.v7()
        try store.start(publicID: keep, at: start)
        try store.start(publicID: drop, at: late)

        try store.delete(publicID: drop)

        #expect(try records().map(\.publicID) == [keep])
    }

    @Test func transferRoundTripsThroughUserInfo() throws {
        let completed = PomodoroTransfer(publicID: .v7(), startTime: start, endTime: early)
        let open = PomodoroTransfer(publicID: .v7(), startTime: start)
        let cancelled = PomodoroTransfer(publicID: .v7(), startTime: start, isCancelled: true)

        for transfer in [completed, open, cancelled] {
            #expect(PomodoroTransfer(userInfo: transfer.userInfo) == transfer)
        }
    }

    @Test func transferRejectsMalformedUserInfo() {
        #expect(PomodoroTransfer(userInfo: [:]) == nil)
        #expect(PomodoroTransfer(userInfo: ["publicID": "not a uuid", "startTime": start]) == nil)
        #expect(PomodoroTransfer(userInfo: ["publicID": UUID.v7().uuidString]) == nil)
    }

    @Test func acknowledgementIdentifiesThePomodoro() {
        let id = UUID.v7()
        let ack = PomodoroTransfer.acknowledgement(of: id)

        #expect(PomodoroTransfer.acknowledgedID(in: ack) == id)
        // An acknowledgement is not a Pomodoro, and a Pomodoro is not an acknowledgement.
        #expect(PomodoroTransfer(userInfo: ack) == nil)
        let transfer = PomodoroTransfer(publicID: id, startTime: start)
        #expect(PomodoroTransfer.acknowledgedID(in: transfer.userInfo) == nil)
    }

    @Test func transferCopiesARecord() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.complete(publicID: id, at: early)

        let transfer = PomodoroTransfer(try onlyRecord())

        #expect(transfer == PomodoroTransfer(publicID: id, startTime: start, endTime: early))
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

    @Test func addRecordsCompletedPomodoro() throws {
        let id = UUID.v7()
        try store.add(publicID: id, startTime: start, endTime: early)

        let record = try onlyRecord()
        #expect(record.publicID == id)
        #expect(record.startTime == start)
        #expect(record.endTime == early)
        #expect(record.isCompleted)
        #expect(!record.isCancelled)
        #expect(try store.history().map(\.publicID) == [id])
    }

    @Test(arguments: [0.0, -60.0])
    func addRejectsEndNotAfterStart(offset: TimeInterval) throws {
        #expect(throws: PomodoroStoreError.invalidTimeRange) {
            try store.add(startTime: start, endTime: start.addingTimeInterval(offset))
        }
        #expect(try records().isEmpty)
    }

    @Test func updateChangesStartAndEnd() throws {
        let id = UUID.v7()
        try store.add(publicID: id, startTime: start, endTime: early)
        try store.update(publicID: id, startTime: early, endTime: late)

        let record = try onlyRecord()
        #expect(record.startTime == early)
        #expect(record.endTime == late)
        #expect(record.isCompleted)
    }

    @Test(arguments: [0.0, -60.0])
    func updateRejectsEndNotAfterStart(offset: TimeInterval) throws {
        let id = UUID.v7()
        try store.add(publicID: id, startTime: start, endTime: early)

        #expect(throws: PomodoroStoreError.invalidTimeRange) {
            try store.update(
                publicID: id, startTime: late, endTime: late.addingTimeInterval(offset))
        }
        let record = try onlyRecord()
        #expect(record.startTime == start)
        #expect(record.endTime == early)
    }

    @Test func updateGivingEndToCancelledCompletesIt() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.cancel(publicID: id)
        try store.update(publicID: id, startTime: start, endTime: early)

        let record = try onlyRecord()
        #expect(record.endTime == early)
        #expect(record.isCompleted)
        #expect(!record.isCancelled)
    }

    @Test func updateWithoutEndKeepsCancelled() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start)
        try store.cancel(publicID: id)
        try store.update(publicID: id, startTime: early, endTime: nil)

        let record = try onlyRecord()
        #expect(record.startTime == early)
        #expect(record.endTime == nil)
        #expect(record.isCancelled)
    }

    @Test func updateUnknownIDDoesNothing() throws {
        let id = UUID.v7()
        try store.add(publicID: id, startTime: start, endTime: early)
        try store.update(publicID: .v7(), startTime: early, endTime: late)

        let record = try onlyRecord()
        #expect(record.startTime == start)
        #expect(record.endTime == early)
    }
}
