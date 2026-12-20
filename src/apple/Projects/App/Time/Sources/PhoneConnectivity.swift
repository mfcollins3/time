// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import OSLog
import SwiftData
import TimeShare
import WatchConnectivity

/// Receives the Pomodoros that were done on the watch and tells the watch which
/// Pomodoro is running here.
@MainActor
final class PhoneConnectivity: NSObject, WCSessionDelegate {
    static let shared = PhoneConnectivity()

    private static let logger = Logger(subsystem: "software.naked.time", category: "Connectivity")

    private var container: ModelContainer?

    /// Starts the session. Transfers that arrived while the app was not
    /// running are delivered once the delegate is set.
    func activate(container: ModelContainer) {
        guard WCSession.isSupported() else { return }

        self.container = container
        let session = WCSession.default
        session.delegate = self
        session.activate()
    }

    /// Publishes the running Pomodoro, or `nil` when none is running. The
    /// watch reads only the latest value.
    func publishRunning(_ pomodoro: Pomodoro?) {
        guard WCSession.isSupported(), WCSession.default.activationState == .activated,
            WCSession.default.isWatchAppInstalled
        else {
            return
        }

        let context: [String: Any] = pomodoro.map {
            [PomodoroTransfer.runningKey: PomodoroTransfer($0).userInfo]
        } ?? [:]
        do {
            try WCSession.default.updateApplicationContext(context)
        } catch {
            print("Error publishing the running Pomodoro: \(error)")
        }
    }

    private func receive(_ transfer: PomodoroTransfer) {
        guard let container else { return }

        do {
            let added = try PomodoroStore(context: container.mainContext).receive(transfer)
            Self.logger.info(
                """
                Received Pomodoro \(transfer.publicID, privacy: .public) from the watch; \
                added: \(added, privacy: .public)
                """
            )
            // Only now may the watch forget it. An existing record is stored too.
            WCSession.default.transferUserInfo(PomodoroTransfer.acknowledgement(of: transfer.publicID))
        } catch {
            Self.logger.error("Error recording a Pomodoro from the watch: \(error, privacy: .public)")
        }
    }

    // MARK: WCSessionDelegate

    nonisolated func session(
        _ session: WCSession,
        activationDidCompleteWith activationState: WCSessionActivationState,
        error: Error?
    ) {
        Self.logger.info(
            """
            Session activated: state \(activationState.rawValue, privacy: .public), \
            watch app installed: \(session.isWatchAppInstalled, privacy: .public), \
            error: \(String(describing: error), privacy: .public)
            """
        )
    }

    nonisolated func sessionDidBecomeInactive(_ session: WCSession) {}

    nonisolated func sessionDidDeactivate(_ session: WCSession) {
        // Another watch was paired.
        session.activate()
    }

    nonisolated func session(_ session: WCSession, didReceiveUserInfo userInfo: [String: Any] = [:]) {
        guard let transfer = PomodoroTransfer(userInfo: userInfo) else {
            Self.logger.error(
                """
                Ignored a user info transfer that is not a Pomodoro: \
                \(userInfo.keys.sorted(), privacy: .public)
                """
            )
            return
        }

        Task { @MainActor in
            receive(transfer)
        }
    }
}
