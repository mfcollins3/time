---
title: Installation
description: Install Naked Time on macOS, Linux, or Windows.
sidebar:
  order: 2
---

## Homebrew (macOS and Linux)

On macOS (Apple silicon) and Linux (x64, ARM64), install with
[Homebrew](https://brew.sh):

```sh
brew install mfcollins3/tap/naked-time
```

On Linux, Naked Time also needs the ALSA library (`libasound2`) from your
system package manager.

## Download a release

Download the package for your platform from the
[releases page](https://github.com/mfcollins3/time/releases). Each file has a
matching `.sha256` checksum.

### Windows (x64, ARM64)

Download and extract the `.zip` archive.

### macOS (Apple silicon)

Open the signed and notarized `.pkg` installer, which installs `naked-time`
into `/usr/local/bin`. You can also extract the `.tar.gz` archive, which
contains the same signed and notarized binary. The first launch of the
extracted binary requires an internet connection so that macOS can verify the
notarization.

To uninstall the package, run:

```sh
sudo rm /usr/local/bin/naked-time && sudo pkgutil --forget software.naked.naked-time
```

### Linux (x64, ARM64)

Install the `.deb`:

```sh
sudo apt install ./naked-time-*.deb
```

or the `.rpm`:

```sh
sudo dnf install ./naked-time-*.rpm
```

Both packages also install the ALSA audio library. You can also extract the
`.tar.gz` archive, which requires `libasound2` (ALSA).

## Claude Desktop

To let Claude Desktop work with your Pomodoros, download the `.mcpb` bundle for
your platform from the releases page and open it. See [Use Naked Time with an
AI assistant](/time/guides/mcp-server/#install-in-claude-desktop).

## Run Naked Time

Start a Pomodoro with:

```sh
naked-time pomodoro start
```

A Pomodoro lasts 25 minutes. To choose a different length, give `--duration`
(or `-d`) a whole number of minutes from 1 to 1440 (24 hours):

```sh
naked-time pomodoro start --duration 50
```

A progress bar and a countdown show the time remaining. The bar drains as the
Pomodoro runs, and it is green until 20% of the time is left, then yellow, then
red for the last 4%. An alarm sounds when the time is up. To end a Pomodoro
early, press CTRL+C and answer `y`. The bar pauses while it asks, but the time
keeps counting. The bar and the question are written to standard error, so they
stay in the terminal if you redirect standard output.

When the Pomodoro ends, it is printed to standard output, with the status
`completed` if the time ran out or `incomplete` if you ended it early.
`--format` accepts `table` (the default), `csv`, or `json`, as it does for
`pomodoro list`, so you can pipe the result to another program. For example,
with [jq](https://jqlang.org), to print the ID of the Pomodoro:

```sh
naked-time pomodoro start --format json | jq -r '.[0].id'
```

In a pipeline, CTRL+C also reaches the other programs and normally stops them,
so they receive nothing if you end the Pomodoro early (it is still recorded). To
keep them running, ignore the signal for them in macOS and Linux shells:

```sh
naked-time pomodoro start --format json | (trap '' INT; jq -r '.[0].id')
```

List the Pomodoros you have recorded, most recent first:

```sh
naked-time pomodoro list
naked-time pomodoro list --format json --limit 10
naked-time pomodoro list --start-time 2026-12-01 --end-time 2026-12-07
```

The table shows local times. `--format` accepts `table` (the default), `csv`, or
`json`; CSV and JSON use UTC timestamps. `--start-time` and `--end-time` filter
on when a Pomodoro started and accept a date (`2026-12-01`), a local date and
time (`2026-12-01T09:30`), or an RFC 3339 timestamp. A date-only `--end-time`
includes that whole day.

Delete a recorded Pomodoro by its ID (a UUID, shown in the `ID` column of
`pomodoro list`):

```sh
naked-time pomodoro delete 0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b
```

The Pomodoro is deleted immediately, without a confirmation prompt, and no longer
appears in `pomodoro list`. Its record is kept in the database rather than erased,
and its ID cannot be used again. Deleting an ID that does not exist is not an
error.

To see the Pomodoros you have deleted, add `--deleted` to `pomodoro list`:

```sh
naked-time pomodoro list --deleted
```

This lists only deleted Pomodoros, newest first, and adds a `Deleted` column with
when each was deleted (`deleted_at` in CSV and JSON output, in UTC). It works with
`--format`, `--limit`, `--start-time`, and `--end-time`.

To undo a deletion, pass the ID of a deleted Pomodoro to `pomodoro restore`:

```sh
naked-time pomodoro restore 0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b
```

The Pomodoro appears in `pomodoro list` again. Restoring an ID that does not
exist, or that is not deleted, is an error.

To permanently remove deleted Pomodoros from your database, use
`pomodoro purge`:

```sh
naked-time pomodoro purge
```

With no arguments, this removes every deleted Pomodoro. To remove only some,
pass their IDs, or use `--before` to remove the Pomodoros that were deleted
before a time (a date, a local date and time, or an RFC 3339 timestamp):

```sh
naked-time pomodoro purge 0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b
naked-time pomodoro purge --before 2026-11-01
```

`--before` cannot be combined with IDs. Purging prints how many Pomodoros it
removed. Only deleted Pomodoros are ever purged: a Pomodoro that is not deleted,
or an ID that does not exist, is skipped. There is no confirmation prompt, and
purging cannot be undone, so a purged Pomodoro can no longer be restored. Its ID
can be used again. The MCP server cannot purge.

To change when a recorded Pomodoro started or ended, pass its ID (shown in the
`ID` column of `pomodoro list`) and at least one of `--start-time` or
`--end-time`:

```bash
naked-time pomodoro update 0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b --end-time 2026-12-01T09:25
```

Times must include a time of day, either as a local date and time or as an RFC
3339 timestamp; a date alone is not accepted. An end time cannot be removed, the
start time must be earlier than the end time, and an unknown ID is an error.

To record a completed Pomodoro that you did some other way, give its
`--start-time` and `--end-time` (both are required):

```bash
naked-time pomodoro add --start-time 2026-12-01T09:00 --end-time 2026-12-01T09:25
```

Times must include a time of day, either as a local date and time or as an RFC
3339 timestamp; a date alone is not accepted, and the start time must be earlier
than the end time. A new UUIDv7 ID is generated for the Pomodoro unless you
supply one with `--id`; it is an error to reuse the ID of a recorded Pomodoro.
The recorded Pomodoro is shown as a table, or as CSV or JSON with
`--format csv` or `--format json`.

Run `naked-time --help` to see all available commands.
