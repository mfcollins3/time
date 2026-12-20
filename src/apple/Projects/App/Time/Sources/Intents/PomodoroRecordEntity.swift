// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import CoreSpotlight
import Foundation
import SwiftData
import TimeShare

/// A finished Pomodoro, as Spotlight, Siri, and Shortcuts see it: a session
/// that started at some time and was completed or cancelled. It is a snapshot
/// of a `Pomodoro` record, which is a SwiftData model and so cannot be an
/// entity. (`PomodoroEntity` is the running timer; this is the history.)
struct PomodoroRecordEntity: IndexedEntity {
    static let typeDisplayRepresentation: TypeDisplayRepresentation = "pomodoro_record_type"
    static let defaultQuery = PomodoroRecordQuery()

    let id: UUID

    // TODO(27.3): add `description:` to each property for Siri's model once the
    // deployment target reaches iOS 27.3.
    @Property(title: "pomodoro_record_start_time", indexingKey: \.startDate)
    var startTime: Date

    /// `nil` for a cancelled Pomodoro.
    @Property(title: "pomodoro_record_end_time", indexingKey: \.endDate)
    var endTime: Date?

    @Property(title: "pomodoro_record_planned_length")
    var plannedDuration: Duration

    @Property(title: "pomodoro_record_outcome")
    var outcome: PomodoroOutcome

    var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(
            title: "pomodoro_record_title",
            subtitle: "\(timeRange) · \(String(localized: outcome.localizedName))",
            image: .init(systemName: "timer")
        )
    }

    var attributeSet: CSSearchableItemAttributeSet {
        let attributes = defaultAttributeSet
        let length = plannedDuration.formatted(.units(allowed: [.minutes], width: .wide))
        attributes.contentDescription = "\(String(localized: outcome.localizedName)), \(length)"
        attributes.keywords = ["pomodoro", "focus"]
        attributes.completionDate = endTime
        return attributes
    }

    init(_ pomodoro: Pomodoro) {
        id = pomodoro.publicID
        startTime = pomodoro.startTime
        endTime = pomodoro.endTime
        plannedDuration = .seconds(pomodoro.duration)
        outcome = pomodoro.isCompleted ? .completed : .cancelled
    }

    /// The day and times it ran, such as "Dec 20, 2:00 – 2:25 PM".
    private var timeRange: String {
        guard let endTime else {
            return startTime.formatted(date: .abbreviated, time: .shortened)
        }
        return (startTime..<endTime).formatted(.interval.day().month().hour().minute())
    }
}
