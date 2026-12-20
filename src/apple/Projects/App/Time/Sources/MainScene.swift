// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftData
import SwiftUI
import TimeShare

struct MainScene: Scene {
    let container: ModelContainer
    let timer: PomodoroTimer
    let navigator: AppNavigator

    var body: some Scene {
        WindowGroup {
            MainView()
                .environment(timer)
                .environment(navigator)
        }
        .modelContainer(container)
    }
}
