// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import AppIntents
import FirebaseAnalytics
import SwiftData
import SwiftUI
import TimeShare

struct MainView: View {
    @Environment(PomodoroTimer.self) private var timer
    @Environment(AppNavigator.self) private var navigator
    @Environment(\.openURL) private var openURL

    @State private var showingSettings = false
    @State private var showingAnalyticsPrompt = false
    @State private var showingCrashReportingPrompt = false
    @State private var showingAlarmsDeniedAlert = false
    @AppStorage(AnalyticsConsent.defaultsKey) private var analyticsEnabled = false
    @AppStorage(AnalyticsConsent.promptedKey) private var analyticsPrompted = false
    @AppStorage(CrashReportingConsent.defaultsKey) private var crashReportingEnabled = false
    @AppStorage(CrashReportingConsent.promptedKey) private var crashReportingPrompted = false

    private var isRunning: Bool { timer.running != nil }

    var body: some View {
        @Bindable var navigator = navigator

        NavigationStack(path: $navigator.path) {
            content
                .toolbar {
                    ToolbarItem(placement: .topBarLeading) {
                        NavigationLink(value: AppNavigator.Route.history) {
                            Image(systemName: "clock.arrow.circlepath")
                        }
                        .accessibilityLabel(Text("history_title"))
                    }
                    ToolbarItem(placement: .topBarTrailing) {
                        Button {
                            showingSettings = true
                        } label: {
                            Image(systemName: "gearshape")
                        }
                        .accessibilityLabel(Text("settings_title"))
                    }
                }
                .navigationDestination(for: AppNavigator.Route.self) { route in
                    switch route {
                    case .history:
                        PomodoroHistoryView()
                    }
                }
                .sheet(isPresented: $showingSettings) {
                    SettingsView()
                }
                .sheet(isPresented: $showingAnalyticsPrompt, onDismiss: presentPendingPrompt) {
                    AnalyticsPromptView { optIn in
                        answerAnalyticsPrompt(optIn: optIn)
                    }
                }
                .sheet(isPresented: $showingCrashReportingPrompt) {
                    CrashReportingPromptView { optIn in
                        answerCrashReportingPrompt(optIn: optIn)
                    }
                }
                .alert("alarms_denied_title", isPresented: $showingAlarmsDeniedAlert) {
                    Button("open_settings") {
                        if let url = URL(string: UIApplication.openSettingsURLString) {
                            openURL(url)
                        }
                    }
                    Button("cancel", role: .cancel) {}
                } message: {
                    Text("alarms_denied_message")
                }
                .onAppear(perform: presentPendingPrompt)
                // The choice can change here, in the in-app settings, or in the
                // Settings app while this app is in the background.
                .onChange(of: analyticsEnabled) { _, enabled in
                    AnalyticsConsent.setEnabled(enabled)
                }
                .onChange(of: crashReportingEnabled) { _, enabled in
                    CrashReportingConsent.setEnabled(enabled)
                }
        }
    }

    /// Shows the first-launch prompts one at a time: analytics first, then
    /// crash reporting. Each is skipped once it has been answered.
    private func presentPendingPrompt() {
        if AnalyticsConsent.needsPrompt() {
            showingAnalyticsPrompt = true
        } else if CrashReportingConsent.needsPrompt() {
            showingCrashReportingPrompt = true
        }
    }

    private func answerAnalyticsPrompt(optIn: Bool) {
        analyticsPrompted = true
        analyticsEnabled = optIn
    }

    private func answerCrashReportingPrompt(optIn: Bool) {
        crashReportingPrompted = true
        crashReportingEnabled = optIn
    }

