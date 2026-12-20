---
status: "proposed"
date: 2026-12-19
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Serve Pomodoros to AI assistants with an MCP server in the CLI

## Context and Problem Statement

AI assistants such as Claude Code and Claude Desktop speak the Model Context
Protocol (MCP). Users want to ask an assistant about their Pomodoros and have it
add, correct, or remove them. How should the `naked-time` CLI expose the
Pomodoro database over MCP, and how should clients reach it?

## Decision Drivers

* Reuse the existing database layer and its rules, so the CLI and the assistant
  never disagree about what a Pomodoro is.
* Work for local clients that launch a process (stdio) and for clients that
  connect to a URL (HTTP).
* The server has no authentication, so it must not be reachable from the network
  by accident.
* No new runtime dependencies on any of the five release targets (see
  [Build and publish release binaries on native runners for five
  targets](draft-release-build-targets.md)), and no async runtime cost for the
  commands that do not need one.
* Listing must not flood an assistant's context window with an entire history.

## Considered Options

* A separate server binary
* The official Rust MCP SDK (`rmcp`) behind a new `naked-time mcp` command
* A hand-written JSON-RPC implementation behind a new `naked-time mcp` command

## Decision Outcome

Chosen option: "`rmcp` behind a new `naked-time mcp` command", because it keeps
one binary and one database layer, and the official SDK implements the protocol
details (initialization, capability negotiation, streamable HTTP sessions,
elicitation) that would otherwise have to be written and kept current by hand.

```mermaid
flowchart LR
    A[Assistant: stdio] -->|launches| S["naked-time mcp stdio"]
    B[Assistant: HTTP] -->|connects| H["naked-time mcp http<br/>127.0.0.1:PORT/mcp"]
    S --> T[NakedTimeServer<br/>5 tools]
    H --> T
    T --> D[(Database<br/>~/.naked-time/data.db)]
    C[naked-time pomodoro ...] --> D
```

* `naked-time mcp stdio` serves MCP on standard input and output. Nothing else
  may write to standard output while it runs.
* `naked-time mcp http` serves streamable HTTP at `/mcp`. The port is `--port`,
  then the `PORT` environment variable, then a port chosen by the operating
  system. The address is logged to standard error.
* The HTTP server binds `127.0.0.1` by default. `--host` can choose another
  address; the server then logs a no-authentication warning, and the library's
  loopback-only `Host` header check is widened to the bound address (or disabled
  for a wildcard address, whose host names cannot be known).
* One tool per action, with reads and writes in separate tools: `list_pomodoros`,
  `get_pomodoro`, `add_pomodoro`, `update_pomodoro`, `delete_pomodoro`. Every tool
  carries a title and read-only and destructive annotations so hosts can decide
  what to approve automatically.
* `list_pomodoros` is paged. It returns at most 100 Pomodoros (25 by default) and
  a `next_cursor`. The cursor is keyset-based on the existing sort order (start
  time, then row id), so pages stay stable when Pomodoros are added or deleted
  between requests. It is a versioned `serde` struct encoded as base64url JSON
  that also records the filters it was issued for, so a cursor cannot be used
  with different filters. Protocol Buffers were rejected for the cursor: only
  this binary produces and reads it, so a `.proto` file and code generation would
  add a build step without sharing anything.
* `delete_pomodoro` asks the user to confirm through MCP elicitation when the
  client supports it; otherwise the tool's destructive annotation lets the host
  prompt. If a confirmation is requested and fails, nothing is deleted.
* Tool failures are returned as MCP tool errors, not protocol errors, using the
  same localized messages as the CLI. Tool names and descriptions are protocol
  text for the model and stay in English.
* A Tokio runtime is created only inside the `mcp` commands. The rest of the CLI
  stays synchronous.

### Consequences

* Good, because the CLI and the assistant share one database layer, time parsing,
  and JSON row shape.
* Good, because paging keeps results small for the model and is stable under
  concurrent changes.
* Bad, because `rmcp`, Tokio, and axum add compile time and binary size to every
  build, including for users who never run `naked-time mcp`.
* Bad, because the HTTP server has no authentication. Binding to loopback by
  default and warning otherwise reduces, but does not remove, the risk of using
  `--host`. Authentication can be added later.
* Bad, because a single SQLite connection behind a mutex serializes tool calls.
  That is acceptable for one user's data.

### Confirmation

Tests in `src/mcp/tests.rs` connect a real MCP client to the server in process
and over HTTP, covering tool listing and annotations, each tool, error results,
paging, and delete confirmation. Port selection and the host allow-list are unit
tested. Reviewers should check that new tools keep reads and writes separate and
set annotations.

## Pros and Cons of the Options

### A separate server binary

* Good, because the CLI would not carry the MCP dependencies.
* Bad, because there would be two binaries to build, sign, notarize, and package
  on five targets.
* Bad, because it would duplicate or extract the database layer.

### `rmcp` behind a new `naked-time mcp` command

* Good, because it is the official SDK and tracks the specification.
* Good, because one binary and one install.
* Bad, because of the dependency weight noted above.

### A hand-written JSON-RPC implementation

* Good, because it would add fewer dependencies for stdio alone.
* Bad, because streamable HTTP sessions, capability negotiation, and elicitation
  are easy to get subtly wrong and would need maintenance as the protocol changes.

## More Information

Revisit when authentication, remote access, or purging of deleted Pomodoros is
added. Deletion semantics are in [Soft delete
Pomodoros](draft-soft-delete-pomodoros.md).
