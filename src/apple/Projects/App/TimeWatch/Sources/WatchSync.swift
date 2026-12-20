// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Observation
import OSLog
import SwiftData
import TimeShare
import WatchConnectivity

/// Moves finished Pomodoros to the iPhone and learns of the Pomodoro running
/// there.
///
/// The watch store is an outbox: a Pomodoro is deleted once the iPhone has
/// acknowledged it. Transfers are queued with `transferUserInfo`, which the system
/// keeps across launches and delivers when the iPhone can be reached. The
/// iPhone ignores a Pomodoro it already has, so sending one twice is safe.
@MainActor
@Observable
final class WatchSync: NSObject, WCSessionDelegate {
    /// The Pomodoro running on the iPhone, as last published by it.
    private(set) var phoneRunning: PomodoroTransfer?

    private static let logger = Logger(subsystem: "software.naked.time", category: "Connectivity")

    /// Held because a `ModelContext` does not keep its container alive.
    @ObservationIgnored private let container: ModelContainer
    @ObservationIgnored private let store: PomodoroStore

    init(container: ModelContainer) {
        self.container = container
        store = PomodoroStore(context: container.mainContext)
        super.init()
    }

    func activate() {
        guard WCSession.isSupported() else { return }

        let session = WCSession.default
        session.delegate = self
        session.activate()
    }

    /// Queues every finished Pomodoro that is not already waiting to be sent.
    /// One that was sent but not yet acknowledged is sent again, which is safe
    /// because the iPhone ignores a Pomodoro it has.
    func flushOutbox() {
        guard WCSession.isSupported(), WCSession.default.activationState == .activated else {
            return
        }

        do {
            try store.settleExpired(now: .now)
            let queued = Set(
                WCSession.default.outstandingUserInfoTransfers.compactMap {
                    PomodoroTransfer(userInfo: $0.userInfo)?.publicID
                }
            )
            var sent = 0
            for pomodoro in try store.history() where !queued.contains(pomodoro.publicID) {
                WCSession.default.transferUserInfo(PomodoroTransfer(pomodoro).userInfo)
                sent += 1
            }
            Self.logger.info(
                """
                Flushed the outbox: queued \(sent, privacy: .public), \
                already waiting \(queued.count, privacy: .public)
                """
            )
        } catch {
            print("Error sending Pomodoros to the iPhone: \(error)")
        }
    }

    // MARK: WCSessionDelegate

    nonisolated func session(
        _ session: WCSession,
        activationDidCompleteWith activationState: WCSessionActivationState,
        error: Error?
    ) {
        let running = (session.receivedApplicationContext[PomodoroTransfer.runningKey]
            as? [String: Any]).flatMap(PomodoroTransfer.init(userInfo:))
        Self.logger.info(
            """
            Session activated: state \(activationState.rawValue, privacy: .public), \
            error: \(String(describing: error), privacy: .public)
            """
        )
        Task { @MainActor in
            phoneRunning = running
            flushOutbox()
        }
    }

    nonisolated func session(
        _ session: WCSession,
        didReceiveApplicationContext applicationContext: [String: Any]
    ) {
        let running = (applicationContext[PomodoroTransfer.runningKey] as? [String: Any])
            .flatMap(PomodoroTransfer.init(userInfo:))
        Task { @MainActor in
            phoneRunning = running
        }
    }

    nonisolated func session(
        _ session: WCSession,
        didFinish userInfoTransfer: WCSessionUserInfoTransfer,
        error: Error?
    ) {
        // A finished transfer only means that it was handed over. The Pomodoro
        // stays until the iPhone acknowledges it, and the next flush queues it
        // again if that never comes.
        Self.logger.info("Transfer finished, error: \(String(describing: error), privacy: .public)")
    }

    nonisolated func session(_ session: WCSession, didReceiveUserInfo userInfo: [String: Any]) {
        guard let id = PomodoroTransfer.acknowledgedID(in: userInfo) else { return }

        Self.logger.info("The iPhone stored Pomodoro \(id, privacy: .public)")
        Task { @MainActor in
            do {
                try store.delete(publicID: id)
            } catch {
                print("Error removing a sent Pomodoro: \(error)")
            }
        }
    }
}
