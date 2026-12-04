// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftData
import TimeShare
import SwiftUI

/// Lists the finished Pomodoros, most recent first. The add button records a
/// Pomodoro that was done outside Naked Time.
struct PomodoroHistoryView: View {
    @Query(PomodoroStore.historyDescriptor) private var pomodoros: [Pomodoro]

    @State private var showingAddPomodoro = false

    var body: some View {
        Group {
            if pomodoros.isEmpty {
                ContentUnavailableView(
                    "history_empty_title",
                    systemImage: "clock.arrow.circlepath",
                    description: Text("history_empty_message")
                )
            } else {
                List(pomodoros) { pomodoro in
                    PomodoroHistoryRow(pomodoro: pomodoro)
                }
            }
        }
        .navigationTitle("history_title")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                Button {
                    showingAddPomodoro = true
                } label: {
                    Image(systemName: "plus")
                }
                .accessibilityLabel(Text("add_pomodoro"))
            }
        }
        .sheet(isPresented: $showingAddPomodoro) {
            AddPomodoroView()
        }
        .analyticsScreen(name: "History", class: "PomodoroHistoryView")
    }
}

private struct PomodoroHistoryRow: View {
    let pomodoro: Pomodoro

    var body: some View {
        HStack {
            VStack(alignment: .leading, spacing: 4) {
                Text(pomodoro.startTime, format: .dateTime.year().month().day())
                    .font(.headline)
                if let endTime = pomodoro.endTime {
                    Text(
                        "\(pomodoro.startTime.formatted(date: .omitted, time: .shortened)) – \(endTime.formatted(date: .omitted, time: .shortened))"
                    )
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
                } else {
                    Text(pomodoro.startTime, format: .dateTime.hour().minute())
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                }
            }
            Spacer()
            if pomodoro.isCompleted {
                Image(systemName: "checkmark.circle.fill")
                    .foregroundStyle(.green)
                    .accessibilityLabel(Text("pomodoro_completed"))
            } else {
                Image(systemName: "exclamationmark.triangle.fill")
                    .foregroundStyle(.red)
                    .accessibilityLabel(Text("pomodoro_not_completed"))
            }
        }
        .accessibilityElement(children: .combine)
    }
}
