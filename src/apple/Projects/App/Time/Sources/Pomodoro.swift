// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import SwiftData

/// The first version of the Pomodoro store. Never change a version that has
/// shipped; add a new one and a migration stage instead.
enum PomodoroSchemaV1: VersionedSchema {
    static let versionIdentifier = Schema.Version(1, 0, 0)

    static var models: [any PersistentModel.Type] { [Pomodoro.self] }

    /// A record of one Pomodoro. Its internal ID is `persistentModelID`.
    @Model
    final class Pomodoro {
        #if DEBUG
        /// Shortened so that the whole countdown can be watched during development.
        static let duration: TimeInterval = 60
        #else
        static let duration: TimeInterval = 25 * 60
        #endif

        /// A UUIDv7 that is also the ID of the Pomodoro's alarm.
        @Attribute(.unique) var publicID: UUID
        var startTime: Date
        /// `nil` if the Pomodoro was cancelled or has not finished.
        var endTime: Date?
        /// Keeps a cancelled Pomodoro from later being taken as finished.
        var isCancelled = false

        /// Whether the Pomodoro ran to its end.
        var isCompleted: Bool { endTime != nil }

        /// When the Pomodoro finishes if it is not cancelled.
        var scheduledEndTime: Date { startTime.addingTimeInterval(Self.duration) }

        init(publicID: UUID, startTime: Date) {
            self.publicID = publicID
            self.startTime = startTime
        }
    }
}

typealias Pomodoro = PomodoroSchemaV1.Pomodoro

enum PomodoroMigrationPlan: SchemaMigrationPlan {
    static var schemas: [any VersionedSchema.Type] { [PomodoroSchemaV1.self] }

    static var stages: [MigrationStage] { [] }
}

extension ModelContainer {
    /// The container for the Pomodoro history.
    static func pomodoros(inMemory: Bool = false) throws -> ModelContainer {
        try ModelContainer(
            for: Schema(versionedSchema: PomodoroSchemaV1.self),
            migrationPlan: PomodoroMigrationPlan.self,
            configurations: ModelConfiguration(isStoredInMemoryOnly: inMemory)
        )
    }
}
