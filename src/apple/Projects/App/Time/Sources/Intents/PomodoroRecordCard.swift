// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftUI

/// The card Siri shows for a finished Pomodoro. It is drawn ahead of time, so
/// everything it shows is already on the entity.
struct PomodoroRecordCard: View {
    let entity: PomodoroRecordEntity

    var body: some View {
        VStack(alignment: .leading) {
            Label("pomodoro_record_title", systemImage: "timer")
                .font(.headline)
            Text(entity.timeRange)
                .font(.title3)
            Label(
                String(localized: entity.outcome.localizedName),
                systemImage: entity.outcome == .completed
                    ? "checkmark.circle.fill" : "exclamationmark.triangle.fill"
            )
            .foregroundStyle(entity.outcome == .completed ? .green : .red)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
