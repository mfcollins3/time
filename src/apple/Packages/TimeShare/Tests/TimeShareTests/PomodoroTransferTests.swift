// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import Testing

@testable import TimeShare

struct PomodoroTransferTests {
    private let start = Date(timeIntervalSince1970: 1_800_000_000)

    @Test func durationDefaultsToTheStandardDuration() {
        let transfer = PomodoroTransfer(publicID: .v7(), startTime: start)

        #expect(transfer.duration == Pomodoro.defaultDuration)
        #expect(transfer.scheduledEndTime == start.addingTimeInterval(Pomodoro.defaultDuration))
    }

    @Test func scheduledEndUsesTheDuration() {
        let transfer = PomodoroTransfer(publicID: .v7(), startTime: start, duration: 600)

        #expect(transfer.scheduledEndTime == start.addingTimeInterval(600))
    }

    @Test func customDurationRoundTripsThroughUserInfo() {
        let transfer = PomodoroTransfer(publicID: .v7(), startTime: start, duration: 600)

        #expect(PomodoroTransfer(userInfo: transfer.userInfo) == transfer)
    }

    @Test func userInfoWithoutADurationUsesTheDefault() {
        // What a watch that predates custom durations sends.
        let userInfo: [String: Any] = [
            "publicID": UUID.v7().uuidString,
            "startTime": start,
            "isCancelled": false
        ]

        #expect(PomodoroTransfer(userInfo: userInfo)?.duration == Pomodoro.defaultDuration)
    }

    @Test(arguments: [0.0, -60.0])
    func userInfoWithAnInvalidDurationUsesTheDefault(duration: TimeInterval) {
        let userInfo: [String: Any] = [
            "publicID": UUID.v7().uuidString,
            "startTime": start,
            "duration": duration
        ]

        #expect(PomodoroTransfer(userInfo: userInfo)?.duration == Pomodoro.defaultDuration)
    }
}
