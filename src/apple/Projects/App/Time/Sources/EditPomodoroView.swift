// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import OSLog
import SwiftData
import SwiftUI
import TimeShare

/// A form for changing the start and end times of a recorded Pomodoro. A
/// cancelled Pomodoro has no end time until one is added, which makes it
/// completed.
struct EditPomodoroView: View {
    private static let logger = Logger(subsystem: "software.naked.time", category: "History")

    @Environment(\.modelContext) private var modelContext
    @Environment(\.dismiss) private var dismiss

    private let pomodoro: Pomodoro
    private let original: ManualPomodoroDraft
    @State private var draft: ManualPomodoroDraft

    init(pomodoro: Pomodoro) {
        self.pomodoro = pomodoro
        let draft = ManualPomodoroDraft(startTime: pomodoro.startTime, endTime: pomodoro.endTime)
        original = draft
        _draft = State(initialValue: draft)
    }

    /// Whether the times are complete enough to save and differ from the record.
    private var canSave: Bool {
        draft.startTime != nil && !draft.hasInvalidRange
            && (draft.startTime != original.startTime || draft.endTime != original.endTime)
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    PomodoroTimeRow(
                        "add_pomodoro_start",
                        addLabel: "add_pomodoro_add_start",
                        time: draft.startTime,
                        set: { draft.setStartTime($0) },
                        initial: { pomodoro.startTime }
                    )
                    PomodoroTimeRow(
                        "add_pomodoro_end",
                        addLabel: "add_pomodoro_add_end",
                        time: draft.endTime,
                        set: { draft.setEndTime($0) },
                        initial: {
                            draft.startTime?.addingTimeInterval(Pomodoro.defaultDuration) ?? .now
                        }
                    )
                } footer: {
                    if draft.hasInvalidRange {
                        Text("add_pomodoro_invalid_range")
                            .foregroundStyle(.red)
                    }
                }
            }
            .navigationTitle("edit_pomodoro_title")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("cancel") {
                        dismiss()
                    }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("save") {
                        save()
                    }
                    .disabled(!canSave)
                }
            }
            .analyticsScreen(name: "EditPomodoro", class: "EditPomodoroView")
        }
    }

    private func save() {
        guard canSave, let startTime = draft.startTime else {
            return
        }

        do {
            try PomodoroStore(context: modelContext).update(
                publicID: pomodoro.publicID,
                startTime: startTime,
                endTime: draft.endTime
            )
            dismiss()
        } catch {
            Self.logger.error("Error updating Pomodoro: \(error, privacy: .public)")
            modelContext.rollback()
        }
    }
}
