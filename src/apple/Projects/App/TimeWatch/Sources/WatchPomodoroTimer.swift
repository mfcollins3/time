// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Observation
import SwiftData
import TimeShare
import UserNotifications
import WatchKit

/// Runs Pomodoros on the watch. watchOS has no AlarmKit, so the end of a
/// Pomodoro is signalled by a local notification that is scheduled when it
/// starts. Pomodoros are kept in the store only until the iPhone has them
/// (see `WatchSync`).
@MainActor
@Observable
final class WatchPomodoroTimer: NSObject, UNUserNotificationCenterDelegate {
    /// The Pomodoro that is running on the watch, if any.
    private(set) var running: PomodoroTransfer?

    /// Called when a Pomodoro has started, finished or been cancelled, so that
    /// finished Pomodoros can be sent to the iPhone.
    @ObservationIgnored var onChange: (() -> Void)?

    /// Held because a `ModelContext` does not keep its container alive.
    @ObservationIgnored private let container: ModelContainer
    @ObservationIgnored private let store: PomodoroStore
    @ObservationIgnored private let center = UNUserNotificationCenter.current()

    init(container: ModelContainer) {
        self.container = container
        store = PomodoroStore(context: container.mainContext)
        super.init()
        center.delegate = self
    }

    /// Settles what happened while the app was not running and finds the
    /// Pomodoro that is still going.
    func refresh(now: Date = .now) {
        do {
            running = try store.settleExpired(now: now).map(PomodoroTransfer.init)
        } catch {
            print("Error updating the Pomodoro history: \(error)")
        }
        onChange?()
    }

    func start() async {
        guard running == nil else { return }

        do {
            guard try await center.requestAuthorization(options: [.alert, .sound]) else {
                print("Notification authorization denied. Please enable it in settings.")
                return
            }
        } catch {
            print("Error requesting authorization: \(error)")
            return
        }

        let id = UUID.v7()
        let content = UNMutableNotificationContent()
        content.title = String(localized: "pomodoro_alert_title")
        content.body = String(localized: "pomodoro_alert_body")
        content.sound = .default
        let request = UNNotificationRequest(
            identifier: id.uuidString,
            content: content,
            trigger: UNTimeIntervalNotificationTrigger(
                timeInterval: Pomodoro.defaultDuration,
                repeats: false
            )
        )

        // Taken before scheduling, so that the recorded end is never later than
        // the notification.
        let startTime = Date.now
        do {
            try await center.add(request)
        } catch {
            print("Error scheduling notification: \(error)")
            return
        }

        do {
            running = PomodoroTransfer(try store.start(publicID: id, at: startTime))
        } catch {
            // Never run a Pomodoro that is not recorded.
            print("Error recording Pomodoro: \(error)")
            store.context.rollback()
            center.removePendingNotificationRequests(withIdentifiers: [id.uuidString])
        }
        onChange?()
    }

    func cancel() {
        guard let running else { return }

        center.removePendingNotificationRequests(withIdentifiers: [running.publicID.uuidString])
        do {
            try store.cancel(publicID: running.publicID)
        } catch {
            print("Error cancelling Pomodoro: \(error)")
        }
        self.running = nil
        onChange?()
    }

    // MARK: UNUserNotificationCenterDelegate

    nonisolated func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification
    ) async -> UNNotificationPresentationOptions {
        await MainActor.run {
            // The Pomodoro finished while the app was in front.
            refresh()
        }
        return [.banner, .sound]
    }
}
