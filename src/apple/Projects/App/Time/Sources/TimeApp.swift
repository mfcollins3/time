// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import SwiftData
import SwiftUI
import TimeShare

@main
struct TimeApp: App {
    @UIApplicationDelegateAdaptor(AppDelegate.self) var appDelegate

    private let container: ModelContainer
    private let timer: PomodoroTimer
    private let navigator: AppNavigator
    private let indexer: PomodoroIndexer

    /// Runs whenever the system starts the app, including to run an App
    /// Intent with no window, so everything an intent needs is set up here.
    init() {
        let container: ModelContainer
        do {
            container = try .pomodoros()
        } catch {
            // As in the CLI, never run a Pomodoro that cannot be recorded.
            fatalError("Cannot open the Pomodoro history: \(error)")
        }
        let timer = PomodoroTimer(container: container)
        PhoneConnectivity.shared.activate(container: container)

        let navigator = AppNavigator()
        let indexer = PomodoroIndexer(container: container)

        AppDependencyManager.shared.add(dependency: container)
        AppDependencyManager.shared.add(dependency: timer)
        AppDependencyManager.shared.add(dependency: navigator)
        AppDependencyManager.shared.add(dependency: indexer)

        // Siri and Spotlight can only find the history that is indexed.
        indexer.start()

        self.container = container
        self.timer = timer
        self.navigator = navigator
        self.indexer = indexer
    }

    var body: some Scene {
        MainScene(container: container, timer: timer, navigator: navigator)
    }
}
