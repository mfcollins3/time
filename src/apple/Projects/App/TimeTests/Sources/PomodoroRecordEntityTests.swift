// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Testing

import TimeShare
@testable import Time

struct PomodoroRecordEntityTests {
    private let start = Date(timeIntervalSinceReferenceDate: 800_000_000)

    private func completed() -> Pomodoro {
        let pomodoro = Pomodoro(publicID: .v7(), startTime: start, duration: 1500)
        pomodoro.endTime = start.addingTimeInterval(1500)
        return pomodoro
    }

    private func cancelled() -> Pomodoro {
        let pomodoro = Pomodoro(publicID: .v7(), startTime: start, duration: 600)
        pomodoro.isCancelled = true
        return pomodoro
    }

    @Test func completedPomodoroMapsItsFields() {
        let pomodoro = completed()

        let entity = PomodoroRecordEntity(pomodoro)

        #expect(entity.id == pomodoro.publicID)
        #expect(entity.startTime == start)
        #expect(entity.endTime == start.addingTimeInterval(1500))
        #expect(entity.plannedDuration == .seconds(1500))
        #expect(entity.outcome == .completed)
    }

    @Test func cancelledPomodoroHasNoEndTime() {
        let entity = PomodoroRecordEntity(cancelled())

        #expect(entity.endTime == nil)
        #expect(entity.plannedDuration == .seconds(600))
        #expect(entity.outcome == .cancelled)
    }

    @Test func attributeSetDescribesACompletedPomodoro() {
        let attributes = PomodoroRecordEntity(completed()).attributeSet

        #expect(attributes.completionDate == start.addingTimeInterval(1500))
        #expect(attributes.keywords?.contains("pomodoro") == true)
        #expect(attributes.contentDescription?.isEmpty == false)
    }

    @Test func attributeSetOfACancelledPomodoroHasNoCompletionDate() {
        let attributes = PomodoroRecordEntity(cancelled()).attributeSet

        #expect(attributes.completionDate == nil)
    }
}
