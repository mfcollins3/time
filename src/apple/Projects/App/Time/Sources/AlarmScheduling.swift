// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import AppIntents
import Foundation
import SwiftUI
import TimeShare

/// The part of AlarmKit that a Pomodoro uses, so that `PomodoroTimer` can be
/// tested without scheduling real alarms.
@MainActor
protocol AlarmScheduling {
    var authorizationState: AlarmManager.AuthorizationState { get }

    func requestAuthorization() async throws -> AlarmManager.AuthorizationState

    /// Starts a countdown alarm that alerts after `duration`.
    func schedule(id: UUID, duration: TimeInterval) async throws

    func cancel(id: UUID) throws

    /// The state of every alarm that exists now, by ID.
    func alarmStates() throws -> [UUID: Alarm.State]
}

/// Schedules Pomodoros with the system's `AlarmManager`.
@MainActor
struct SystemAlarmScheduler: AlarmScheduling {
    var authorizationState: AlarmManager.AuthorizationState {
        AlarmManager.shared.authorizationState
    }

    func requestAuthorization() async throws -> AlarmManager.AuthorizationState {
        try await AlarmManager.shared.requestAuthorization()
    }

    func schedule(id: UUID, duration: TimeInterval) async throws {
        let presentation = AlarmPresentation(
            alert: AlarmPresentation.Alert(title: "pomodoro_alert_title"),
            countdown: AlarmPresentation.Countdown(title: "pomodoro_countdown_title")
        )
        let attributes = AlarmAttributes<PomodoroMetadata>(
            presentation: presentation,
            metadata: PomodoroMetadata(),
            tintColor: .green
        )
        let configuration = AlarmManager.AlarmConfiguration(
            countdownDuration: Alarm.CountdownDuration(preAlert: duration, postAlert: nil),
            attributes: attributes,
            // Lets Siri act on the alarm while it counts down or alerts, as in
            // "cancel it".
            appEntityIdentifier: EntityIdentifier(for: PomodoroEntity.self, identifier: id)
        )
        _ = try await AlarmManager.shared.schedule(id: id, configuration: configuration)
    }

    func cancel(id: UUID) throws {
        try AlarmManager.shared.cancel(id: id)
    }

    func alarmStates() throws -> [UUID: Alarm.State] {
        Dictionary(
            uniqueKeysWithValues: try AlarmManager.shared.alarms.map { ($0.id, $0.state) }
        )
    }
}
