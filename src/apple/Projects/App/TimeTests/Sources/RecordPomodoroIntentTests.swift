// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import SwiftData
import Testing

import TimeShare
@testable import Time

@MainActor
struct RecordPomodoroIntentTests {
    private let container: ModelContainer
    private let start = Date.now.addingTimeInterval(-3600)

    init() throws {
        container = try .pomodoros(inMemory: true)
    }

    private func intent(start: Date, end: Date) -> RecordPomodoroIntent {
        // Outside an intent run, a dependency must be set by hand.
        var intent = RecordPomodoroIntent()
        intent.container = container
        intent.indexer = PomodoroIndexer(container: container)
        intent.startTime = start
        intent.endTime = end
        return intent
    }

    private func records() throws -> [Pomodoro] {
        try ModelContext(container).fetch(FetchDescriptor<Pomodoro>())
    }

    @Test func recordsACompletedPomodoro() async throws {
        let end = start.addingTimeInterval(1500)

        let result = try await intent(start: start, end: end).perform()

        let stored = try #require(try records().first)
        #expect(stored.startTime == start)
        #expect(stored.endTime == end)
        #expect(stored.isCompleted)
        #expect(result.value?.id == stored.publicID)
        #expect(result.value?.outcome == .completed)
    }

    @Test func recordingTheSamePomodoroTwiceStoresItOnce() async throws {
        let end = start.addingTimeInterval(1500)
        let first = try await intent(start: start, end: end).perform()

        let second = try await intent(start: start, end: end).perform()

        #expect(try records().count == 1)
        #expect(first.value?.id == second.value?.id)
    }

    @Test(arguments: [0.0, -60.0])
    func aPomodoroThatDoesNotEndAfterItStartsIsRejected(offset: TimeInterval) async throws {
        let subject = intent(start: start, end: start.addingTimeInterval(offset))

        await #expect(throws: PomodoroIntentError.invalidTimeRange) {
            try await subject.perform()
        }
        #expect(try records().isEmpty)
    }

    @Test func aPomodoroThatEndsInTheFutureIsRejected() async throws {
        let subject = intent(start: .now, end: .now.addingTimeInterval(1500))

        await #expect(throws: PomodoroIntentError.endsInTheFuture) {
            try await subject.perform()
        }
        #expect(try records().isEmpty)
    }
}
