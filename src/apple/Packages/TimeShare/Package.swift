// swift-tools-version: 6.4.2

// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import PackageDescription

let package = Package(
    name: "TimeShare",
    platforms: [.iOS(.v27), .watchOS(.v27)],
    products: [
        .library(name: "TimeShare", targets: ["TimeShare"])
    ],
    dependencies: [
        .package(
            url: "https://github.com/SimplyDanny/SwiftLintPlugins",
            exact: "0.65.1"
        )
    ],
    targets: [
        .target(
            name: "TimeShare",
            plugins: [
                .plugin(name: "SwiftLintBuildToolPlugin", package: "SwiftLintPlugins")
            ]
        ),
        .testTarget(
            name: "TimeShareTests",
            dependencies: ["TimeShare"],
            plugins: [
                .plugin(name: "SwiftLintBuildToolPlugin", package: "SwiftLintPlugins")
            ]
        )
    ]
)
