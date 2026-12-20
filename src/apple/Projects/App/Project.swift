// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import ProjectDescription

/// Build number (`CURRENT_PROJECT_VERSION`). CI sets `TUIST_BUILD_NUMBER`;
/// local builds default to 1.
let buildNumber = Environment.buildNumber.getString(default: "1")

let project = Project(
    name: "Time",
    organizationName: "Naked Software, LLC",
    packages: [
        .package(
            url: "https://github.com/SimplyDanny/SwiftLintPlugins",
            exact: "0.65.1"
        )
    ],
    settings: .settings(
        base: SettingsDictionary()
            .merging([
                "ASSETCATALOG_COMPILER_GENERATE_SWIFT_ASSET_SYMBOL_EXTENSIONS": true,
                "ENABLE_USER_SCRIPT_SANDBOXING": true,
                "STRING_CATALOG_GENERATE_SYMBOLS": true
            ]) { _, new in new },
        configurations: [
            .debug(name: .debug),
            .release(name: .release)
        ]
    ),
    targets: [
        .target(
            name: "Time",
            destinations: [
                .iPad,
                .iPhone
            ],
            product: .app,
            bundleId: "software.naked.time",
            deploymentTargets: .iOS("27.0"),
            infoPlist: .extendingDefault(with: [
                "CFBundleIconName": "AppIcon",
                "CFBundleShortVersionString": "$(MARKETING_VERSION)",
                "CFBundleVersion": "$(CURRENT_PROJECT_VERSION)",
                // Analytics is opt-in: collection stays off until the user turns
                // it on (see `AnalyticsConsent`), and is never used for ads.
                "FIREBASE_ANALYTICS_COLLECTION_ENABLED": false,
                // Crash reporting is opt-in too: Crashlytics stays off until
                // the user turns it on (see `CrashReportingConsent`).
                "FirebaseCrashlyticsCollectionEnabled": false,
                "FirebaseAutomaticScreenReportingEnabled": false,
                "GOOGLE_ANALYTICS_DEFAULT_ALLOW_AD_PERSONALIZATION_SIGNALS": false,
                "GOOGLE_ANALYTICS_DEFAULT_ALLOW_AD_STORAGE": false,
                "GOOGLE_ANALYTICS_REGISTRATION_WITH_AD_NETWORK_ENABLED": false,
                "ITSAppUsesNonExemptEncryption": false,
                "NSAlarmKitUsageDescription": "Alarms are used to time Pomodoros or breaks and alert you when they are complete.",
                "NSSupportsLiveActivities": true,
                "UILaunchScreen": [:]
            ]),
            sources: [
                "Time/Sources/**"
            ],
            resources: [
                "Time/Resources/**"
            ],
            dependencies: [
                .external(name: "FirebaseAnalyticsCore"),
                .external(name: "FirebaseCrashlytics"),
                .package(product: "SwiftLintPlugins", type: .plugin),
                .target(name: "TimeShare"),
                .target(name: "TimeWatch"),
                .target(name: "TimeWidgetExtension")
            ],
            settings: .settings(
                base: SettingsDictionary()
                    .automaticCodeSigning(devTeam: "NZXG7K5N83")
                    .appleGenericVersioningSystem()
                    .currentProjectVersion(buildNumber)
                    .merging([
                        "ASSETCATALOG_COMPILER_APPICON_NAME": "AppIcon",
                        "ASSETCATALOG_COMPILER_GLOBAL_ACCENT_COLOR_NAME": "AccentColor",
                        "ASSETCATALOG_COMPILER_INCLUDE_ALL_APPICON_ASSETS": true,
                        // Crashlytics needs dSYMs to symbolicate crashes, including
                        // crashes in debug builds.
                        "DEBUG_INFORMATION_FORMAT": "dwarf-with-dsym",
                        "MARKETING_VERSION": "0.1.0", // x-release-please-version
                        // Firebase and GoogleUtilities rely on Objective-C categories
                        // (e.g. `NSData+GULGzip`), which are stripped without -ObjC.
                        "OTHER_LDFLAGS": ["$(inherited)", "-ObjC"]
                    ]) { _, new in new },
                configurations: [
                    .debug(name: .debug),
                    .release(name: .release)
                ]
            )
        ),
        .target(
            name: "TimeShare",
            destinations: [
                .appleWatch,
                .iPad,
                .iPhone
            ],
            product: .framework,
            bundleId: "software.naked.time.share",
            deploymentTargets: .multiplatform(iOS: "27.0", watchOS: "27.0"),
            sources: [
                "TimeShare/Sources/**"
            ],
            settings: .settings(
                base: [
                    "APPLICATION_EXTENSION_API_ONLY": true,
                    "ENABLE_MODULE_VERIFIER": true,
                    "MODULE_VERIFIER_SUPPORTED_LANGUAGE_STANDARDS": [
                        "gnu11",
                        "gnu++14"
                    ]
                ],
                configurations: [
                    .debug(name: .debug),
                    .release(name: .release)
                ]
            )
        ),
        .target(
            name: "TimeWatch",
            destinations: [
                .appleWatch
            ],
            product: .app,
            bundleId: "software.naked.time.watchkitapp",
            deploymentTargets: .watchOS("27.0"),
            infoPlist: .extendingDefault(with: [
                "CFBundleDisplayName": "Naked Time",
                "CFBundleIconName": "AppIcon",
                "CFBundleShortVersionString": "$(MARKETING_VERSION)",
                "CFBundleVersion": "$(CURRENT_PROJECT_VERSION)",
                "WKApplication": true,
                "WKCompanionAppBundleIdentifier": "software.naked.time",
                "WKRunsIndependentlyOfCompanionApp": false
            ]),
            sources: [
                "TimeWatch/Sources/**"
            ],
            resources: [
                "TimeWatch/Resources/**"
            ],
            dependencies: [
                .target(name: "TimeShare")
            ],
            settings: .settings(
                base: SettingsDictionary()
                    .automaticCodeSigning(devTeam: "NZXG7K5N83")
                    .appleGenericVersioningSystem()
                    .currentProjectVersion(buildNumber)
                    .merging([
                        "ASSETCATALOG_COMPILER_APPICON_NAME": "AppIcon",
                        "MARKETING_VERSION": "0.1.0", // x-release-please-version
                    ]) { _, new in new },
                configurations: [
                    .debug(name: .debug),
                    .release(name: .release)
                ]
            )
        ),
        .target(
            name: "TimeWidgetExtension",
            destinations: [
                .iPad,
                .iPhone
            ],
            product: .appExtension,
            bundleId: "software.naked.time.widgets",
            deploymentTargets: .iOS("27.0"),
            infoPlist: .extendingDefault(with: [
                "CFBundleDisplayName": "Naked Time",
                "CFBundleShortVersionString": "$(MARKETING_VERSION)",
                "CFBundleVersion": "$(CURRENT_PROJECT_VERSION)",
                "NSExtension": [
                    "NSExtensionPointIdentifier": "com.apple.widgetkit-extension"
                ]
            ]),
            sources: [
                "TimeWidgetExtension/Sources/**"
            ],
            resources: [
                "TimeWidgetExtension/Resources/**"
            ],
            dependencies: [
                .target(name: "TimeShare")
            ],
            settings: .settings(
                base: SettingsDictionary()
                    .automaticCodeSigning(devTeam: "NZXG7K5N83")
                    .appleGenericVersioningSystem()
                    .currentProjectVersion(buildNumber)
                    .merging([
                        "MARKETING_VERSION": "0.1.0", // x-release-please-version
                    ]) { _, new in new },
                configurations: [
                    .debug(name: .debug),
                    .release(name: .release)
                ]
            )
        ),
        .target(
            name: "TimeTests",
            destinations: [
                .iPad,
                .iPhone
            ],
            product: .unitTests,
            bundleId: "software.naked.time.tests",
            deploymentTargets: .iOS("27.0"),
            sources: [
                "TimeTests/Sources/**"
            ],
            dependencies: [
                .target(name: "Time"),
                .target(name: "TimeShare")
            ]
        )
    ]
)
