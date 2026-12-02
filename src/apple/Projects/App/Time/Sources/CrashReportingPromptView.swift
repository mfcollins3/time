// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftUI

/// The one-time prompt that asks whether Naked Time may send crash reports to
/// Firebase Crashlytics.
struct CrashReportingPromptView: View {
    @Environment(\.dismiss) private var dismiss

    /// Called with the user's choice. The prompt dismisses itself afterwards.
    let onAnswer: (Bool) -> Void

    var body: some View {
        ScrollView {
            VStack(spacing: 24) {
                Text("crash_reporting_prompt_title")
                    .font(.title2.bold())
                    .multilineTextAlignment(.center)

                Text("crash_reporting_prompt_message")
                    .multilineTextAlignment(.leading)

                Link("privacy_policy_link", destination: PrivacyPolicy.url)

                VStack(spacing: 12) {
                    Button {
                        answer(optIn: true)
                    } label: {
                        Text("crash_reporting_prompt_accept")
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.borderedProminent)

                    Button {
                        answer(optIn: false)
                    } label: {
                        Text("crash_reporting_prompt_decline")
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.bordered)
                }
                .controlSize(.large)
            }
            .padding(32)
        }
        .presentationDetents([.medium, .large])
        .interactiveDismissDisabled()
        .analyticsScreen(name: "CrashReportingPrompt", class: "CrashReportingPromptView")
    }

    private func answer(optIn: Bool) {
        onAnswer(optIn)
        dismiss()
    }
}

#Preview {
    CrashReportingPromptView { _ in }
}
