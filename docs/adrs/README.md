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
| [Serve Pomodoros to AI assistants with an MCP server in the CLI](draft-serve-mcp-with-rmcp.md) | proposed | `naked-time mcp stdio` and `mcp http` built on `rmcp`; five annotated tools; keyset-paged list with a versioned serde cursor (not protobuf); loopback by default; delete confirmed by elicitation. |
| [Soft delete Pomodoros](draft-soft-delete-pomodoros.md) | proposed | Nullable `deleted_at` column (migration 3) for CLI and MCP alike; deleted rows hidden from list, get, and update; IDs not reusable until purged by the CLI-only `pomodoro purge`. |
| [Run Pomodoros from an AI assistant with a timer MCP App](draft-pomodoro-timer-mcp-app.md) | proposed | `show_pomodoro_timer` plus app-only `begin_pomodoro` and `finish_pomodoro`; React and Vite view embedded in the binary by `build.rs`; server enforces the 25 minutes; alarm unlocked by the Start click; strings localized by the server. |
| [Package the MCP server as per-target MCP bundles (MCPB)](draft-package-mcp-server-as-mcpb.md) | proposed | One `.mcpb` per release target (manifest 0.3, `binary` server running `naked-time mcp stdio`) built from the signed binary by `scripts/package-mcpb.sh`; bundles unsigned because Azure Artifact Signing cannot drive `mcpb sign`; manifest checked by tests. |
