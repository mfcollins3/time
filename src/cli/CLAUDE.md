# Naked Time CLI

The `cli` subdirectory contains the source code for the Naked Time command line
program, `naked-time`. It is a Rust 2024 crate (named `time`, minimum Rust
version 1.87) that runs Pomodoros and records them in a local SQLite database.

The CLI is released by release-please as the `cli` component (tags
`cli/vX.Y.Z`). release-please owns `version` in `Cargo.toml` and
`CHANGELOG.md`; do not edit them by hand. Use Conventional Commits scoped to
the CLI, e.g. `feat(cli): add pomodoro stats`.

## Building and testing

Run these from `src/cli`. CI (`.github/workflows/ci.yml`) runs all of them on
every pull request that touches `src/cli`, and all of them must pass before
committing:

```bash
pnpm --dir app typecheck
pnpm --dir app test
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

To build and run the program:

```bash
cargo build --release --locked
cargo run -- pomodoro list
```

CI builds with `--locked`, so commit `Cargo.lock` with any dependency change.
Building also needs Node.js and pnpm: `build.rs` runs `pnpm install
--frozen-lockfile` and `pnpm build` in `app/`, which writes the MCP timer view
to Cargo's `OUT_DIR`. When changing a view dependency, run `pnpm install` in
`app/` and commit `pnpm-lock.yaml` with `package.json`.
On Linux, building requires the ALSA development libraries and pkg-config (`libasound2-dev pkg-config`)
for alarm playback.

Running the program uses the real database at `$HOME/.naked-time/data.db` (the
user profile directory on Windows). Tests must never call
`Database::open_default()`; open an in-memory database with
`Database::open(Path::new(":memory:"))` or a unique file under
`std::env::temp_dir()`, as the tests in `src/db.rs` do.

## Adding or changing a command

Commands are defined with clap's derive API, but all help text is applied
afterwards from Project Fluent by `localize()` in `src/main.rs`. Clap doc
comments are not used for help text. To add a command:

1. Add a variant to `PomodoroCommand` in `src/main.rs`, or a new group to
   `Command`, and define its `Args` struct in `src/commands/<group>.rs`.
2. Implement the command as a `pub fn <name>(args) -> Result<(), Box<dyn Error>>`
   in `src/commands/<group>.rs` and add the dispatch arm in `main()`. A new
   module needs the standard license header and a `pub mod` line in
   `src/commands/mod.rs`.
3. In `localize()`, add an `about` arm for the command name and a `mut_arg`
   call for each argument that sets its `help` and `value_name`.
4. Add the message IDs to `i18n/en-US/time.ftl` under the matching `##`
   section. Follow the existing naming: `cmd-<group>-<name>-about`,
   `arg-<name>-help`, `arg-<name>-placeholder`, `error-...`. Look messages up
   with `fl!("id")` or `fl!("id", name = value)`; IDs and arguments are
   checked at compile time against the en-US file.
5. Write tests first (see the root `CLAUDE.md`):
   * In `src/main.rs`, add `<name>_help_is_localized` (using the `help()`
     helper) and `<name>_arguments_parse_and_validate` (using
     `localized_command().try_get_matches_from(...)`), following the existing
     tests.
   * Test the command's behavior and its database operations next to the code
     in `src/commands/` and `src/db.rs`.
6. Document the command in a page under `website/src/content/docs/guides/`,
   following `website/CLAUDE.md`. Usage for the existing commands is in
   `getting-started/installation.md`; update it there when they change.

Commands that print records support `--format table|csv|json` (comfy-table,
csv, and serde_json). New commands that print records should do the same. See
`docs/adrs/draft-list-pomodoros-output-formats.md`.

## The Pomodoro timer MCP App

