// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Testing

import TimeShare
@testable import Time

struct ManualPomodoroDraftTests {
    private let start = Date(timeIntervalSince1970: 1_800_000_000)

    @Test func startsEmptyAndInvalid() {
        let draft = ManualPomodoroDraft()

        #expect(draft.startTime == nil)
        #expect(draft.endTime == nil)
        #expect(!draft.isValid)
        #expect(!draft.hasInvalidRange)
    }

    @Test func settingStartFillsEndWithStandardDuration() {
        var draft = ManualPomodoroDraft()
        draft.setStartTime(start)

        #expect(draft.endTime == start.addingTimeInterval(Pomodoro.defaultDuration))
        #expect(draft.isValid)
    }

    @Test func changingStartMovesUneditedEnd() {
        var draft = ManualPomodoroDraft()
        draft.setStartTime(start)
        let later = start.addingTimeInterval(3600)
        draft.setStartTime(later)

        #expect(draft.endTime == later.addingTimeInterval(Pomodoro.defaultDuration))
    }

    @Test func changingStartKeepsEditedEnd() {
        var draft = ManualPomodoroDraft()
        draft.setStartTime(start)
        let end = start.addingTimeInterval(7200)
        draft.setEndTime(end)
        draft.setStartTime(start.addingTimeInterval(60))

        #expect(draft.endTime == end)
    }

    @Test func endWithoutStartIsInvalid() {
        var draft = ManualPomodoroDraft()
        draft.setEndTime(start)

        #expect(!draft.isValid)
        #expect(!draft.hasInvalidRange)
    }

    @Test(arguments: [0.0, -60.0])
    func endNotAfterStartIsInvalid(offset: TimeInterval) {
        var draft = ManualPomodoroDraft()
        draft.setStartTime(start)
        draft.setEndTime(start.addingTimeInterval(offset))

        #expect(!draft.isValid)
        #expect(draft.hasInvalidRange)
    }

    @Test func editingDraftStartsWithGivenTimes() {
        let end = start.addingTimeInterval(7200)
        let draft = ManualPomodoroDraft(startTime: start, endTime: end)

        #expect(draft.startTime == start)
        #expect(draft.endTime == end)
        #expect(draft.isValid)
    }

    @Test func editingDraftKeepsEndWhenStartChanges() {
        let end = start.addingTimeInterval(7200)
        var draft = ManualPomodoroDraft(startTime: start, endTime: end)
        draft.setStartTime(start.addingTimeInterval(60))

        #expect(draft.endTime == end)
    }

    @Test func editingCancelledDraftHasNoEnd() {
        var draft = ManualPomodoroDraft(startTime: start, endTime: nil)
        draft.setStartTime(start.addingTimeInterval(60))

        #expect(draft.startTime == start.addingTimeInterval(60))
        #expect(draft.endTime == nil)
        #expect(!draft.hasInvalidRange)
    }
}
