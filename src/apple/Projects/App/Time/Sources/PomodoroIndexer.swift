// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import CoreSpotlight
import Foundation
import OSLog
import SwiftData
import TimeShare

/// Decides what the Spotlight index holds.
enum PomodoroIndexPlan {
    /// The indexed Pomodoros that are no longer finished history, such as
    /// ones that were deleted.
    static func staleIDs(finished: [UUID], indexed: Set<UUID>) -> [UUID] {
        Array(indexed.subtracting(finished))
    }
}

/// Keeps the finished Pomodoros in the Spotlight index, so that Siri and
/// Spotlight can find them.
@MainActor
final class PomodoroIndexer {
    private static let logger = Logger(subsystem: "software.naked.time", category: "Spotlight")

    private let container: ModelContainer
    private let index: CSSearchableIndex
    private var indexed: Set<UUID> = []
    private var observation: Task<Void, Never>?

    init(container: ModelContainer, index: CSSearchableIndex = .default()) {
        self.container = container
        self.index = index
    }

    /// Indexes the history now and again after every save to the store, which
    /// covers Pomodoros that finish, are cancelled, edited, deleted, or sent
    /// from the watch, wherever the save happens.
    func start() {
        guard observation == nil else { return }

        observation = Task { [weak self] in
            await self?.syncSafely()
            for await _ in NotificationCenter.default.notifications(named: ModelContext.didSave).map({ _ in () }) {
                await self?.syncSafely()
            }
        }
    }

    func reindexAll() async throws {
        try await sync()
    }

    func reindex(identifiers: [UUID]) async throws {
        let wanted = Set(identifiers)
        let entities = try finishedEntities().filter { wanted.contains($0.id) }
        guard CSSearchableIndex.isIndexingAvailable() else { return }

        try await index.indexAppEntities(entities)
    }

    /// Indexes every finished Pomodoro and removes the ones that are gone.
    private func sync() async throws {
        guard CSSearchableIndex.isIndexingAvailable() else { return }

        let entities = try finishedEntities()
        try await index.indexAppEntities(entities)

        let stale = PomodoroIndexPlan.staleIDs(finished: entities.map(\.id), indexed: indexed)
        if !stale.isEmpty {
            try await index.deleteAppEntities(identifiedBy: stale, ofType: PomodoroRecordEntity.self)
        }
        indexed = Set(entities.map(\.id))
    }

    private func syncSafely() async {
        do {
            try await sync()
        } catch {
            Self.logger.error("Error indexing the Pomodoro history: \(error, privacy: .public)")
        }
    }

    private func finishedEntities() throws -> [PomodoroRecordEntity] {
        try ModelContext(container).fetch(PomodoroStore.historyDescriptor)
            .map(PomodoroRecordEntity.init)
    }
}
