---
status: "proposed"
date: 2026-12-02
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# List Pomodoros in table, CSV, or JSON

## Context and Problem Statement

`naked-time pomodoro start` records Pomodoros in SQLite (see [Record Pomodoros
in a local SQLite database](draft-record-pomodoros-in-sqlite.md)), but users
cannot view them. How should `pomodoro list` present them for people and for
scripts, and how can users narrow the results?

## Decision Drivers

* People want a readable table in their own time zone and language.
* Scripts need output that does not change with locale or time zone.
* Cancelled or killed Pomodoros have no end time and must still be listed.
* Stored timestamps are UTC ISO-8601 text that sorts chronologically.

## Decision Outcome

* `naked-time pomodoro list` prints Pomodoros most recent first
  (`ORDER BY start_time DESC, id DESC`), backed by an index on `start_time`
  (migration 2).
* `--format table|csv|json` selects the output; the default is `table`. Other
  commands that print Pomodoros, such as `pomodoro add` and `pomodoro start`,
  take the same option.
* The table is localized (headers and status) and shows local times. CSV and
  JSON are deliberately unlocalized and keep the stored UTC timestamps, with
  the fields `id`, `start_time`, `end_time` (empty or `null` when absent) and
  `status` (`completed` or `incomplete`).
* `--limit N` shows at most the N most recent Pomodoros after filtering.
* `--start-time` (inclusive) and `--end-time` (exclusive) filter on the
  Pomodoro's start time, so incomplete Pomodoros are still found. They accept
  a date, a local date and time, or an RFC 3339 timestamp; a date-only
  `--end-time` includes that whole day.
* `jiff` handles time zones and parsing, `comfy-table` renders the table, and
  `csv` and `serde_json` write the machine formats.
