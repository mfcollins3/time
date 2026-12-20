// swift-tools-version: 6.4.2

// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import PackageDescription

#if TUIST
import ProjectDescription

let packageSettings = PackageSettings(
    // Keep TimeShare dynamic so the app and the widget extension share one
    // copy. Tuist builds packages as static frameworks by default.
    productTypes: [
        "TimeShare": .framework
    ],
    targetSettings: [
        "TimeShare": [
            "APPLICATION_EXTENSION_API_ONLY": true
        ]
    ]
)
#endif

let package = Package(
    name: "Time",
    defaultLocalization: "en-US",
    platforms: [.iOS(.v27), .watchOS(.v27)],
    dependencies: [
        .package(
            url: "https://github.com/firebase/firebase-ios-sdk.git",
            exact: "13.2.0"
        ),
        .package(path: "../Packages/TimeShare")
    ],
    targets: []
)
