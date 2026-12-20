---
status: "proposed"
date: 2026-12-20
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Package the MCP server as per-target MCP bundles (MCPB)

## Context and Problem Statement

`naked-time mcp stdio` serves Pomodoros to AI assistants (see [Serve Pomodoros
to AI assistants with an MCP server in the
CLI](draft-serve-mcp-with-rmcp.md)). To use it today, a person installs the CLI
and then edits their assistant's configuration by hand. Claude Desktop can
install a local MCP server from a single `.mcpb` file (an MCP bundle: a zip
archive with a `manifest.json` and the server inside). Should Naked Time ship
that bundle, and how should the release pipeline build it for five targets?

## Decision Drivers

* Installing in Claude Desktop should be one file and one click, with no Node or
  Python and no hand-edited JSON.
* The server must run on the user's computer, because it reads
  `~/.naked-time/data.db`. A remote server is not an option.
* The bundle must reuse the binaries that the release pipeline already builds,
  signs, and notarizes, so there is no second build.
* The release targets are macOS arm64, Windows x64 and arm64, and Linux x64 and
  arm64 (see [Build and publish release binaries on native runners for five
  targets](draft-release-build-targets.md)).
* The manifest cannot drift from the server it describes.

## Considered Options

* One bundle per release target
* One bundle per operating system, with a launcher that picks the architecture
* One universal bundle containing every binary
* Do not ship a bundle; document the manual configuration only

## Decision Outcome

Chosen option: "One bundle per release target", because the MCPB manifest can
choose a command per operating system (`platform_overrides` keys are `darwin`,
`win32`, and `linux`) but has no way to choose by CPU architecture. A bundle
with one binary needs no launcher, stays small, and matches the five artifacts
the pipeline already produces.

```mermaid
flowchart LR
    B["build job<br/>signed naked-time"] --> P["scripts/package-mcpb.sh"]
    M["src/cli/mcpb/manifest.json<br/>+ icon.png"] --> P
    P -->|"mcpb validate / pack"| X["naked-time-VERSION-TARGET.mcpb"]
    X --> R[GitHub release]
    X --> C["Claude Desktop<br/>runs: naked-time mcp stdio"]
```

* The manifest is `src/cli/mcpb/manifest.json`, `manifest_version` `0.3`, server
  type `binary`, launching `naked-time mcp stdio`. Version 0.4 only adds the
  `uv` server type, so 0.3 is used for the widest host support.
* `scripts/package-mcpb.sh <target> <binary> <version> <output-dir>` stages the
  binary, manifest, icon, and license, sets `version` and
  `compatibility.platforms` for that target, runs `mcpb validate`, `pack`, and
  `info` (a pinned `@anthropic-ai/mcpb` run with `pnpm dlx`), and smoke-tests
  the packaged server with an MCP `initialize` and `tools/list` when the binary
  can run on the build machine.
* The `build` workflow packages each bundle from the binary that has already been
  codesigned (macOS) or Authenticode-signed (Windows), so the bundle contains the
  signed, notarized executable. Bundles are named
  `naked-time-<version>-<target>.mcpb` and get a `.sha256` like every other
  artifact.
* The `.mcpb` files are **not** signed with `mcpb sign`. That command builds a
  PKCS#7 signature from a PEM private key and certificate. Azure Artifact
  Signing keeps its keys in the service and does not release them, so it cannot
  drive `mcpb sign`. Signing bundles would need a separate certificate and key
  held as CI secrets.
* `release-please` updates `version` in the manifest from the crate version
  (`extra-files` in `release-please-config.json`).

### Consequences

* Good, because installing is a download and a double-click.
* Good, because the same signed binary is shipped everywhere.
* Good, because the bundle carries its own runtime requirement: none.
* Bad, because there are five more files on each release, and people must choose
  the one for their operating system and architecture.
* Bad, because the bundles are unsigned, so hosts that require or display bundle
  signatures will not show Naked Time as signed. The binaries inside remain
  signed.
* Bad, because the Linux bundle still needs `libasound2` installed, which a
  bundle cannot declare or install.
* Bad, because the packaging step adds Node and pnpm to the build jobs.

### Confirmation

Unit tests in `src/mcp/manifest_tests.rs` and `src/main.rs` fail if the manifest
version differs from the crate version, if its tool list differs from the tools
the server registers, or if its launch arguments are not accepted by the
command line parser. `scripts/package-mcpb.sh` validates the manifest against the
MCPB schema and starts the packaged server. CI builds every bundle on every
pull request that touches the CLI.

## Pros and Cons of the Options

### One bundle per release target

* Good, because no launcher and no unused binaries.
* Good, because it maps one-to-one onto the existing release artifacts.
* Bad, because users must pick the right file.

### One bundle per operating system, with a launcher

* Good, because three files instead of five.
* Bad, because it needs a launcher (a script or a second executable) to choose the
  architecture, and the launcher would itself need signing and notarizing.
* Bad, because macOS would also need a universal binary or an extra x86_64 build.

### One universal bundle

* Good, because there is one file.
* Bad, because every user downloads all five binaries, and it needs the same
  launcher as the per-OS option.

### Do not ship a bundle

* Good, because there is nothing new to build or maintain.
* Bad, because Claude Desktop users have to edit a configuration file by hand.

## More Information

The format is defined at
[modelcontextprotocol/mcpb](https://github.com/modelcontextprotocol/mcpb).
Revisit if the manifest gains an architecture selector, if a signing certificate
for bundles becomes available, or if Naked Time is listed in an extension
directory that requires signed bundles.
