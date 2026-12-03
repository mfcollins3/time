// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import SwiftUI
import TimeShare

struct PomodoroLockScreenView: View {
    let attributes: AlarmAttributes<PomodoroMetadata>
    let state: AlarmPresentationState

    @Environment(\.activityFamily) private var activityFamily

    var body: some View {
        switch activityFamily {
        case .small:
            smallBody
        default:
            VStack {
                title()
                countdown()
            }
            .padding(.all, 12)
        }
    }

    /// The compact layout for the Smart Stack on Apple Watch.
    @ViewBuilder private var smallBody: some View {
        if case .countdown(let countdown) = state.mode {
            HStack {
                ProgressView(
                    timerInterval: Date.now ... countdown.fireDate,
                    countsDown: true,
                    label: { EmptyView() },
                    currentValueLabel: { EmptyView() }
                )
                .progressViewStyle(.circular)
                .tint(attributes.tintColor)

                Text(timerInterval: Date.now ... countdown.fireDate, countsDown: true)
                    .monospacedDigit()
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        } else {
            title()
        }
    }

    @ViewBuilder private func title() -> some View {
        let title: LocalizedStringResource? = attributes.presentation.countdown?.title
        Text(title ?? "")
    }

    @ViewBuilder private func countdown() -> some View {
        if case .countdown(let countdown) = state.mode {
            Text(timerInterval: Date.now ... countdown.fireDate, countsDown: true)
                .frame(maxWidth: .infinity, alignment: .leading)
        } else {
            EmptyView()
        }
    }
}
