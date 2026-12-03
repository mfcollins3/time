---
status: "proposed"
date: 2026-11-29
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Record Pomodoros on iOS with SwiftData

## Context and Problem Statement

The iOS app runs a Pomodoro with AlarmKit but keeps no history. It should record
the same information as the CLI, described in [Record Pomodoros in a local SQLite
database](draft-record-pomodoros-in-sqlite.md), which this ADR extends to iOS.
The alarm can fire while the app is suspended or terminated, so the app cannot
always see a Pomodoro finish. How are Pomodoros stored, and how is each one's
outcome determined?

## Decision Drivers

* Completed and cancelled Pomodoros must be told apart.
* A Pomodoro must be recorded when it starts, not when it ends.
* Each Pomodoro needs a stable public identifier.
* The schema will change over time.
* Prefer platform frameworks over third-party dependencies.

## Considered Options

* SwiftData
* SQLite with the CLI's schema (directly or through GRDB)

## Decision Outcome

Chosen option: "SwiftData", because it is built into the platform, integrates
with SwiftUI, and supports versioned migrations.

* The `Pomodoro` model has `publicID`, `startTime`, `endTime`, and
  `isCancelled`.
* The internal ID is SwiftData's `persistentModelID`. SwiftData has no
  auto-incrementing attribute, so the CLI's incrementing integer is not
  reproduced.
* `publicID` is a UUIDv7 that is also the AlarmKit alarm ID.
* The model is part of `PomodoroSchemaV1`, with a `SchemaMigrationPlan` for
  later versions.
* The store is the app's default store. The widget extension cannot read it.
* The model, `PomodoroStore`, and the container live in the multiplatform
  `TimeShare` framework, which the iOS app, the widget extension, and the watch
  app use. Only the AlarmKit reconciliation stays in the iOS app. See [Time watch
  Pomodoros with local notifications](draft-time-watch-pomodoros-with-local-notifications.md)
  and [Move watch Pomodoros to the iPhone with
  WatchConnectivity](draft-move-watch-pomodoros-to-iphone-with-watchconnectivity.md),
  which extend this ADR to watchOS.
* The record is inserted when the alarm is scheduled. If it cannot be saved, the
  alarm is cancelled. If the store cannot be opened, the app stops.

On launch and on every alarm update, each open record (no `endTime`, not
cancelled) is reconciled with the current alarms:

| Alarm | Time | Result |
|-------|------|--------|
| Alerting | any | `endTime` is the scheduled end |
| Gone | at or after the scheduled end | `endTime` is the scheduled end |
| Gone | before the scheduled end | `isCancelled` is set; `endTime` stays `nil` |
| Counting down or paused | any | Left open; the app resumes its timer |

A Pomodoro seen to alert while the app is tracking it gets the time it was seen,
capped at the scheduled end. The scheduled end is the start time plus the
Pomodoro duration.

`isCancelled` is needed because a `nil` `endTime` alone cannot stop a later
reconciliation from treating a cancelled Pomodoro as finished.

### Consequences

* Good, because history survives the app being terminated.
* Good, because the record and its alarm share one identifier.
* Bad, because `persistentModelID` is opaque and unordered. Records are ordered
  by `startTime`.
* Bad, because the iOS and CLI schemas differ.
* Bad, because a Pomodoro cancelled outside the app, and first noticed after its
  scheduled end, is recorded as completed.
* Bad, because the scheduled end assumes a fixed duration and no pauses. Adding
  pause or variable durations needs a new schema version.

### Confirmation

`TimeTests` covers recording, completion, and each reconciliation rule against an
in-memory store, and runs in CI.

## Pros and Cons of the Options

### SwiftData

* Good, because it needs no dependency.
* Good, because SwiftUI views can query it directly.
* Bad, because it has no auto-incrementing ID.

### SQLite with the CLI's schema

* Good, because the CLI and iOS would share one schema, with an integer ID.
* Bad, because it needs hand-written SQL or a third-party library.
* Bad, because SwiftUI integration would have to be built.
