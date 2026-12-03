// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation
import SwiftData

/// The first version of the Pomodoro store. Never change a version that has
/// shipped; add a new one and a migration stage instead.
public enum PomodoroSchemaV1: VersionedSchema {
    public static let versionIdentifier = Schema.Version(1, 0, 0)

    public static var models: [any PersistentModel.Type] { [Pomodoro.self] }

    /// A record of one Pomodoro. Its internal ID is `persistentModelID`.
    @Model
    public final class Pomodoro {
        #if DEBUG
        /// Shortened so that the whole countdown can be watched during development.
        public static let duration: TimeInterval = 60
        #else
        public static let duration: TimeInterval = 25 * 60
        #endif

        /// A UUIDv7 that is also the ID of the Pomodoro's alarm.
        @Attribute(.unique) public var publicID: UUID
        public var startTime: Date
        /// `nil` if the Pomodoro was cancelled or has not finished.
        public var endTime: Date?
        /// Keeps a cancelled Pomodoro from later being taken as finished.
        public var isCancelled = false

        /// Whether the Pomodoro ran to its end.
        public var isCompleted: Bool { endTime != nil }

        /// When the Pomodoro finishes if it is not cancelled.
        public var scheduledEndTime: Date { startTime.addingTimeInterval(Self.duration) }

        public init(publicID: UUID, startTime: Date) {
            self.publicID = publicID
            self.startTime = startTime
        }
    }
}

public typealias Pomodoro = PomodoroSchemaV1.Pomodoro

public enum PomodoroMigrationPlan: SchemaMigrationPlan {
    public static var schemas: [any VersionedSchema.Type] { [PomodoroSchemaV1.self] }

    public static var stages: [MigrationStage] { [] }
}

extension ModelContainer {
    /// The container for the Pomodoro history.
    public static func pomodoros(inMemory: Bool = false) throws -> ModelContainer {
        try ModelContainer(
            for: Schema(versionedSchema: PomodoroSchemaV1.self),
            migrationPlan: PomodoroMigrationPlan.self,
            configurations: ModelConfiguration(isStoredInMemoryOnly: inMemory)
        )
    }
}
