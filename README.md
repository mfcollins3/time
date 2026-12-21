# Naked Time

1. [About Naked Time](#about-naked-time)
1. [Installing](#installing)
1. [Project layout](#project-layout)
1. [Getting started](#getting-started)
1. [Contributing](#contributing)
1. [License](#license)

## About Naked Time

Naked Time is a time planning and tracking application. Naked Time's goal is to
make you more productive in completing value-building activities by allowing you
to hyperfocus on what is important and tracking how much time you spend
completing activities.

Naked Time implements the
[Pomodoro Technique](https://en.wikipedia.org/wiki/Pomodoro_Technique), a
popular time management technique where work is broken down into 25-minute
intervals followed by a short break. The Pomodoro Technique is intended to help
you to avoid burnout by time-boxing work into smaller intervals and
incrementally completing assigned tasks. The Pomodoro Technique helps you to
channel your thoughts and focus on working interruption free on completing
activities. The Pomodoro Technique measures and records the results of your
work, allowing you to review your performance and optimize or improve your use
of time.

Naked Time is targeted for use by:

* students;
* individuals;
* solo software developers;
* independent contractors, freelancers, or gig workers who charge based on time
  worked;
* small software teams;
* businesses of all sizes that need to track their employee's time.

## Installing

On macOS (Apple silicon) and Linux (x64, ARM64), install with
[Homebrew](https://brew.sh):

```sh
brew install mfcollins3/tap/naked-time
```

On Linux, Naked Time also needs the ALSA library (`libasound2`) from your
system package manager.

Alternatively, download the package for your platform from the
[releases page](https://github.com/mfcollins3/time/releases). Each file has a
matching `.sha256` checksum.

* **Windows (x64, ARM64)**: download and extract the `.zip` archive.
* **macOS (Apple silicon)**: open the signed and notarized `.pkg` installer,
  which installs `naked-time` into `/usr/local/bin`. You can also extract the
  `.tar.gz` archive, which contains the same signed and notarized binary; the
  first launch of the extracted binary requires an internet connection so that
  macOS can verify the notarization. To uninstall the package, run
  `sudo rm /usr/local/bin/naked-time && sudo pkgutil --forget software.naked.naked-time`.
* **Linux (x64, ARM64)**: install the `.deb`
  (`sudo apt install ./naked-time-*.deb`) or the `.rpm`
  (`sudo dnf install ./naked-time-*.rpm`), which also installs the ALSA audio
  library. You can also extract the `.tar.gz` archive, which requires
  `libasound2` (ALSA).

Run `naked-time --help` to see the available commands, and start a Pomodoro with
`naked-time pomodoro start`.

Full documentation is available at <https://mfcollins3.github.io/time/>.

## Project layout

```plain
(root)/                             Root directory of the Naked Time repository
|-- .claude/                        Claude code settings and customizations
|   |-- settings.json               Custom settings for Claude Code when working with the Naked Time project
|-- .github/                        GitHub-specific customizations and GitHub Actions workflows
|   |-- ISSUE_TEMPLATE/             Forms for new GitHub issues
|   |   |-- bug_report.yml          Bug report form
|   |   |-- config.yml              Turns off blank issues and links to GitHub Discussions
|   |-- workflows/                  GitHub Actions workflows
|   |   |-- build.yml               Reusable workflow that builds and packages Naked Time for all supported platforms
|   |   |-- ci.yml                  Runs formatting, lint, and build checks for pull requests and pushes to main
|   |   |-- ios-build.yml           Reusable workflow that builds, tests, and delivers the iOS app to TestFlight
|   |   |-- ios.yml                 Builds and tests the iOS app, and delivers TestFlight builds from main
|   |   |-- docs.yml                Builds the documentation website and publishes it to GitHub Pages
|   |   |-- release-please.yml      GitHub Actions workflow for managing releases using release-please
|   |-- CONTRIBUTING.md             Guidelines for reporting bugs and contributing fixes
|   |-- pull_request_template.md    Template for new pull requests
|-- .vscode/                        Settings and customizations for Visual Studio Code
|   |-- settings.json               Custom settings for the Naked Time workspace in Visual Studio Code
|-- docs/                           Project documentation
|   |-- adrs/                       Architectural decision records
|-- src/                            Source code for the Naked Time applications
|   |-- apple/                      The Naked Time iOS application
|   |-- cli/                        The Naked Time CLI/TUI application written in Rust
|   |   |-- assets/                 Assets and resources for the Naked Time application
|   |   |   |-- alarm.mp3           Alarm sound that plays when a Pomodoro completes
|   |   |-- src/                    Source code for the Naked Time application
|   |   |   |-- db.rs               SQLite persistence for Pomodoros
|   |   |   |-- mcp/                MCP server that exposes Pomodoros to AI assistants
|   |   |   |-- main.rs             Main program for Naked Time's CLI/TUI application
|   |   |-- Cargo.lock              Stores information on Rust crates used by Naked Time and what versions are currently in use
|   |   |-- Cargo.toml              Rust manifest for the Naked Time product
|-- website/                        Source code for the product documentation that is published to GitHub Pages
|   |-- public/                     Static assets used by the documentation website
|   |   |- favicon.svg              The icon for the website shown in web browsers
|   |-- src/                        Source code for the website. These are generally Markdown documents that are converted to HTML for the website
|   |   |-- content/                Content source for the website
|   |   |   |-- docs/               Content source for the product documentation
|   |   |-- content.config.ts       Content collection configuration for the website content
|   |-- .gitignore                  Specifies website files to exclude from the Git repository
|   |-- .node-version               Configures the version of Node.js used to build the website
|   |-- astro.config.mjs            Configuration settings that control how Astro generates the documentation website
|   |-- package.json                Node.js package manifest for the documentation website
|   |-- pnpm-lock.yaml              Stores dependency and version information for packages used by the documentation website
|   |-- tsconfig.json               TypeScript compiler configuration settings for building the documentation website
|-- .gitattributes                  Attributes that controls how Git treats files in the repository
|-- .gitignore                      Specifies which files and directories Git should not include in the repository
|-- .release-please-manifest.json   Stores the current component version numbers; managed by release-please
|-- CLAUDE.md                       Instructions that are used to customize how Claude Code works for Naked Time
|-- LICENSE.md                      The license agreement for the Naked Time product and the source code
|-- README.md                       (This document) Introductory documentation about Naked Time and how to get started working with the source code and running Naked Time
|-- release-please-config.json      Configuration settings for release-please to control how releases are managed and generated
```

## Getting started

This section has instructions on how to clone the repository and build and run
the Naked Time application. For the iPhone, iPad, and Apple Watch apps, see the
[Apple applications README](src/apple/README.md).

### Prerequisites

* [Git](https://git-scm.com)
* [GitHub CLI](https://cli.github.com)
* [Rust](https://rust-lang.org/tools/install/)

### Clone the repository

The first step to work with Naked Time's source code is to clone the
[Git repository](https://github.com/mfcollins3/time) from 
[GitHub](https://github.com) onto your computer. Open a terminal, navigate to
the location where you want to host the repository, and run:

```bash
gh repo clone mfcollins3/time time/main
cd time/main
```

This command will clone the Naked Time Git repository and will store it in the
`src/main` subdirectory. Git will then check out the `main` branch.

### Build and run Naked Time

To build and run Naked Time, use the same terminal or open a new terminal and
navigate to the directory where the Git repository was cloned to and run:

```bash
cd time/main/src/cli  # if necessary
cargo run -- pomodoro start
```

This command will run Naked Time (the `naked-time` binary) with the
`pomodoro start` command and will begin to record a Pomodoro. When the
Pomodoro is complete, an alarm will play.

To see the Pomodoros you have recorded, most recent first:

```bash
cargo run -- pomodoro list                    # table (default)
cargo run -- pomodoro list --format csv       # or json
cargo run -- pomodoro list --limit 10 --start-time 2026-12-01 --end-time 2026-12-07
```

The table shows times in your local time zone. CSV and JSON output keep the
stored UTC timestamps. `--start-time` and `--end-time` filter on when the
Pomodoro started and accept a date, a local date and time, or an RFC 3339
timestamp. A date-only `--end-time` includes that whole day.

To delete a recorded Pomodoro, pass its ID (a UUID, shown in the `ID` column of
`pomodoro list`):

```bash
cargo run -- pomodoro delete 0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b
```

The Pomodoro is deleted immediately, without a confirmation prompt, and no longer
appears in `pomodoro list`. Its record is kept in the database rather than erased,
and its ID cannot be used again. Deleting an ID that does not exist is not an
error.

To change when a recorded Pomodoro started or ended, pass its ID (a UUID, shown
in the `ID` column of `pomodoro list`) and at least one of `--start-time` or
`--end-time`:

```bash
cargo run -- pomodoro update 0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b --end-time 2026-12-01T09:25
```

Times must include a time of day, either as a local date and time
(`YYYY-MM-DDTHH:MM[:SS]`) or as an RFC 3339 timestamp; a date alone is not
accepted. An end time cannot be removed, the start time must be earlier than the
end time, and an unknown ID is an error.

To record a completed Pomodoro that you did some other way, give its
`--start-time` and `--end-time` (both are required):

```bash
cargo run -- pomodoro add --start-time 2026-12-01T09:00 --end-time 2026-12-01T09:25
```

Times must include a time of day, either as a local date and time
(`YYYY-MM-DDTHH:MM[:SS]`) or as an RFC 3339 timestamp; a date alone is not
accepted, and the start time must be earlier than the end time. A new UUIDv7 ID
is generated for the Pomodoro unless you supply one with `--id`; it is an error
to reuse the ID of a recorded Pomodoro. The recorded Pomodoro is shown as a
table, or as CSV or JSON with `--format csv` or `--format json`.

### Use Naked Time with an AI assistant

`naked-time mcp` runs Naked Time as a Model Context Protocol (MCP) server, so an
AI assistant can list, add, change, and delete Pomodoros:

```bash
cargo run -- mcp stdio                  # the assistant launches this itself
cargo run -- mcp http --port 8765       # or PORT=8765; random port if neither
```

The HTTP server listens on `127.0.0.1` unless you pass `--host`, and has no
authentication. See the
[documentation](https://mfcollins3.github.io/time/guides/mcp-server/) for how to
connect an assistant.

### Where Naked Time stores data

Each Pomodoro is recorded in a SQLite database at
`$HOME/.naked-time/data.db` (`%USERPROFILE%\.naked-time\data.db` on Windows).
The database stores a UUIDv7 public identifier and the start and end times as
UTC timestamps. A Pomodoro that is cancelled or interrupted has no end time.

### Localization

All text shown to the user comes from [Fluent](https://projectfluent.org/)
files in `src/cli/i18n/<language>/time.ftl` that are embedded in the binary. English
(`en-US`) is the fallback language. To add a translation, copy
`src/cli/i18n/en-US/time.ftl` to `src/cli/i18n/<language-tag>/time.ftl` (for example
`fr`) and translate the values. Do not change the message IDs.

The language is chosen from the operating system settings. Set `NAKED_TIME_LANG`
(for example `NAKED_TIME_LANG=fr`) to override it. Set `NAKED_TIME_PSEUDO=1` to
pseudo-localize all text, which makes any string that is still hard-coded in
English stand out. Error messages produced by clap when it cannot parse the
command line are not localized yet.

## Contributing

Bug fixes and documentation corrections are welcome. Because of the licensing
terms, I can't accept new features; please suggest them in
[GitHub Discussions](https://github.com/mfcollins3/time/discussions) instead.
Read the [contribution guidelines](.github/CONTRIBUTING.md) before you open an
issue or a pull request.

## License

Please be sure to review the [license](LICENSE.md). Naked Time is being released
under a _source available_ license and not an open source license. Naked Time is
a commercial product that requires users to have a valid license to use the
product. Licensed users may also use Naked Time source code to customize the
product for their own use or use the source code to build integrations and
extensions for the Naked Time product.
