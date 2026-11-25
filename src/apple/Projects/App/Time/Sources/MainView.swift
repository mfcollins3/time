// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AlarmKit
import SwiftUI
import TimeShare

struct MainView: View {
    @State private var pomodoroRunning = false

    var body: some View {
        Button {
            startPomodoro()
        } label: {
            Text("start_pomodoro")
        }
        .disabled(pomodoroRunning)
        .task {
            for await incomingAlarms in AlarmManager.shared.alarmUpdates {
                print("** UPDATES")
                guard !incomingAlarms.isEmpty else {
                    continue
                }

                if incomingAlarms[0].state == .alerting {
                    await MainActor.run {
                        pomodoroRunning = false
                    }
                }
            }
        }
    }

    private func startPomodoro() {
        switch AlarmManager.shared.authorizationState {
        case .authorized:
            Task {
                await performPomodoro()
            }

        case .denied:
            print("Authorization denied. Please enable notifications in settings.")

        case .notDetermined:
            requestAlarmKitAuthorization()

        @unknown default:
            fatalError()
        }
    }

    private func requestAlarmKitAuthorization() {
        Task {
            do {
                switch try await AlarmManager.shared.requestAuthorization() {
                case .authorized:
                    await performPomodoro()

                case .denied:
                    print("Authorization denied. Please enable notifications in settings.")

                case .notDetermined:
                    print("Authorization not determined. Please try again.")

                @unknown default:
                    fatalError()
                }
            } catch {
                print("Error requesting authorization: \(error)")
            }
        }
    }

    private func performPomodoro() async {
        let countdownDuration = Alarm.CountdownDuration(preAlert: 60.0, postAlert: nil)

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
        do {
            let alarm = try await AlarmManager.shared.schedule(
                id: id,
                configuration: alarmConfiguration
            )
            await MainActor.run {
                pomodoroRunning = true
            }
        } catch {
            print("Error scheduling alarm: \(error)")
        }
    }
}

#Preview {
    MainView()
}
