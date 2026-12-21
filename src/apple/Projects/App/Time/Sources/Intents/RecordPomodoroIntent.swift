// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import Foundation
import SwiftData
import TimeShare

/// Records a Pomodoro that was done outside Naked Time, for Siri's model:
/// "Log a Pomodoro I did from 2 to 2:25". It is the intent behind the Add
/// Pomodoro form.
@AppIntent(.tool)
struct RecordPomodoroIntent {
    static let title: LocalizedStringResource = "pomodoro_record_intent_title"
    static let description = IntentDescription(
        "pomodoro_record_intent_description",
        searchKeywords: [
            "pomodoro_keyword_pomodoro", "pomodoro_keyword_focus", "pomodoro_keyword_log"
        ]
    )

    @Parameter(
        title: "pomodoro_record_start_time",
        description: "pomodoro_record_intent_start_description"
    )
    var startTime: Date

    @Parameter(
        title: "pomodoro_record_end_time",
        description: "pomodoro_record_intent_end_description"
    )
    var endTime: Date

    @Dependency var container: ModelContainer
    @Dependency var indexer: PomodoroIndexer

    @MainActor
    func perform() async throws -> some ReturnsValue<PomodoroRecordEntity> {
        guard startTime < endTime else {
            throw PomodoroIntentError.invalidTimeRange
        }
        guard endTime <= .now else {
            throw PomodoroIntentError.endsInTheFuture
        }

        // People repeat requests, so a Pomodoro that is already recorded for
        // exactly this time is returned instead of recorded twice.
        let context = container.mainContext
        let start = startTime
        let end = endTime
        let existing = try context.fetch(
            FetchDescriptor<Pomodoro>(
                predicate: #Predicate { $0.startTime == start && $0.endTime == end }
            )
        )
        let pomodoro = try existing.first ?? PomodoroStore(context: context).add(
            startTime: startTime,
            endTime: endTime
        )

        // Siri has to find it in the next request.
        try? await indexer.reindex(identifiers: [pomodoro.publicID])
        return .result(value: PomodoroRecordEntity(pomodoro))
    }
}
