---
status: "proposed"
date: 2026-12-20
decision-makers: Michael Collins
---

# Expose Pomodoros to Siri and Shortcuts through App Intents that adopt the Clock schemas

## Context and Problem Statement

Starting a Pomodoro on the iPhone could only be done with the Start button.
The code that schedules the AlarmKit alarm, records the Pomodoro, and tells
the watch lived in private methods of `MainView`, so Siri, Shortcuts,
Spotlight, and the Action button could not reach it and it could not be unit
tested. How should the iPhone app expose starting and cancelling a Pomodoro,
and what does that require of the Pomodoro model?

## Decision Drivers

* Siri should understand both "start a Pomodoro in Naked Time" and "start a 10
  minute timer in Naked Time", and "cancel it" while one runs.
* An intent must do exactly what the Start button does, through one code path.
* The logic must be unit testable without scheduling real alarms.
* A Pomodoro that is started for a requested length must end when it was asked
  to, on the iPhone, the watch mirror, and in the history.

## Considered Options

* App Intents that adopt the Clock domain schemas, plus a plain intent for the
  standard Pomodoro.
* A single plain App Intent with an App Shortcut and no schema.
* A single schema intent with a fixed duration.

## Decision Outcome

Chosen option: "App Intents that adopt the Clock domain schemas, plus a plain
intent for the standard Pomodoro", because Clock is a primary Siri domain, so
Siri routes timer requests to the schema intents with no extra work, while the
plain intent keeps "start a Pomodoro" at the standard length.

* `CreatePomodoroTimerIntent` adopts `.clock.createTimer` and
  `CancelPomodoroIntent` adopts `.clock.cancelTimer`. `PomodoroEntity` adopts
  `.clock.timer` as a snapshot of a `Pomodoro`, because a SwiftData model
  cannot be an `AppEntity`. Its query is an `EntityStringQuery` that finds the
  running Pomodoro, which the schema requires of an entity without Spotlight
  indexing.
* The schema makes `duration` required and does not allow a default, so Siri
  asks "for how long?" when a timer is requested with no length.
  `StartPomodoroIntent` has no parameters, always starts the standard
  Pomodoro, and backs the App Shortcut phrases.
* `PomodoroTimer`, an `@Observable` main-actor class, owns starting,
  cancelling, and reconciling a Pomodoro with its alarm. It reaches AlarmKit
  through the `AlarmScheduling` protocol so that tests use a fake. The app, the
  intents, and the main screen share one instance, registered with
  `AppDependencyManager` in `TimeApp.init`.
* Each Pomodoro stores its `duration` (SwiftData schema V2). A custom
  migration stage sets it to the standard duration for existing records.
  `PomodoroTransfer` carries the duration to the iPhone and back, and a
  transfer without one (an older watch) uses the standard duration.
* The alarm carries the entity identifier, so "cancel it" can target the alarm
  while it counts down or alerts.

### Consequences

* Good, because Siri, Shortcuts, Spotlight, and the Action button start and
  cancel Pomodoros exactly as the button does.
* Good, because the start and cancel logic is unit tested.
* Good, because Pomodoros of any length end on time everywhere.
* Bad, because there are two start intents, and "start a timer" with no length
  makes Siri ask for one.
* Bad, because the history can now hold Pomodoros of different lengths, which
  the history and the manual add and edit forms do not yet show or edit.

### Confirmation

Unit tests cover the store, the transfer, the V1 to V2 migration, and
`PomodoroTimer` with a fake scheduler. `xcrun sirimetadataanalyzer` reports no
findings on the built app. Siri phrasing is checked by hand on a device.

## Pros and Cons of the Options

### App Intents that adopt the Clock domain schemas, plus a plain intent

* Good, because Siri understands timer language without per-phrase work.
* Good, because the plain intent gives "start a Pomodoro" a length.
* Bad, because the schema fixes the parameter names and types.

### A single plain App Intent with an App Shortcut and no schema

* Good, because it is the smallest change.
* Bad, because Siri matches only the App Shortcut phrases, so "start a 10
  minute timer in Naked Time" is not understood.

### A single schema intent with a fixed duration

* Bad, because the schema's required `duration` would be ignored, which would
  surprise someone who asks for a 10 minute timer.

## More Information

* Extends [Record Pomodoros on iOS with SwiftData](draft-record-pomodoros-in-swiftdata.md)
  with the stored duration, and
  [Move watch Pomodoros to the iPhone with WatchConnectivity](draft-move-watch-pomodoros-to-iphone-with-watchconnectivity.md)
  with the duration in the transfer.
* The watch still starts only standard Pomodoros. watchOS has no AlarmKit and
  the Clock schemas are unavailable there.
