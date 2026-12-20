<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Architectural Decision Records

| ADR | Status | Description |
|-----|--------|-------------|
| [Build and publish release binaries on native runners for five targets](draft-release-build-targets.md) | proposed | Native GitHub runners per target, glibc (no musl), `.deb`/`.rpm` packages, `naked-time` binary name, reusable build workflow. |
| [Sign and notarize macOS builds with Developer ID](draft-sign-and-notarize-macos-builds.md) | proposed | Developer ID signing, notarized `.tar.gz` plus stapled `.pkg`, App Store Connect API key, signing only on `main` and releases. |
| [Sign Windows builds with Azure Artifact Signing](draft-sign-windows-builds-with-artifact-signing.md) | proposed | Authenticode signing of both Windows executables in a separate x64 job, OIDC sign-in, signing only on `main` and releases. |
| [Distribute Naked Time through a personal Homebrew tap](draft-distribute-via-homebrew-tap.md) | proposed | `mfcollins3/homebrew-tap` formula installing prebuilt binaries, updated automatically from release CI, Apple silicon only on macOS. |
| [Publish product documentation with Astro Starlight on GitHub Pages](draft-publish-docs-with-astro-starlight.md) | proposed | Docs site in `website/` built with Astro Starlight and pnpm, deployed to GitHub Pages at `/time/` by a `docs` workflow that builds on PRs and deploys from `main`. |
| [Record Pomodoros in a local SQLite database](draft-record-pomodoros-in-sqlite.md) | proposed | Bundled SQLite at `~/.naked-time/data.db`, integer key plus UUIDv7 public id, UTC ISO-8601 timestamps, NULL end time for cancelled or killed Pomodoros. |
| [Record Pomodoros on iOS with SwiftData](draft-record-pomodoros-in-swiftdata.md) | proposed | SwiftData model with `persistentModelID` as internal ID, UUIDv7 public id shared with the alarm, outcomes reconciled with AlarmKit on launch. |
| [Use clap for CLI parsing and subcommands](draft-use-clap-for-cli-subcommands.md) | proposed | `clap` derive API, noun-verb commands (`naked-time pomodoro start`), bare invocation prints help. |
| [Localize the CLI with Project Fluent](draft-localize-cli-with-fluent.md) | proposed | Fluent `.ftl` files embedded via `i18n-embed`, compile-time checked `fl!`, runtime-localized clap help, `NAKED_TIME_LANG` and pseudo-locale, `en-US` only initially. |
| [Measure iOS app usage with Firebase Analytics, opt-in only](draft-opt-in-usage-analytics-with-firebase.md) | proposed | `FirebaseAnalyticsCore` without IDFA, collection and ad features off in `Info.plist`, first-launch prompt with privacy policy link, editable in Settings and the Settings app, manual screen views. |
| [Collect crash reports with Firebase Crashlytics, opt-in only](draft-opt-in-crash-reporting-with-crashlytics.md) | proposed | Crashlytics off by default, separate first-launch prompt and own `UserDefaults` key, editable in Settings and the Settings app, dSYMs uploaded from CI. |
| [List Pomodoros in table, CSV, or JSON](draft-list-pomodoros-output-formats.md) | proposed | `pomodoro list`, newest first; localized local-time table by default, stable unlocalized UTC CSV/JSON via `--format`; `--limit` and half-open start-time filters. |
| [Time watch Pomodoros with local notifications](draft-time-watch-pomodoros-with-local-notifications.md) | proposed | watchOS has no AlarmKit, so a watch Pomodoro ends with a local notification; open records are settled by the clock; the model moves to the multiplatform `TimeShare` framework. |
| [Move watch Pomodoros to the iPhone with WatchConnectivity](draft-move-watch-pomodoros-to-iphone-with-watchconnectivity.md) | proposed | Watch store is an outbox deleted after `transferUserInfo` completes, receipt is idempotent by `publicID`, the iPhone's running Pomodoro is mirrored in the application context, Live Activity adds the Smart Stack `.small` family. CloudKit rejected. |
| [Share code between Apple targets through local Swift packages](draft-share-code-through-local-swift-packages.md) | proposed | `TimeShare` becomes a local Swift package in `src/apple/Packages`, integrated through `Tuist/Package.swift` as a dynamic framework, with its own tests run before `tuist generate` in CI. |
| [Expose Pomodoros to Siri and Shortcuts through App Intents that adopt the Clock schemas](draft-expose-pomodoros-through-app-intents.md) | proposed | `.clock.createTimer`/`.cancelTimer`/`.timer` schema intents plus a plain `StartPomodoroIntent` for the standard Pomodoro, a shared `PomodoroTimer` behind an `AlarmScheduling` seam, and a per-Pomodoro `duration` (SwiftData schema V2). |
