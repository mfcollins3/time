// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Observation
import SwiftData
import TimeShare

/// Runs the Pomodoro on the iPhone: schedules its alarm, records it in the
/// history, and keeps the two in step. The main screen and the App Intents
/// share one timer, so Siri and Shortcuts do exactly what the Start button does.
@MainActor
@Observable
final class PomodoroTimer {
    enum StartError: Error, Equatable {
        /// The duration is not greater than zero.
        case invalidDuration
        /// A Pomodoro is already running.
        case alreadyRunning
        /// The user has not allowed Naked Time to schedule alarms.
        case alarmsDenied
    }

    enum CancelError: Error, Equatable {
        /// No running Pomodoro has that ID.
        case notRunning
    }

    /// The Pomodoro that is running, if any.
    private(set) var running: Pomodoro?

    @ObservationIgnored private let container: ModelContainer
    @ObservationIgnored private let alarms: any AlarmScheduling
    @ObservationIgnored private let publish: @MainActor (Pomodoro?) -> Void

    private var store: PomodoroStore { PomodoroStore(context: container.mainContext) }

    /// - Parameters:
    ///   - alarms: Schedules the alarms; the system's `AlarmManager` if `nil`.
    ///   - publish: Called with the running Pomodoro, or `nil`, each time it is
    ///     looked at, so that the watch can mirror it; sends it to the watch
    ///     if `nil`.
    init(
        container: ModelContainer,
        alarms: (any AlarmScheduling)? = nil,
        publish: (@MainActor (Pomodoro?) -> Void)? = nil
    ) {
        self.container = container
        self.alarms = alarms ?? SystemAlarmScheduler()
        self.publish = publish ?? { PhoneConnectivity.shared.publishRunning($0) }
    }

    /// Whether the user has yet to decide if Naked Time may schedule alarms.
    /// The system asks in front of the app, so an App Intent that starts a
    /// Pomodoro must come to the foreground first.
    var needsAlarmAuthorization: Bool {
        alarms.authorizationState == .notDetermined
    }

    /// Starts a Pomodoro of `duration`, asking for permission to schedule
    /// alarms if that has not been decided yet.
    ///
    /// - Throws: `StartError` when the Pomodoro cannot start; otherwise the
    ///   error from scheduling the alarm or recording the Pomodoro.
    @discardableResult
    func start(duration: TimeInterval = Pomodoro.defaultDuration) async throws -> Pomodoro {
        guard duration > 0 else {
            throw StartError.invalidDuration
        }

        // A relaunch or an intent can get here before anyone has looked at
        // the alarms.
        sync(now: .now)
        guard running == nil else {
            throw StartError.alreadyRunning
        }
        try await requireAlarmAuthorization()

        let id = UUID.v7()
        // Taken before scheduling, so that the recorded end is never later than
        // the alarm.
        let startTime = Date.now
        try await alarms.schedule(id: id, duration: duration)

        do {
            let pomodoro = try store.start(publicID: id, at: startTime, duration: duration)
            running = pomodoro
            publish(pomodoro)
            return pomodoro
        } catch {
            // Never run a Pomodoro that is not recorded.
            container.mainContext.rollback()
            try? alarms.cancel(id: id)
            throw error
        }
    }

    /// Cancels the running Pomodoro `publicID`.
    ///
    /// - Throws: `CancelError.notRunning` if that Pomodoro is not running.
    func cancel(publicID: UUID) throws {
        sync(now: .now)
        guard running?.publicID == publicID else {
            throw CancelError.notRunning
        }

        try? alarms.cancel(id: publicID)
        try store.cancel(publicID: publicID)
        running = nil
        publish(nil)
    }

    /// Brings the history and the running Pomodoro up to date with the alarms
    /// that exist now, for what happened while nothing was watching.
    func sync(now: Date) {
        do {
            let states = try alarms.alarmStates()

            if let running, states[running.publicID] == .alerting {
                try store.complete(publicID: running.publicID, at: now)
            }
            let current = try store.reconcile(activeAlarms: states, now: now)

            running = current
            publish(current)
        } catch {
            print("Error updating the Pomodoro history: \(error)")
        }
    }

    private func requireAlarmAuthorization() async throws {
        switch alarms.authorizationState {
        case .authorized:
            return
        case .denied:
            throw StartError.alarmsDenied
        case .notDetermined:
            guard try await alarms.requestAuthorization() == .authorized else {
                throw StartError.alarmsDenied
            }
        @unknown default:
            throw StartError.alarmsDenied
        }
    }
}
