// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Observation

/// Where the main screen is showing. Shared by the views and by the App
/// Intents that open the app to a Pomodoro, which can run before any view
/// exists, so the destination is kept here until a view reads it.
@MainActor
@Observable
final class AppNavigator {
    enum Route: Hashable {
        case history
    }

    var path: [Route] = []

    /// A Pomodoro the history should open for editing once it appears.
    private(set) var pendingEditID: UUID?

    /// Shows the history and queues `id` to be opened for editing.
    func open(pomodoro id: UUID) {
        path = [.history]
        pendingEditID = id
    }

    /// Hands over the queued Pomodoro, once.
    func takePendingEdit() -> UUID? {
        defer { pendingEditID = nil }
        return pendingEditID
    }
}
