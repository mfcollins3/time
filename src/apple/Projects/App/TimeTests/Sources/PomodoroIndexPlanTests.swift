// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Testing

@testable import Time

struct PomodoroIndexPlanTests {
    private let first = UUID.v7()
    private let second = UUID.v7()
    private let third = UUID.v7()

    @Test func nothingIsStaleWhenTheIndexMatchesTheHistory() {
        #expect(PomodoroIndexPlan.staleIDs(finished: [first, second], indexed: [first, second]).isEmpty)
    }

    @Test func aDeletedPomodoroIsStale() {
        #expect(PomodoroIndexPlan.staleIDs(finished: [first], indexed: [first, second]) == [second])
    }

    @Test func aPomodoroThatIsNotFinishedYetIsNotStaleWhenItWasNeverIndexed() {
        #expect(PomodoroIndexPlan.staleIDs(finished: [first], indexed: [first]).isEmpty)
    }

    @Test func everyIndexedPomodoroIsStaleWhenTheHistoryIsEmpty() {
        let stale = PomodoroIndexPlan.staleIDs(finished: [], indexed: [first, second, third])

        #expect(Set(stale) == [first, second, third])
    }
}
