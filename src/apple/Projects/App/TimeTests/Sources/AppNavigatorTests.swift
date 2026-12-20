// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Testing

@testable import Time

@MainActor
struct AppNavigatorTests {
    @Test func startsAtTheMainScreen() {
        let navigator = AppNavigator()

        #expect(navigator.path.isEmpty)
        #expect(navigator.pendingEditID == nil)
    }

    @Test func openingAPomodoroShowsTheHistoryAndQueuesTheEdit() {
        let navigator = AppNavigator()
        let id = UUID.v7()

        navigator.open(pomodoro: id)

        #expect(navigator.path == [.history])
        #expect(navigator.pendingEditID == id)
    }

    @Test func openingAPomodoroDoesNotStackTheHistoryTwice() {
        let navigator = AppNavigator()

        navigator.open(pomodoro: .v7())
        navigator.open(pomodoro: .v7())

        #expect(navigator.path == [.history])
    }

    @Test func takingTheEditClearsIt() {
        let navigator = AppNavigator()
        let id = UUID.v7()
        navigator.open(pomodoro: id)

        #expect(navigator.takePendingEdit() == id)
        #expect(navigator.takePendingEdit() == nil)
    }
}
