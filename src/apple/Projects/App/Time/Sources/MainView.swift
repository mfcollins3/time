// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import FirebaseAnalytics
import SwiftData
import SwiftUI
import TimeShare

struct MainView: View {
    @Environment(\.modelContext) private var modelContext
    @Environment(\.openURL) private var openURL

    @State private var alarmID: Alarm.ID?
    @State private var endDate: Date?
    @State private var showingSettings = false
    @State private var showingAnalyticsPrompt = false
    @State private var showingCrashReportingPrompt = false
    @State private var showingAlarmsDeniedAlert = false
    @AppStorage(AnalyticsConsent.defaultsKey) private var analyticsEnabled = false
    @AppStorage(AnalyticsConsent.promptedKey) private var analyticsPrompted = false
    @AppStorage(CrashReportingConsent.defaultsKey) private var crashReportingEnabled = false
    @AppStorage(CrashReportingConsent.promptedKey) private var crashReportingPrompted = false

    private var isRunning: Bool { endDate != nil }

    private var store: PomodoroStore { PomodoroStore(context: modelContext) }

    var body: some View {
        NavigationStack {
            content
                .toolbar {
                    ToolbarItem(placement: .topBarLeading) {
                        NavigationLink {
                            PomodoroHistoryView()
                        } label: {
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
                    duration: Pomodoro.duration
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
            syncWithAlarms()

            // An update can be older than the Pomodoro just started, so it
            // only signals that the current alarms should be read.
            for await _ in AlarmManager.shared.alarmUpdates {
                syncWithAlarms()
            }
        }
    }

    /// Brings the history and the timer up to date with the current alarms.
    private func syncWithAlarms() {
        do {
            let states = Dictionary(
                uniqueKeysWithValues: try AlarmManager.shared.alarms.map { ($0.id, $0.state) }
            )
            let now = Date.now

            if let alarmID, states[alarmID] == .alerting {
                try store.complete(publicID: alarmID, at: now)
            }
            let running = try store.reconcile(activeAlarms: states, now: now)

            if let alarmID {
                // A missing alarm was cancelled or dismissed.
                if states[alarmID] == nil || states[alarmID] == .alerting {
                    resetPomodoro()
                }
            } else if let running {
                // Resume the timer after a relaunch.
                alarmID = running.publicID
                endDate = running.scheduledEndTime
            }
            PhoneConnectivity.shared.publishRunning(running)
        } catch {
            print("Error updating the Pomodoro history: \(error)")
        }
    }

    private func remainingTime(at date: Date) -> TimeInterval {
        guard let endDate else {
            return Pomodoro.duration
        }

        return min(max(endDate.timeIntervalSince(date), 0), Pomodoro.duration)
    }

    private func resetPomodoro() {
        withAnimation {
            alarmID = nil
            endDate = nil
        }
        PhoneConnectivity.shared.publishRunning(nil)
    }

    private func startPomodoro() {
        switch AlarmManager.shared.authorizationState {
        case .authorized:
            Task {
                await performPomodoro()
            }

        case .denied:
            showingAlarmsDeniedAlert = true

        case .notDetermined:
            requestAlarmKitAuthorization()

        @unknown default:
            print("Unknown authorization state.")
        }
    }

    private func requestAlarmKitAuthorization() {
        Task {
            do {
                switch try await AlarmManager.shared.requestAuthorization() {
                case .authorized:
                    await performPomodoro()

                case .denied:
                    showingAlarmsDeniedAlert = true

                case .notDetermined:
                    print("Authorization not determined. Please try again.")

                @unknown default:
                    print("Unknown authorization state.")
                }
            } catch {
                print("Error requesting authorization: \(error)")
            }
        }
    }

    private func performPomodoro() async {
        let countdownDuration = Alarm.CountdownDuration(
            preAlert: Pomodoro.duration,
            postAlert: nil
        )

        let alertPresentation = AlarmPresentation.Alert(
            title: "pomodoro_alert_title"
        )
        let countdownPresentation = AlarmPresentation.Countdown(title: "pomodoro_countdown_title")
        let presentation = AlarmPresentation(
            alert: alertPresentation,
            countdown: countdownPresentation
        )
        let attributes = AlarmAttributes<PomodoroMetadata>(
            presentation: presentation,
            metadata: PomodoroMetadata(),
            tintColor: .green
        )

        let id = UUID.v7()
        let alarmConfiguration = AlarmManager.AlarmConfiguration(
            countdownDuration: countdownDuration,
            attributes: attributes
        )
        // Taken before scheduling, so that the recorded end is never later than
        // the alarm.
        let startTime = Date.now
        do {
            _ = try await AlarmManager.shared.schedule(
                id: id,
                configuration: alarmConfiguration
            )
        } catch {
            print("Error scheduling alarm: \(error)")
            return
        }

        do {
            let pomodoro = try store.start(publicID: id, at: startTime)
            alarmID = id
            endDate = pomodoro.scheduledEndTime
            PhoneConnectivity.shared.publishRunning(pomodoro)
        } catch {
            // Never run a Pomodoro that is not recorded.
            print("Error recording Pomodoro: \(error)")
            modelContext.rollback()
            try? AlarmManager.shared.cancel(id: id)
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
    MainView()
        .modelContainer(for: Pomodoro.self, inMemory: true)
}
