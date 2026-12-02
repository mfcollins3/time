// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import SwiftUI

struct SettingsView: View {
    @Environment(\.dismiss) private var dismiss
    @AppStorage(AnalyticsConsent.defaultsKey) private var analyticsEnabled = false
    @AppStorage(CrashReportingConsent.defaultsKey) private var crashReportingEnabled = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Toggle("analytics_toggle_title", isOn: $analyticsEnabled)
                } header: {
                    Text("analytics_section_title")
                } footer: {
                    Text("analytics_explanation")
                }

                Section {
                    Toggle("crash_reporting_toggle_title", isOn: $crashReportingEnabled)
                } header: {
                    Text("crash_reporting_section_title")
                } footer: {
                    Text("crash_reporting_explanation")
                }

                Section {
                    Link("privacy_policy_link", destination: PrivacyPolicy.url)
                }
            }
            .navigationTitle("settings_title")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("done") {
                        dismiss()
                    }
                }
            }
            .analyticsScreen(name: "Settings", class: "SettingsView")
        }
    }
}

#Preview {
    SettingsView()
}
