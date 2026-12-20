---
status: "proposed"
date: 2026-12-19
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Soft delete Pomodoros

## Context and Problem Statement

Deleting a Pomodoro removed its row. That was acceptable for a person typing a
command, but an AI assistant can now delete Pomodoros through the [MCP
server](draft-serve-mcp-with-rmcp.md), and a mistaken or misunderstood request
should be recoverable. How should deletion work?

This extends [Record Pomodoros in a local SQLite
database](draft-record-pomodoros-in-sqlite.md), which defines the schema.

## Decision Drivers

* A wrong deletion by an assistant must not lose data.
* The CLI and the MCP server should behave the same way.
* Existing databases must upgrade in place, and existing Pomodoros must stay
  visible.
* Removing the data for good is a separate, later feature.

## Considered Options

* Keep hard deletes
* Soft delete for the MCP server only
* Soft delete everywhere, through the shared database layer

## Decision Outcome

Chosen option: "Soft delete everywhere", because one `delete_pomodoro` in the
database layer serves both the CLI and the MCP server, so they cannot drift
apart.

* Migration 3 adds a nullable `deleted_at` column (UTC ISO-8601 text, like the
  other timestamps). `NULL` means the Pomodoro is live.
* `delete_pomodoro` sets `deleted_at` on a live row and reports whether it did.
  Deleting an unknown or already deleted ID is not an error, and the first
  deletion time is kept.
* Listing, getting, and updating ignore deleted rows. An update of a deleted
  Pomodoro reports not found.
* Deleted rows keep their `public_id`, so an ID cannot be added again. Reusing
  an ID would otherwise bring a deleted Pomodoro's identity back as a different
  record.
* Purging deleted Pomodoros is out of scope for this decision. It is the CLI-only
  `pomodoro purge` command, which permanently removes deleted rows (all of them,
  specific IDs, or those deleted before a time). Once a row is purged, its ID can
  be added again. The MCP server cannot purge.
  There is no way to restore one yet.

### Consequences

* Good, because a mistaken deletion loses no data.
* Good, because the existing `pomodoro delete` command needed no code change.
* Bad, because "delete" no longer frees disk space or removes data users may
  expect to be gone, until purging exists. The documentation says so.
* Bad, because every query that reads Pomodoros must remember to exclude deleted
  rows.

### Confirmation

Database tests cover soft deletion, double deletion, hiding from list, get, and
update, ID reuse, and the migration version. A new query on `pomodoros` should be
reviewed for a `deleted_at IS NULL` condition.

## Pros and Cons of the Options

### Keep hard deletes

* Good, because it is the simplest and truly removes data.
* Bad, because a mistaken deletion by an assistant cannot be undone.

### Soft delete for the MCP server only

* Good, because the CLI keeps its familiar behavior.
* Bad, because the same word would mean two things, and the later purge feature
  would have to handle both kinds of rows.

### Soft delete everywhere

* Good, because there is one behavior to document and test.
* Bad, because it changes what the CLI command does, although not what users see.
