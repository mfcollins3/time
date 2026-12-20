// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import Foundation
import SwiftData
import Testing

import TimeShare
@testable import Time

@MainActor
struct PomodoroTimerTests {
    private let container: ModelContainer
    private let alarms = FakeAlarmScheduler()
    private let timer: PomodoroTimer
    private let published: PublishedLog

    init() throws {
        container = try .pomodoros(inMemory: true)
        let log = PublishedLog()
        published = log
        timer = PomodoroTimer(
            container: container,
            alarms: alarms,
            publish: { log.values.append($0?.publicID) }
        )
    }

    private func records() throws -> [Pomodoro] {
        try ModelContext(container).fetch(
            FetchDescriptor<Pomodoro>(sortBy: [SortDescriptor(\.startTime)])
        )
    }

    // MARK: Start

    @Test func startSchedulesAnAlarmAndRecordsThePomodoro() async throws {
        alarms.authorizationState = .authorized

        let pomodoro = try await timer.start(duration: 600)

        #expect(alarms.scheduled.map(\.id) == [pomodoro.publicID])
        #expect(alarms.scheduled.first?.duration == 600)
        #expect(pomodoro.duration == 600)
        #expect(try records().map(\.publicID) == [pomodoro.publicID])
        #expect(timer.running?.publicID == pomodoro.publicID)
        #expect(published.values.last == .some(pomodoro.publicID))
    }

    @Test func startWithoutADurationUsesTheDefault() async throws {
        alarms.authorizationState = .authorized

        let pomodoro = try await timer.start()

        #expect(pomodoro.duration == Pomodoro.defaultDuration)
        #expect(alarms.scheduled.first?.duration == Pomodoro.defaultDuration)
    }

