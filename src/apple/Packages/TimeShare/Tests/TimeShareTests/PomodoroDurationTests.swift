// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import SwiftData
import Testing

@testable import TimeShare

/// Pomodoros that keep their own duration.
@MainActor
struct PomodoroDurationTests {
    private let container: ModelContainer
    private let store: PomodoroStore
    private let start = Date(timeIntervalSince1970: 1_800_000_000)

    private var scheduledEnd: Date { start.addingTimeInterval(Pomodoro.defaultDuration) }
    private var late: Date { scheduledEnd.addingTimeInterval(3600) }

    init() throws {
        container = try .pomodoros(inMemory: true)
        store = PomodoroStore(context: container.mainContext)
    }

    private func records() throws -> [Pomodoro] {
        try ModelContext(container).fetch(
            FetchDescriptor<Pomodoro>(sortBy: [SortDescriptor(\.startTime)])
        )
    }

    private func onlyRecord() throws -> Pomodoro {
        let all = try records()
        try #require(all.count == 1)
        return all[0]
    }

    @Test func startDefaultsToTheStandardDuration() throws {
        let pomodoro = try store.start(publicID: .v7(), at: start)

        #expect(pomodoro.duration == Pomodoro.defaultDuration)
        #expect(pomodoro.scheduledEndTime == scheduledEnd)
    }

    @Test func startRecordsACustomDuration() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start, duration: 600)

        let record = try onlyRecord()
        #expect(record.duration == 600)
        #expect(record.scheduledEndTime == start.addingTimeInterval(600))
    }

    @Test(arguments: [0.0, -1.0, -600.0])
    func startRejectsADurationThatIsNotPositive(duration: TimeInterval) throws {
        #expect(throws: PomodoroStoreError.invalidDuration) {
            try store.start(publicID: .v7(), at: start, duration: duration)
        }
        #expect(try records().isEmpty)
    }

    @Test func completeSeenLateUsesTheCustomScheduledEnd() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start, duration: 600)
        try store.complete(publicID: id, at: late)

        #expect(try onlyRecord().endTime == start.addingTimeInterval(600))
    }

    @Test func settleExpiredUsesTheCustomDuration() throws {
        let id = UUID.v7()
        try store.start(publicID: id, at: start, duration: 600)

        let stillRunning = try store.settleExpired(now: start.addingTimeInterval(300))
        #expect(stillRunning?.publicID == id)

        let afterEnd = try store.settleExpired(now: start.addingTimeInterval(601))
        #expect(afterEnd == nil)
        #expect(try onlyRecord().endTime == start.addingTimeInterval(600))
    }

    @Test func receiveKeepsTheTransferredDuration() throws {
        let transfer = PomodoroTransfer(publicID: .v7(), startTime: start, duration: 600)

        try store.receive(transfer)

        #expect(try onlyRecord().duration == 600)
    }

    @Test func transferCopiesTheDuration() throws {
        try store.start(publicID: .v7(), at: start, duration: 600)

        #expect(PomodoroTransfer(try onlyRecord()).duration == 600)
    }

    @Test func aV1StoreMigratesWithTheDefaultDuration() throws {
        let url = URL.temporaryDirectory.appending(path: "\(UUID.v7()).store")
        defer { try? FileManager.default.removeItem(at: url) }

        let id = UUID.v7()
        do {
            let v1 = try ModelContainer(
                for: Schema(versionedSchema: PomodoroSchemaV1.self),
                configurations: ModelConfiguration(url: url)
            )
            v1.mainContext.insert(PomodoroSchemaV1.Pomodoro(publicID: id, startTime: start))
            try v1.mainContext.save()
        }

        let migrated = try ModelContainer(
            for: Schema(versionedSchema: PomodoroSchemaV2.self),
            migrationPlan: PomodoroMigrationPlan.self,
            configurations: ModelConfiguration(url: url)
        )
        let records = try ModelContext(migrated).fetch(FetchDescriptor<Pomodoro>())

        #expect(records.map(\.publicID) == [id])
        #expect(records.first?.duration == Pomodoro.defaultDuration)
    }
}
