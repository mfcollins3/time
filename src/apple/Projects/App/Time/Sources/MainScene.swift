// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftData
import TimeShare
import SwiftUI

struct MainScene: Scene {
    private let container: ModelContainer

    init() {
        do {
            container = try .pomodoros()
            PhoneConnectivity.shared.activate(container: container)
        } catch {
            // As in the CLI, never run a Pomodoro that cannot be recorded.
            fatalError("Cannot open the Pomodoro history: \(error)")
        }
    }

    var body: some Scene {
        WindowGroup {
            MainView()
        }
        .modelContainer(container)
    }
}
