// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import OSLog
import SwiftData
import SwiftUI
import TimeShare

/// A form for recording a Pomodoro that was done outside Naked Time. Both the
/// start and end times are required.
struct AddPomodoroView: View {
    private static let logger = Logger(subsystem: "software.naked.time", category: "History")

    @Environment(\.modelContext) private var modelContext
    @Environment(\.dismiss) private var dismiss

    @State private var draft = ManualPomodoroDraft()

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    timeRow(
                        "add_pomodoro_start",
                        addLabel: "add_pomodoro_add_start",
                        time: draft.startTime,
                        set: { draft.setStartTime($0) },
                        initial: { Date.now.addingTimeInterval(-Pomodoro.duration) }
                    )
                    timeRow(
                        "add_pomodoro_end",
                        addLabel: "add_pomodoro_add_end",
                        time: draft.endTime,
                        set: { draft.setEndTime($0) },
                        initial: {
                            draft.startTime?.addingTimeInterval(Pomodoro.duration) ?? .now
                        }
                    )
                } footer: {
                    if draft.hasInvalidRange {
                        Text("add_pomodoro_invalid_range")
                            .foregroundStyle(.red)
                    }
                }
            }
            .navigationTitle("add_pomodoro_title")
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
                    .disabled(!draft.isValid)
                }
            }
            .analyticsScreen(name: "AddPomodoro", class: "AddPomodoroView")
        }
    }

    /// A time that shows a button until it is set, and a picker after that.
    @ViewBuilder
    private func timeRow(
        _ title: LocalizedStringKey,
        addLabel: LocalizedStringKey,
        time: Date?,
        set: @escaping (Date) -> Void,
        initial: () -> Date
    ) -> some View {
        if let time {
            DatePicker(
                title,
                selection: Binding(get: { time }, set: set),
                displayedComponents: [.date, .hourAndMinute]
            )
        } else {
            let initialTime = initial()
            LabeledContent(title) {
                Button(addLabel) {
                    set(initialTime)
                }
            }
        }
    }

    private func save() {
        guard draft.isValid, let startTime = draft.startTime, let endTime = draft.endTime else {
            return
        }

        do {
            try PomodoroStore(context: modelContext).add(startTime: startTime, endTime: endTime)
            dismiss()
        } catch {
            Self.logger.error("Error adding Pomodoro: \(error, privacy: .public)")
            modelContext.rollback()
        }
    }
}
