---
status: "proposed"
date: 2026-12-02
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Time watch Pomodoros with local notifications

## Context and Problem Statement

The iOS app times a Pomodoro with an AlarmKit alarm, which also drives the Live
Activity, as described in [Record Pomodoros on iOS with
SwiftData](draft-record-pomodoros-in-swiftdata.md). The watchOS 27 SDK has
neither AlarmKit nor ActivityKit. The watch app must run Pomodoros on its own,
even when the iPhone is not nearby. How does the watch time a Pomodoro and tell
the user that it has ended?

## Decision Drivers

* A Pomodoro must end audibly or with a haptic even if the app is not running.
* The watch cannot depend on the iPhone.
* Reuse the iOS record and its rules where possible.
* Prefer platform frameworks over third-party dependencies.

## Considered Options

* A local notification scheduled when the Pomodoro starts
* A `WKExtendedRuntimeSession`
* Relay the alarm to the iPhone

## Decision Outcome

Chosen option: "A local notification scheduled when the Pomodoro starts",
because it is delivered by the system whether or not the app is running, and it
needs nothing from the iPhone.

* Starting a Pomodoro requests notification authorization, schedules a
  `UNTimeIntervalNotificationTrigger` for `Pomodoro.duration` with the
  Pomodoro's `publicID` as its identifier, and then records it. If the record
  cannot be saved, the notification is removed. As on iOS, a Pomodoro that is not
  recorded never runs.
* Cancelling removes the pending notification and sets `isCancelled`.
* There is no alarm state to ask, so the watch settles open records by the clock
  alone: an open record whose scheduled end has passed finished at its scheduled
  end, and one that is before it is still running. A cancelled record keeps
  `isCancelled`, so it is never taken as finished.
* The record shares the `Pomodoro` model, which moves to the `TimeShare`
  framework so that the iOS app, the widget extension, and the watch app use one
  definition. `PomodoroMetadata` is compiled only where AlarmKit exists.

### Consequences

* Good, because the Pomodoro ends with the app closed and the iPhone away.
* Good, because the schema and `PomodoroStore` are shared and tested once.
* Bad, because a notification is weaker than an alarm: it does not break
  through Focus or silent mode in the way an alarm does.
* Bad, because the watch has no countdown outside the app (no Live Activity or
  complication).
* Bad, because a Pomodoro cancelled by removing the notification outside the app
  is recorded as completed once its scheduled end passes.

### Confirmation

`TimeTests` covers `cancel` and `settleExpired` against an in-memory store. The
watch build runs in CI.

## Pros and Cons of the Options

### A local notification scheduled when the Pomodoro starts

* Good, because the system delivers it with the app suspended or terminated.
* Good, because it needs no iPhone.
* Bad, because it is not an alarm.

### A `WKExtendedRuntimeSession`

* Good, because the app keeps running and can update its own display.
* Bad, because the session types available to a timer are limited and time out,
  and a session cannot be relied on for 25 minutes.

### Relay the alarm to the iPhone

* Good, because the iPhone has AlarmKit.
* Bad, because it fails when the iPhone is not nearby, which the product must
  support.
