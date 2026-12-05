// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftUI

/// A Pomodoro time in a form. It shows a button until the time is set, and a
/// picker after that.
struct PomodoroTimeRow: View {
    private let title: LocalizedStringKey
    private let addLabel: LocalizedStringKey
    private let time: Date?
    private let set: (Date) -> Void
    private let initial: () -> Date

    init(
        _ title: LocalizedStringKey,
        addLabel: LocalizedStringKey,
        time: Date?,
        set: @escaping (Date) -> Void,
        initial: @escaping () -> Date
    ) {
        self.title = title
        self.addLabel = addLabel
        self.time = time
        self.set = set
        self.initial = initial
    }

    var body: some View {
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
}
