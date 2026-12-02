// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftUI

/// The Naked Time privacy policy. It opens in the device's web browser.
enum PrivacyPolicy {
    // The string is a valid URL literal, so this cannot fail.
    static let url = URL(string: "https://www.iubenda.com/privacy-policy/70595770")!
}

/// The one-time prompt that asks whether Naked Time may record anonymous
/// product usage with Google Analytics.
struct AnalyticsPromptView: View {
    @Environment(\.dismiss) private var dismiss

    /// Called with the user's choice. The prompt dismisses itself afterwards.
    let onAnswer: (Bool) -> Void

    var body: some View {
        ScrollView {
            VStack(spacing: 24) {
                Text("analytics_prompt_title")
                    .font(.title2.bold())
                    .multilineTextAlignment(.center)

                Text("analytics_prompt_message")
                    .multilineTextAlignment(.leading)

                Link("privacy_policy_link", destination: PrivacyPolicy.url)

                VStack(spacing: 12) {
                    Button {
                        answer(optIn: true)
                    } label: {
                        Text("analytics_prompt_accept")
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.borderedProminent)

                    Button {
                        answer(optIn: false)
                    } label: {
                        Text("analytics_prompt_decline")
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
        .analyticsScreen(name: "AnalyticsPrompt", class: "AnalyticsPromptView")
    }

    private func answer(optIn: Bool) {
        onAnswer(optIn)
        dismiss()
    }
}

#Preview {
    AnalyticsPromptView { _ in }
}