    @Test(arguments: [0.0, -60.0])
    func startRejectsADurationThatIsNotPositive(duration: TimeInterval) async throws {
        alarms.authorizationState = .authorized

        await #expect(throws: PomodoroTimer.StartError.invalidDuration) {
            try await timer.start(duration: duration)
        }
        #expect(alarms.scheduled.isEmpty)
        #expect(try records().isEmpty)
    }

    @Test func startIsRefusedWhileAPomodoroIsRunning() async throws {
        alarms.authorizationState = .authorized
        let first = try await timer.start(duration: 600)

        await #expect(throws: PomodoroTimer.StartError.alreadyRunning) {
            try await timer.start(duration: 300)
        }

        #expect(alarms.scheduled.count == 1)
        #expect(timer.running?.publicID == first.publicID)
    }

    @Test func startIsRefusedWhenAlarmsAreDenied() async throws {
        alarms.authorizationState = .denied

        await #expect(throws: PomodoroTimer.StartError.alarmsDenied) {
            try await timer.start()
        }
        #expect(alarms.scheduled.isEmpty)
        #expect(try records().isEmpty)
    }

    @Test func startRequestsAuthorizationWhenNotDetermined() async throws {
        alarms.authorizationState = .notDetermined
        alarms.authorizationAfterRequest = .authorized

        let pomodoro = try await timer.start()

        #expect(alarms.authorizationRequests == 1)
        #expect(alarms.scheduled.map(\.id) == [pomodoro.publicID])
    }

    @Test func startIsRefusedWhenTheUserDeniesAuthorization() async throws {
        alarms.authorizationState = .notDetermined
        alarms.authorizationAfterRequest = .denied

        await #expect(throws: PomodoroTimer.StartError.alarmsDenied) {
            try await timer.start()
        }
        #expect(alarms.scheduled.isEmpty)
    }

    @Test func startRecordsNothingWhenSchedulingFails() async throws {
        alarms.authorizationState = .authorized
        alarms.scheduleError = FakeAlarmScheduler.Failure.scheduling

        await #expect(throws: FakeAlarmScheduler.Failure.scheduling) {
            try await timer.start()
        }
        #expect(try records().isEmpty)
        #expect(timer.running == nil)
    }

    @Test func needsAlarmAuthorizationOnlyUntilTheUserHasDecided() {
        alarms.authorizationState = .notDetermined
        #expect(timer.needsAlarmAuthorization)

        alarms.authorizationState = .authorized
        #expect(!timer.needsAlarmAuthorization)

        alarms.authorizationState = .denied
        #expect(!timer.needsAlarmAuthorization)
    }

    // MARK: Cancel

    @Test func cancelStopsTheAlarmAndRecordsTheCancellation() async throws {
        alarms.authorizationState = .authorized
        let pomodoro = try await timer.start(duration: 600)

        try timer.cancel(publicID: pomodoro.publicID)

        #expect(alarms.cancelled == [pomodoro.publicID])
        #expect(timer.running == nil)
        #expect(try records().first?.isCancelled == true)
        #expect(published.values.last == .some(nil))
    }

    @Test func cancelIsRefusedForAPomodoroThatIsNotRunning() async throws {
        alarms.authorizationState = .authorized
        try await timer.start()

        #expect(throws: PomodoroTimer.CancelError.notRunning) {
            try timer.cancel(publicID: .v7())
        }
        #expect(alarms.cancelled.isEmpty)
        #expect(timer.running != nil)
    }

    @Test func cancelIsRefusedWhenNothingIsRunning() {
        #expect(throws: PomodoroTimer.CancelError.notRunning) {
            try timer.cancel(publicID: .v7())
        }
    }

    // MARK: Sync

    @Test func syncResumesAPomodoroThatIsStillCountingDown() throws {
        let id = UUID.v7()
        try PomodoroStore(context: container.mainContext)
            .start(publicID: id, at: .now, duration: 600)
        alarms.states = [id: .countdown]

        timer.sync(now: .now)

        #expect(timer.running?.publicID == id)
        #expect(published.values.last == .some(id))
    }

    @Test func syncCompletesAnAlertingPomodoro() async throws {
        alarms.authorizationState = .authorized
        let pomodoro = try await timer.start(duration: 600)
        alarms.states = [pomodoro.publicID: .alerting]

        timer.sync(now: pomodoro.startTime.addingTimeInterval(700))

        #expect(timer.running == nil)
        #expect(try records().first?.endTime == pomodoro.scheduledEndTime)
        #expect(published.values.last == .some(nil))
    }

    @Test func syncCancelsAPomodoroWhoseAlarmWasDismissedEarly() async throws {
        alarms.authorizationState = .authorized
        let pomodoro = try await timer.start(duration: 600)
        alarms.states = [:]

        timer.sync(now: pomodoro.startTime.addingTimeInterval(60))

        #expect(timer.running == nil)
        #expect(try records().first?.isCancelled == true)
    }
}

/// Collects what the timer publishes to the watch.
@MainActor
final class PublishedLog {
    var values: [UUID?] = []
}

/// An `AlarmScheduling` that records what it is asked to do.
@MainActor
final class FakeAlarmScheduler: AlarmScheduling {
    enum Failure: Error { case scheduling }

    struct Scheduled: Equatable {
        let id: UUID
        let duration: TimeInterval
    }

    var authorizationState: AlarmManager.AuthorizationState = .notDetermined
    var authorizationAfterRequest: AlarmManager.AuthorizationState = .authorized
    var authorizationRequests = 0
    var scheduleError: (any Error)?
    var states: [UUID: Alarm.State] = [:]
    private(set) var scheduled: [Scheduled] = []
    private(set) var cancelled: [UUID] = []

    func requestAuthorization() async throws -> AlarmManager.AuthorizationState {
        authorizationRequests += 1
        authorizationState = authorizationAfterRequest
        return authorizationState
    }

    func schedule(id: UUID, duration: TimeInterval) async throws {
        if let scheduleError {
            throw scheduleError
        }
        scheduled.append(Scheduled(id: id, duration: duration))
        states[id] = .countdown
    }

    func cancel(id: UUID) throws {
        cancelled.append(id)
        states[id] = nil
    }

    func alarmStates() throws -> [UUID: Alarm.State] {
        states
    }
}
