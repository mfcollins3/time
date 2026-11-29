// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import SwiftUI
import TimeShare

struct PomodoroLockScreenView: View {
    let attributes: AlarmAttributes<PomodoroMetadata>
    let state: AlarmPresentationState

    var body: some View {
        VStack {
            title()
            countdown()
        }
        .padding(.all, 12)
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
