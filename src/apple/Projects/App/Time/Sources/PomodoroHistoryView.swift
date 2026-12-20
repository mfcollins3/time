// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import OSLog
import SwiftData
import TimeShare
import SwiftUI

/// Lists the finished Pomodoros, most recent first. Swiping a row offers to
/// delete it after the user confirms. The add button records a Pomodoro that
/// was done outside Naked Time, and tapping a Pomodoro edits its times.
struct PomodoroHistoryView: View {
    private static let logger = Logger(subsystem: "software.naked.time", category: "History")

    @Environment(\.modelContext) private var modelContext
    @Environment(AppNavigator.self) private var navigator
    @Query(PomodoroStore.historyDescriptor) private var pomodoros: [Pomodoro]

    /// The Pomodoro the user asked to delete, awaiting confirmation.
    @State private var pendingDeletion: Pomodoro?
    @State private var showingAddPomodoro = false
    @State private var editingPomodoro: Pomodoro?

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
                    Button {
                        editingPomodoro = pomodoro
                    } label: {
                        PomodoroHistoryRow(pomodoro: pomodoro)
                    }
                    .tint(.primary)
                    .accessibilityHint(Text("edit_pomodoro_hint"))
                    .swipeActions(edge: .trailing, allowsFullSwipe: true) {
                        // Not `.destructive`: that role removes the row
                        // before the user has confirmed.
                        Button("pomodoro_delete", systemImage: "trash") {
                            pendingDeletion = pomodoro
                        }
                        .tint(.red)
                    }
                    // Attached to the row so that, where the dialog is
                    // shown as a popover, it points at this row.
                    .confirmationDialog(
                        "pomodoro_delete_confirm_title",
                        isPresented: isConfirmingDeletion(of: pomodoro),
                        titleVisibility: .visible
                    ) {
                        Button("pomodoro_delete", role: .destructive) {
                            withAnimation {
                                delete(pomodoro)
                            }
                        }
                    } message: {
                        Text("pomodoro_delete_confirm_message")
                    }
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
        .sheet(item: $editingPomodoro) { pomodoro in
            EditPomodoroView(pomodoro: pomodoro)
        }
        .task(id: navigator.pendingEditID) {
            openQueuedPomodoro()
        }
        .analyticsScreen(name: "History", class: "PomodoroHistoryView")
    }

    /// Opens the Pomodoro that Siri or Spotlight asked for, once it is listed.
    private func openQueuedPomodoro() {
        guard let id = navigator.pendingEditID else { return }

        if let pomodoro = pomodoros.first(where: { $0.publicID == id }) {
            editingPomodoro = pomodoro
        }
        // A Pomodoro that is gone (deleted since it was indexed) is dropped too.
        _ = navigator.takePendingEdit()
    }

    /// Whether the confirmation for deleting `pomodoro` is showing.
    private func isConfirmingDeletion(of pomodoro: Pomodoro) -> Binding<Bool> {
        Binding(
            get: { pendingDeletion === pomodoro },
            set: { if !$0 { pendingDeletion = nil } }
        )
    }

    private func delete(_ pomodoro: Pomodoro) {
        do {
            try PomodoroStore(context: modelContext).delete(publicID: pomodoro.publicID)
        } catch {
            Self.logger.error("Error deleting Pomodoro: \(error, privacy: .public)")
        }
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
                        """
                        \(pomodoro.startTime.formatted(date: .omitted, time: .shortened)) – \
                        \(endTime.formatted(date: .omitted, time: .shortened))
                        """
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
