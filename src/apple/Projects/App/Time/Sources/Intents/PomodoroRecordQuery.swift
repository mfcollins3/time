// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import CoreSpotlight
import Foundation
import SwiftData
import TimeShare

/// Finds finished Pomodoros for Siri and Shortcuts, and reindexes them in
/// Spotlight when the system asks.
struct PomodoroRecordQuery: IndexedEntityQuery, EntityPropertyQuery {
    typealias ComparatorMappingType = Predicate<PomodoroRecordEntity>

    static let suggestedLimit = 20

    @Dependency var container: ModelContainer
    @Dependency var indexer: PomodoroIndexer

    static let properties = QueryProperties {
        Property(\PomodoroRecordEntity.$startTime) {
            LessThanOrEqualToComparator { value in
                #Predicate<PomodoroRecordEntity> { $0.startTime <= value }
            }
            GreaterThanOrEqualToComparator { value in
                #Predicate<PomodoroRecordEntity> { $0.startTime >= value }
            }
        }
        Property(\PomodoroRecordEntity.$endTime) {
            LessThanOrEqualToComparator { value in
                // A cancelled Pomodoro has no end time, so it never matches.
                let never = Date.distantFuture
                return #Predicate<PomodoroRecordEntity> { ($0.endTime ?? never) <= value }
            }
            GreaterThanOrEqualToComparator { value in
                let never = Date.distantPast
                return #Predicate<PomodoroRecordEntity> { ($0.endTime ?? never) >= value }
            }
        }
        Property(\PomodoroRecordEntity.$outcome) {
            EqualToComparator { value in
                let raw = value.rawValue
                return #Predicate<PomodoroRecordEntity> { $0.outcome.rawValue == raw }
            }
            NotEqualToComparator { value in
                let raw = value.rawValue
                return #Predicate<PomodoroRecordEntity> { $0.outcome.rawValue != raw }
            }
        }
    }

    static let sortingOptions = SortingOptions {
        SortableBy(\PomodoroRecordEntity.$startTime)
        SortableBy(\PomodoroRecordEntity.$endTime)
    }

    static var findIntentDescription: IntentDescription? {
        IntentDescription(
            "pomodoro_find_intent_description",
            searchKeywords: ["pomodoro_keyword_pomodoro", "pomodoro_keyword_focus"],
            resultValueName: "pomodoro_record_type"
        )
    }

    @MainActor
    func entities(for identifiers: [PomodoroRecordEntity.ID]) async throws -> [PomodoroRecordEntity] {
        try ModelContext(container).fetch(
            FetchDescriptor<Pomodoro>(
                predicate: #Predicate { identifiers.contains($0.publicID) }
            )
        )
        .filter { $0.endTime != nil || $0.isCancelled }
        .map(PomodoroRecordEntity.init)
    }

    @MainActor
    func suggestedEntities() async throws -> [PomodoroRecordEntity] {
        var descriptor = PomodoroStore.historyDescriptor
        descriptor.fetchLimit = Self.suggestedLimit
        return try ModelContext(container).fetch(descriptor).map(PomodoroRecordEntity.init)
    }

    @MainActor
    func entities(
        matching comparators: [Predicate<PomodoroRecordEntity>],
        mode: ComparatorMode,
        sortedBy: [EntityQuerySort<PomodoroRecordEntity>],
        limit: Int?
    ) async throws -> [PomodoroRecordEntity] {
        let history = try ModelContext(container).fetch(PomodoroStore.historyDescriptor)
            .map(PomodoroRecordEntity.init)
        var matches = try history.filter { entity in
            guard !comparators.isEmpty else { return true }
            switch mode {
            case .and: return try comparators.allSatisfy { try $0.evaluate(entity) }
            case .or: return try comparators.contains { try $0.evaluate(entity) }
            }
        }
        for sort in sortedBy.reversed() {
            matches.sort {
                let ascending = sort.order == .ascending
                switch sort.by {
                case \PomodoroRecordEntity.$startTime:
                    return ascending ? $0.startTime < $1.startTime : $0.startTime > $1.startTime
                default:
                    let lhs = $0.endTime ?? .distantFuture
                    let rhs = $1.endTime ?? .distantFuture
                    return ascending ? lhs < rhs : lhs > rhs
                }
            }
        }
        return limit.map { Array(matches.prefix($0)) } ?? matches
    }

    @MainActor
    func reindexEntities(
        for identifiers: [PomodoroRecordEntity.ID],
        indexDescription: CSSearchableIndexDescription
    ) async throws {
        try await indexer.reindex(identifiers: identifiers)
    }

    @MainActor
    func reindexAllEntities(indexDescription: CSSearchableIndexDescription) async throws {
        try await indexer.reindexAll()
    }
}
