// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import SwiftUI
import TimeShare
import WidgetKit

struct PomodoroLiveActivity: Widget {
    var body: some WidgetConfiguration {
        ActivityConfiguration(
            for: AlarmAttributes<PomodoroMetadata>.self
        ) { context in
            PomodoroLockScreenView(attributes: context.attributes, state: context.state)
        } dynamicIsland: { context in
            DynamicIsland {
                DynamicIslandExpandedRegion(.leading) {
                    let title: LocalizedStringResource? = context.attributes.presentation.countdown?.title
                    Text(title ?? "")
                }
                DynamicIslandExpandedRegion(.trailing) {
                    Image(systemName: "timer.circle")
                }
                DynamicIslandExpandedRegion(.bottom) {
                    if case .countdown(let countdown) = context.state.mode {
                        Text(timerInterval: Date.now ... countdown.fireDate, countsDown: true)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    } else {
                        EmptyView()
                    }
                }
            } compactLeading: {
                if case .countdown(let countdown) = context.state.mode {
                    Text(timerInterval: Date.now ... countdown.fireDate, countsDown: true)
                        .frame(maxWidth: 44, alignment: .leading)
                } else {
                    EmptyView()
                }
            } compactTrailing: {
                if case.countdown(let countdown) = context.state.mode {
                    ProgressView(
                        timerInterval: Date.now ... countdown.fireDate,
                        countsDown: true,
                        label: { EmptyView() },
                        currentValueLabel: { EmptyView() }
                    )
                    .progressViewStyle(.circular)
                    .foregroundStyle(context.attributes.tintColor)
                    .tint(context.attributes.tintColor)
                }
            } minimal: {
                if case.countdown(let countdown) = context.state.mode {
                    ProgressView(
                        timerInterval: Date.now ... countdown.fireDate,
                        countsDown: true,
                        label: { EmptyView() },
                        currentValueLabel: { EmptyView() }
                    )
                    .progressViewStyle(.circular)
                    .foregroundStyle(context.attributes.tintColor)
                    .tint(context.attributes.tintColor)
                }
            }
            .keylineTint(context.attributes.tintColor)
        }
        // Also show the Live Activity in the Smart Stack on a paired Apple Watch.
        .supplementalActivityFamilies([.small])
    }
}
