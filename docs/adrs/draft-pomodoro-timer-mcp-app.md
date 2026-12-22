---
status: "proposed"
date: 2026-12-21
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Run Pomodoros from an AI assistant with a timer MCP App

## Context and Problem Statement

The CLI's MCP server (see [Serve Pomodoros to AI assistants with an MCP server in
the CLI](draft-serve-mcp-with-rmcp.md)) can list, add, change, and delete
Pomodoros, but it cannot *run* one. A user who is talking to an assistant has to
switch to a terminal for `naked-time pomodoro start`. The MCP Apps extension
lets a tool return an interactive view that the host shows inline. How should
Naked Time offer a Pomodoro timer in the assistant, and how should the view be
built and trusted?

This extends the MCP server decision. It adds tools and resources to the server
and does not change the existing five tools.

## Decision Drivers

* The user starts the Pomodoro by clicking a button or by asking the assistant,
  sees a circular countdown, and hears the alarm when it is over, as in the CLI.
* The countdown must stay correct when the host throttles the view's timers.
* The server must keep one source of truth for Pomodoros, whatever the view does.
* Hosts that do not support MCP Apps must still get a working, text-only server.
* No user-facing text may be hard-coded (see [Localize the CLI with Project
  Fluent](draft-localize-cli-with-fluent.md)).
* The view must ship inside the single `naked-time` binary.

## Considered Options

* A React and TypeScript view built with Vite and the ext-apps SDK, compiled by
  `build.rs` and embedded in the binary
* A hand-written HTML and JavaScript view with no build step
* No view: tools only, with the assistant reporting the time

## Decision Outcome

Chosen option: "A React and TypeScript view built with Vite and the ext-apps
SDK", because the SDK implements the host handshake, theming, and view-state
persistence that would otherwise be rewritten by hand, and React keeps the timer
state machine testable.

```mermaid
sequenceDiagram
    participant A as Assistant
    participant H as Host
    participant V as Timer view
    participant S as naked-time mcp
    A->>S: show_pomodoro_timer(start)
    S-->>H: result (start, requested_at_ms) + _meta.ui.resourceUri
    H->>S: resources/read ui://naked-time/pomodoro-timer.html
    S-->>H: HTML with localized strings
    H->>V: render in sandboxed iframe
    H->>V: tool result
    V->>S: begin_pomodoro (fresh request to start, Start click, or start_pomodoro)
    S-->>V: id, duration_seconds
    Note over V: countdown from the clock
    V->>S: finish_pomodoro (time is up)
    S-->>V: completed, or an error if too early
    Note over V: play alarm
```

* Three tools. `show_pomodoro_timer` is read-only and visible to the model; it
  records nothing. `begin_pomodoro` and `finish_pomodoro` are visible to the view
  only (`_meta.ui.visibility: ["app"]`). Every tool keeps a title and
  annotations. `show_pomodoro_timer` still records nothing itself, but it is not
  marked read-only, because it can ask the view to start.
* The assistant can start the countdown in two ways. `show_pomodoro_timer` takes
  `start`, and the view acts on it when it receives the tool result. This works
  in any MCP Apps host. The view also registers a `start_pomodoro` tool with the
  ext-apps SDK, which serves it over the Apps `tools/list` and `tools/call`
  channel and mirrors it into WebMCP (`document.modelContext`). Only hosts that
  offer app tools to the model can use it, so it does not replace `start`.
* A host may replay a tool result, for example in a reopened conversation. The
  server stamps a request to start with `requested_at_ms`, and the view ignores
  one more than 60 seconds old. It also saves the last stamp it acted on in view
  state, where the host supports that.
* The view is a resource at `ui://naked-time/pomodoro-timer.html` with the MIME
  type `text/html;profile=mcp-app`. It is built from `src/cli/app` by `build.rs`
  into one HTML file (React, CSS, and the alarm as a data URL) and embedded with
  `include_str!`. Building the CLI now needs Node.js and pnpm.
