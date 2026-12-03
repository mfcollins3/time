---
status: "proposed"
date: 2026-12-02
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Move watch Pomodoros to the iPhone with WatchConnectivity

## Context and Problem Statement

The watch app runs Pomodoros without the iPhone, as described in [Time watch
Pomodoros with local notifications](draft-time-watch-pomodoros-with-local-notifications.md).
The iPhone's SwiftData store is the history ([Record Pomodoros on iOS with
SwiftData](draft-record-pomodoros-in-swiftdata.md)). The Pomodoros done on the
watch must reach that store whenever the iPhone can be reached, and the watch
should show the Pomodoro that is running on the iPhone. How do the two devices
exchange them?

## Decision Drivers

* A Pomodoro done offline must not be lost, and must not be recorded twice.
* The transfer must work after either app has been terminated.
* The history lives in one place, on the iPhone.
* Prefer platform frameworks, and no account or server.

## Considered Options

* WatchConnectivity: `transferUserInfo` for Pomodoros, application context for
  the running Pomodoro
* SwiftData with CloudKit sync
* WatchConnectivity messages (`sendMessage`)

## Decision Outcome

Chosen option: "WatchConnectivity: `transferUserInfo` for Pomodoros,
application context for the running Pomodoro", because the system queues
transfers across launches and delivers them when the iPhone can be reached, with
no account or server.

```mermaid
sequenceDiagram
    participant W as Watch (outbox)
    participant S as WatchConnectivity
    participant P as iPhone (SwiftData history)
    W->>W: Pomodoro finishes or is cancelled
    W->>S: transferUserInfo(PomodoroTransfer)
    Note over S: queued until the iPhone is reachable
    S->>P: didReceiveUserInfo
    P->>P: insert unless publicID exists
    P->>S: transferUserInfo(acknowledgement)
    S->>W: didReceiveUserInfo
    W->>W: delete the record
```

* **Outbox.** The watch store holds a Pomodoro only until the iPhone has
  acknowledged it, so the watch shows no history. The watch queues a transfer
  for each finished or cancelled record that is not already in
  `outstandingUserInfoTransfers`, on activation, when the app becomes active, and
  when a Pomodoro finishes or is cancelled. A finished transfer only means that
  the transfer was handed over, so it does not delete the record. The iPhone
  sends an acknowledgement (a user info transfer naming the `publicID`) after it
  has saved the Pomodoro, and the watch deletes the record when that arrives. A
  record that is not acknowledged is sent again at the next flush.
* **Idempotent receipt.** The iPhone inserts a received Pomodoro only if no
  record has its `publicID`. An existing record is never overwritten. Sending a
  Pomodoro twice is therefore safe.
* **Running Pomodoro.** The iPhone publishes its running Pomodoro with
  `updateApplicationContext` (an empty context when none), and the watch app
  shows it as "On iPhone". The watch hides it at its scheduled end without
  waiting for the iPhone to say it finished.
* **Smart Stack.** The Live Activity declares
  `supplementalActivityFamilies([.small])`, so it appears in the watch's Smart
  Stack with a compact layout.
* **Independent devices.** A Pomodoro can run on each device at once; nothing
  coordinates them.

### Consequences

* Good, because a Pomodoro done offline reaches the history without user action.
* Good, because a repeated delivery changes nothing.
* Good, because the transfer is independent of both apps running.
* Bad, because `transferUserInfo` gives no delivery time, so the iPhone history
  can lag.
* Bad, because the watch shows no history, and the iPhone does not record which
  device a Pomodoro was done on (that would need a new schema version).
* Bad, because the iPhone's application context is only the latest value, so a
  stale "On iPhone" Pomodoro can show until its scheduled end if the iPhone
  cancels while out of reach.

### Confirmation

`TimeTests` covers `receive` (completed, cancelled, duplicate, and an existing
record), `delete`, and the `PomodoroTransfer` round trip. The end-to-end path is
checked on paired simulators and on devices, with the iPhone in Airplane Mode.

## Pros and Cons of the Options

### WatchConnectivity: `transferUserInfo` and application context

* Good, because the system queues and delivers across launches.
* Good, because it needs no account.
* Bad, because it works only between a paired watch and its iPhone.

### SwiftData with CloudKit sync

* Good, because it syncs without hand-written transfer code.
* Bad, because it needs an iCloud account and container, and a CloudKit schema.
  It cannot keep the `.unique` `publicID` constraint, so duplicates would have to
  be handled anyway.
* Bad, because it changes the privacy story of the app.

### WatchConnectivity messages (`sendMessage`)

* Good, because delivery is immediate.
* Bad, because it works only while both apps are reachable, so an offline
  Pomodoro could be lost.
