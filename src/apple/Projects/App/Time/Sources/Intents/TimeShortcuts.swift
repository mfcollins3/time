// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents

/// The phrases that start and cancel a Pomodoro from Siri, Spotlight, the
/// Action button, and Shortcuts.
struct TimeShortcuts: AppShortcutsProvider {
    static let shortcutTileColor: ShortcutTileColor = .lime

    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: StartPomodoroIntent(),
            phrases: [
                "Start a Pomodoro in \(.applicationName)",
                "Start a Pomodoro with \(.applicationName)",
                "Start \(.applicationName)",
                "Focus with \(.applicationName)"
            ],
            shortTitle: "pomodoro_start_short_title",
            systemImageName: "timer"
        )
    }
}