* The user can ask for a length. `show_pomodoro_timer` and `begin_pomodoro` take
  an optional `duration_minutes` from 1 to 1440, defaulting to 25, as
  `pomodoro start --duration` does. The view reads the length from the result of
  `show_pomodoro_timer` and passes it to `begin_pomodoro`.
* The server enforces the length. `begin_pomodoro` stores it in
  `planned_seconds`, and `finish_pomodoro` only completes a Pomodoro once that
  long, minus a 5 second allowance for clock differences, has passed since the
  stored start time. A view that is buggy, or a caller that skips the countdown,
  cannot record a Pomodoro that did not happen. A Pomodoro with no stored length
  is held to 25 minutes. Having the view send the length to `finish_pomodoro`
  was rejected because a caller could then claim any length, and keeping it in
  server memory was rejected because it is lost when the server restarts.
* The view counts down from a start time and the clock, not by counting ticks, so
  throttled timers only delay redraws. It saves `{id, startedAt, total}` as view
  state, so reopening the view resumes a running Pomodoro.
* Closing the view abandons the Pomodoro, which stays recorded as incomplete
  (`end_time` is NULL), the same as ending the CLI countdown early.
* The alarm is the same `alarm.mp3` as the CLI's. Browsers only allow audio after
  a user gesture, so the Start click plays the clip muted to unlock it. If the
  alarm is still refused, for example after a resume with no click, the view says
  so and the Pomodoro is still recorded. A countdown that started without a
  click, or was resumed, shows an **Enable sound** button that unlocks the
  audio.
* Localized strings are written into the page by the server when it serves the
  resource, as JSON in a script element (with `<` escaped), using the same
  Fluent messages as the rest of the CLI. The view carries English defaults for
  tests and development only.
* The ring uses fixed green, yellow, and red, switching at 20% and 5% remaining.

### Consequences

* Good, because users can run a Pomodoro without leaving the assistant, and the
  Pomodoro is recorded by the same database layer as every other Pomodoro.
* Good, because a text-only host still gets the existing tools and a text
  description from `show_pomodoro_timer`.
* Good, because the length of a Pomodoro is checked on the server.
* Bad, because every build of the CLI, including the release builds on five
  targets, now needs Node.js and pnpm, and the binary grows by about 630 KB.
* Bad, because the view cannot be cancelled. A user who closes it leaves an
  incomplete Pomodoro behind.
* Good, because asking for a Pomodoro is enough to start one.
* Bad, because a model can now start a Pomodoro the user did not mean to start.
  It stays incomplete unless it runs its full length.
* Bad, because a request replayed within 60 seconds, in a host without view
  state, can start a second Pomodoro.
* Bad, because the alarm after an automatic start needs one click.
* Bad, because the sandbox decides whether audio can play, so the alarm cannot be
  guaranteed in every host.

### Confirmation

Rust tests in `src/mcp/tests.rs` and `src/mcp/app.rs` cover tool metadata and
visibility, the resource and its localized strings, and the begin and finish
rules. Vitest tests in `src/cli/app` cover the timer maths, the color
thresholds, and the view's state machine with a mocked host. CI runs the view's
type check and tests before the Rust checks. The view was also checked in the
ext-apps `basic-host` sample host: start, color changes, completion, and alarm.

## Pros and Cons of the Options

### A React and TypeScript view built with Vite and the ext-apps SDK

* Good, because the SDK handles the host protocol, theming, and view state.
* Good, because the component can be tested with a mocked host.
* Bad, because it adds a Node.js and pnpm toolchain to the CLI build.

### A hand-written HTML and JavaScript view with no build step

* Good, because the CLI keeps a Rust-only build.
* Bad, because the host handshake and resize handling would be written by hand
  and kept current with the specification.

### No view: tools only

* Good, because nothing changes in the build.
* Bad, because there is no countdown, no button, and no alarm, so it does not
  meet the need.

## More Information

Revisit if cancelling a Pomodoro or breaks are added.
The ext-apps specification is at
<https://github.com/modelcontextprotocol/ext-apps>.