`app/` is a pnpm package (React, TypeScript, Vite, and the
`@modelcontextprotocol/ext-apps` SDK) that builds the timer view into one HTML
file. `src/mcp/app.rs` embeds it, serves it as the resource
`ui://naked-time/pomodoro-timer.html`, and writes the localized strings into its
`naked-time-strings` script element. The view's text is defined in the `## MCP
App` section of `time.ftl`; add a key to `strings.ts`, `app.rs`, and the `.ftl`
file together. The app-only tools `begin_pomodoro` and `finish_pomodoro` back
the view, and the server enforces the Pomodoro's length. The assistant starts
the countdown with `show_pomodoro_timer`'s `start` argument, or with the
`start_pomodoro` tool that the view registers (`src/assistant.ts`). Test the view with
`pnpm --dir app test`; see `docs/adrs/draft-pomodoro-timer-mcp-app.md`.

## Localization

No user-facing text may be hard-coded, including error messages and table
headers. Everything goes through `fl!` and `i18n/<language>/time.ftl`. The
fallback language is `en-US` (`i18n.toml`); the `.ftl` files are embedded in
the binary with `rust-embed`. To add a language, create
`i18n/<language-tag>/time.ftl`.

Two environment variables help with testing:

```bash
NAKED_TIME_PSEUDO=1 cargo run -- --help    # pseudo-localize; hard-coded text stands out
NAKED_TIME_LANG=fr-FR cargo run -- --help  # force a language instead of the OS setting
```

See `docs/adrs/draft-localize-cli-with-fluent.md`.

## Database

The schema is managed by the `MIGRATIONS` list in `src/db.rs`. The number of
applied migrations is stored in `PRAGMA user_version`, so never edit, remove,
or reorder an existing entry; append a new one and extend the migration tests.

* Times are stored as UTC ISO-8601 text with millisecond precision (e.g.
  `2026-11-21T14:03:07.123Z`), so text comparison is chronological. Convert
  `jiff::Timestamp` values with the helpers in `src/db.rs`.
* `end_time` is `NULL` for a Pomodoro that was cancelled or interrupted.
* `planned_seconds` is the length the MCP timer was started with, which
  `finish_pomodoro` enforces. It is `NULL` for Pomodoros that were added or
  started by the CLI, and is not part of any output.
* `public_id` is a UUIDv7 and is the ID shown to and entered by users.
* Deleting is soft: `deleted_at` is set and every query that reads Pomodoros must
  filter on `deleted_at IS NULL`. Deleted rows keep their `public_id` until
  `pomodoro purge` removes them permanently (CLI only; the MCP server has no
  purge tool).

See `docs/adrs/draft-record-pomodoros-in-sqlite.md`.

## Release and packaging

A release runs `.github/workflows/build.yml`, which builds for Windows (x64,
ARM64), macOS (Apple silicon), and Linux (x64, ARM64); signs and notarizes the
macOS binary and installer; signs the Windows binaries; builds `.deb` and
`.rpm` packages from `[package.metadata.deb]` and
`[package.metadata.generate-rpm]` in `Cargo.toml`; and updates the Homebrew
formula (`scripts/update-homebrew-formula.sh`, `packaging/homebrew`).

Runtime assets should be embedded in the binary (`include_bytes!` or
`rust-embed`), like `assets/alarm.mp3`. If a file must ship alongside the
binary, also add it to the package metadata and the packaging steps.

## Directory layout

```plain
cli/                        Directory containing the Naked Time command line program
|-- assets/
|   |-- alarm.mp3           Alarm played when a Pomodoro completes (embedded in the binary)
|-- app/                    The Pomodoro timer MCP App (React, Vite); built by build.rs
|   |-- src/                View components, timer logic, and Vitest tests
|   |-- index.html          Page template with the placeholder for localized strings
|-- build.rs                Builds app/ with pnpm into OUT_DIR for embedding
|-- i18n/
|   |-- en-US/
|   |   |-- time.ftl        en-US Fluent messages; the fallback for all languages
|-- src/
|   |-- commands/
|   |   |-- mcp.rs          The mcp stdio and http commands and port selection
|   |   |-- mod.rs          Declares the command modules
|   |   |-- pomodoro.rs     The pomodoro start, list, add, update, delete, restore, and purge commands
|   |-- mcp/
|   |   |-- app.rs          The timer view resource and the tool metadata that links to it
|   |   |-- mod.rs          The MCP server type and its server info
|   |   |-- tools.rs        The MCP tools (list, get, add, update, delete, and the timer tools)
|   |   |-- tests.rs        End-to-end tests using an in-process MCP client
|   |   |-- transport.rs    Serving over stdio and streamable HTTP
|   |-- db.rs               SQLite database, schema migrations, Pomodoro queries, paging cursor
|   |-- i18n.rs             Fluent loader, language selection, and the fl! macro
|   |-- main.rs             clap command definition, localization of help text, and dispatch
|-- Cargo.toml              Crate manifest, including .deb and .rpm packaging metadata
|-- Cargo.lock              Locked dependency versions (CI builds with --locked)
|-- CHANGELOG.md            Release notes maintained by release-please
|-- i18n.toml               i18n-embed configuration (fallback language and assets directory)
```
