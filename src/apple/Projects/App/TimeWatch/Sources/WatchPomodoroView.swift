// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftUI
import TimeShare

struct WatchPomodoroView: View {
    let timer: WatchPomodoroTimer
    let sync: WatchSync

    @Environment(\.isLuminanceReduced) private var isLuminanceReduced

    var body: some View {
        ScrollView {
            VStack(spacing: 12) {
                TimelineView(.periodic(from: .now, by: isLuminanceReduced ? 60 : 1)) { context in
                    WatchGauge(
                        remaining: remaining(of: timer.running, at: context.date),
                        duration: timer.running?.duration ?? Pomodoro.defaultDuration,
                        showsSeconds: !isLuminanceReduced
                    )
                    .onChange(of: context.date) { _, date in
                        // Notice the end of the Pomodoro even if the
                        // notification was not shown.
                        if let end = timer.running?.scheduledEndTime, date >= end {
                            timer.refresh(now: date)
                        }
                    }
                }

                if timer.running == nil {
                    Button("start_pomodoro") {
                        Task { await timer.start() }
                    }
                    .tint(.green)
                } else {
                    Button("cancel_pomodoro", role: .cancel) {
                        timer.cancel()
                    }
                }

                phoneSection
            }
        }
        .task { timer.refresh() }
    }

    /// The Pomodoro running on the iPhone. It hides itself at its scheduled
    /// end, even if the iPhone has not said that it finished.
    @ViewBuilder private var phoneSection: some View {
        if let phone = sync.phoneRunning {
            TimelineView(.periodic(from: .now, by: isLuminanceReduced ? 60 : 1)) { context in
                if phone.scheduledEndTime > context.date && !phone.isCancelled {
                    VStack(spacing: 2) {
                        Text("on_iphone")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                        Text(timerInterval: context.date ... phone.scheduledEndTime, countsDown: true)
                            .monospacedDigit()
                            .font(.headline)
                    }
                    .accessibilityElement(children: .combine)
                }
            }
        }
    }

    private func remaining(of running: PomodoroTransfer?, at date: Date) -> TimeInterval {
        guard let running else { return Pomodoro.defaultDuration }

        return min(max(running.scheduledEndTime.timeIntervalSince(date), 0), running.duration)
    }
}

/// A circular gauge that drains as time runs out, with the remaining time in
/// its center. Colors follow the iPhone app.
private struct WatchGauge: View {
    let remaining: TimeInterval
    let duration: TimeInterval
    let showsSeconds: Bool

    private let lineWidth: CGFloat = 10

    private var remainingFraction: Double { remaining / duration }

    private var color: Color {
        switch 1 - remainingFraction {
        case ..<0.80: .green
        case ..<0.96: .yellow
        default: .red
        }
    }

    /// Rounded up so that 0:00 only shows once the time is actually gone.
    private var remainingDuration: Duration {
        .seconds(Int(remaining.rounded(.up)))
    }

    var body: some View {
        ZStack {
            Circle()
                .stroke(color.opacity(0.2), lineWidth: lineWidth)
            Circle()
                .trim(from: 0, to: remainingFraction)
                .stroke(color, style: StrokeStyle(lineWidth: lineWidth, lineCap: .round))
                .rotationEffect(.degrees(-90))
            Text(
                showsSeconds
                    ? remainingDuration.formatted(.time(pattern: .minuteSecond))
                    : remainingDuration.formatted(.units(allowed: [.minutes], width: .narrow))
            )
            .font(.system(size: 34, weight: .semibold, design: .rounded))
            .monospacedDigit()
            .minimumScaleFactor(0.5)
            .lineLimit(1)
            .padding(lineWidth * 1.5)
            .foregroundStyle(color)
        }
        .aspectRatio(1, contentMode: .fit)
        .frame(maxWidth: 140)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text("pomodoro_time_remaining"))
        .accessibilityValue(
            remainingDuration.formatted(.units(allowed: [.minutes, .seconds], width: .wide))
        )
    }
}
