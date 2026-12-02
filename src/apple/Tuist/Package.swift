// swift-tools-version: 6.4.2

// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import PackageDescription

let package = Package(
    name: "Time",
    defaultLocalization: "en-US",
    platforms: [.iOS(.v27)],
    dependencies: [
        .package(
            url: "https://github.com/firebase/firebase-ios-sdk.git",
            exact: "13.2.0"
        )
    ],
    targets: []
)