    private var content: some View {
        VStack(spacing: 48) {
            TimelineView(.animation(paused: !isRunning)) { context in
                PomodoroGauge(
                    remaining: remainingTime(at: context.date),
                    duration: timer.running?.duration ?? Pomodoro.defaultDuration
                )
            }

            Button {
                startPomodoro()
            } label: {
                Text("start_pomodoro")
                    .font(.headline)
            }
            .buttonStyle(.borderedProminent)
            .controlSize(.large)
            .tint(.green)
            .disabled(isRunning)
        }
        .padding(32)
        .analyticsScreen(name: "Main", class: "MainView")
        .task {
            // Catch up on what happened while the app was not running.
            timer.sync(now: .now)

            // An update can be older than the Pomodoro just started, so it
            // only signals that the current alarms should be read.
            for await _ in AlarmManager.shared.alarmUpdates {
                timer.sync(now: .now)
            }
        }
    }

    private func remainingTime(at date: Date) -> TimeInterval {
        guard let running = timer.running else {
            return Pomodoro.defaultDuration
        }

        return min(max(running.scheduledEndTime.timeIntervalSince(date), 0), running.duration)
    }

    private func startPomodoro() {
        Task {
            do {
                try await timer.start()
                // Teaches the system that this is something to offer; the
                // intents it runs itself are donated for us.
                _ = try? await IntentDonationManager.shared.donate(intent: StartPomodoroIntent())
            } catch PomodoroTimer.StartError.alarmsDenied {
                showingAlarmsDeniedAlert = true
            } catch {
                print("Error starting the Pomodoro: \(error)")
            }
        }
    }
}

/// The stage of a Pomodoro, based on how much of its time has elapsed.
private enum PomodoroPhase {
    case focus
    case warning
    case urgent

    init(elapsedFraction: Double) {
        switch elapsedFraction {
        case ..<0.80:
            self = .focus
        case ..<0.96:
            self = .warning
        default:
            self = .urgent
        }
    }

    var color: Color {
        switch self {
        case .focus:
            .green
        case .warning:
            .yellow
        case .urgent:
            .red
        }
    }
}

/// A circular gauge that drains as time runs out, with the remaining time in
/// its center.
private struct PomodoroGauge: View {
    let remaining: TimeInterval
    let duration: TimeInterval

    private let lineWidth: CGFloat = 20

    private var remainingFraction: Double {
        remaining / duration
    }

    private var phase: PomodoroPhase {
        PomodoroPhase(elapsedFraction: 1 - remainingFraction)
    }

    /// Rounded up so that 0:00 only shows once the time is actually gone.
    private var remainingDuration: Duration {
        .seconds(Int(remaining.rounded(.up)))
    }

    var body: some View {
        ZStack {
            Circle()
                .stroke(phase.color.opacity(0.2), lineWidth: lineWidth)

            // The arc runs clockwise from 12 o'clock, so its end retracts
            // counter-clockwise and the last of it is on the right side.
            Circle()
                .trim(from: 0, to: remainingFraction)
                .stroke(phase.color, style: StrokeStyle(lineWidth: lineWidth, lineCap: .round))
                .rotationEffect(.degrees(-90))

            Text(remainingDuration.formatted(.time(pattern: .minuteSecond)))
                .font(.system(size: 72, weight: .semibold, design: .rounded))
                .monospacedDigit()
                .minimumScaleFactor(0.5)
                .lineLimit(1)
                .padding(lineWidth * 2)
                .contentTransition(.numericText(countsDown: true))
                .animation(.default, value: remainingDuration)
                .foregroundStyle(phase.color)
        }
        .animation(.easeInOut(duration: 1), value: phase)
        .aspectRatio(1, contentMode: .fit)
        .frame(maxWidth: 300)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text("pomodoro_time_remaining"))
        .accessibilityValue(
            remainingDuration.formatted(.units(allowed: [.minutes, .seconds], width: .wide))
        )
    }
}

#Preview {
    // swiftlint:disable:next force_try
    let container = try! ModelContainer.pomodoros(inMemory: true)
    MainView()
        .environment(PomodoroTimer(container: container))
        .environment(AppNavigator())
        .modelContainer(container)
}
