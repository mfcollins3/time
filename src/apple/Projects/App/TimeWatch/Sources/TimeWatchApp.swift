// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftData
import SwiftUI
import TimeShare

@main
struct TimeWatchApp: App {
    @State private var timer: WatchPomodoroTimer
    @State private var sync: WatchSync
    @Environment(\.scenePhase) private var scenePhase

    init() {
        let container: ModelContainer
        do {
            container = try .pomodoros()
        } catch {
            // As on the iPhone, never run a Pomodoro that cannot be recorded.
            fatalError("Cannot open the Pomodoro store: \(error)")
        }

        let timer = WatchPomodoroTimer(container: container)
        let sync = WatchSync(container: container)
        timer.onChange = { sync.flushOutbox() }
        sync.activate()
        _timer = State(initialValue: timer)
        _sync = State(initialValue: sync)
    }

    var body: some Scene {
        WindowGroup {
            WatchPomodoroView(timer: timer, sync: sync)
        }
        .onChange(of: scenePhase) { _, phase in
            if phase == .active {
                timer.refresh()
            }
        }
    }
}
