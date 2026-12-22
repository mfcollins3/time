---
title: Use Naked Time with an AI assistant
description: Run Naked Time as an MCP server so an AI assistant can list, add, change, and delete your Pomodoros.
---

`naked-time mcp` runs Naked Time as a [Model Context Protocol](https://modelcontextprotocol.io)
(MCP) server. An AI assistant that supports MCP, such as Claude Code or Claude
Desktop, can then work with the same Pomodoros that the `naked-time pomodoro`
commands use. You can ask it things like "how many Pomodoros did I finish this
week?" or "add the Pomodoro I did yesterday from 9:00 to 9:25".

## Choose how the server runs

There are two ways to run the server. Use `stdio` unless you know you need
`http`.

### Standard input and output

```sh
naked-time mcp stdio
```

The assistant starts this command itself and talks to it over standard input
and output, so you do not run it by hand. It stops when the assistant
disconnects.

### HTTP

```sh
naked-time mcp http
```

The server listens on your computer and prints its address to standard error:

```plain
Naked Time MCP server listening on http://127.0.0.1:52828/mcp
```

Stop it with CTRL+C. These options control where it listens:

| Option | Description |
|--------|-------------|
| `--port PORT` | The TCP port to listen on. |
| `--host ADDRESS` | The IP address to listen on. The default is `127.0.0.1`, which only accepts connections from your own computer. |

If you do not pass `--port`, Naked Time uses the `PORT` environment variable.
If that is not set either, it picks a free port at random, so use the address it
prints.

```sh
naked-time mcp http --port 8765
PORT=8765 naked-time mcp http
```

:::caution
The HTTP server has no password or other authentication. Anyone who can reach
it can read and change your Pomodoros. Leave `--host` alone unless you
understand who can connect to the address you choose. Naked Time prints a
warning when it listens on anything but your own computer.
:::

## Install in Claude Desktop

The easiest way to use Naked Time with Claude Desktop is the MCP bundle. You do
not need to install the command line tool or edit any files.

1. Download the `.mcpb` file for your computer from the
   [releases page](https://github.com/mfcollins3/time/releases). The name ends
   with your platform: `aarch64-apple-darwin` (Mac with Apple silicon),
   `x86_64-pc-windows-msvc` or `aarch64-pc-windows-msvc` (Windows x64 or ARM64),
   or `x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu` (Linux x64 or
   ARM64).
2. Open the file, or drag it onto Claude Desktop, and choose **Install**. You
   can manage it later in **Settings** > **Extensions**.

The bundle contains the same signed `naked-time` program as the other
downloads, and it works with the same Pomodoros as the command line. The bundle
file itself is not signed, so Claude Desktop may say that the extension is from
an unverified publisher. On Linux, Naked Time also needs the ALSA library
(`libasound2`) from your system package manager.

## Connect an assistant

The following steps are for assistants that you configure yourself, such as
Claude Code, or if you installed the command line tool and prefer to use it.


To add the server to Claude Code:

```sh
claude mcp add naked-time -- naked-time mcp stdio
```

To use the HTTP server instead, start it with a fixed port and add its address:

```sh
claude mcp add --transport http naked-time http://127.0.0.1:8765/mcp
```

For Claude Desktop, add the server to the `mcpServers` section of its
configuration file:

```json
{
  "mcpServers": {
    "naked-time": {
      "command": "naked-time",
      "args": ["mcp", "stdio"]
    }
  }
}
```

## What the assistant can do

| Tool | What it does |
|------|--------------|
| `list_pomodoros` | Lists Pomodoros, newest first, a page at a time. You can limit them to a range of start times. |
| `get_pomodoro` | Shows one Pomodoro by its ID. |
| `add_pomodoro` | Records a completed Pomodoro that you did some other way. |
| `update_pomodoro` | Changes the start time, the end time, or both. |
| `delete_pomodoro` | Deletes a Pomodoro. |
| `show_pomodoro_timer` | Shows a timer that you can use to do a Pomodoro now. See [Run a Pomodoro in the assistant](#run-a-pomodoro-in-the-assistant). |

Times you give the assistant can be a date, a local date and time, or an RFC 3339
timestamp, as they can with `naked-time pomodoro list`, `add`, and `update`.
Adding and changing a Pomodoro needs a time of day, not just a date.

Lists come back in pages of up to 100 Pomodoros (25 unless the assistant asks
for more), and the assistant asks for the next page when it needs it.

### Deleting

Assistants that support it ask you to confirm before a Pomodoro is deleted.
Otherwise, your assistant may show its own approval prompt for the tool.

Deleting hides a Pomodoro rather than erasing it. A deleted Pomodoro no longer
appears in `naked-time pomodoro list`, the assistant's list, or anywhere else,
and its ID cannot be used again. Its record stays in your database. The same is
true when you use `naked-time pomodoro delete`. You can bring a deleted Pomodoro
back with `naked-time pomodoro restore`. The assistant can neither restore a
deleted Pomodoro nor permanently remove one; only you can, from the command line
with `naked-time pomodoro purge`.

## Run a Pomodoro in the assistant

Ask the assistant to start a Pomodoro, for example "let's do a Pomodoro". A
Pomodoro lasts 25 minutes unless you ask for a different length, for example
"let's do a 50 minute Pomodoro". You can choose any whole number of minutes from
1 to 1440 (24 hours). If it
supports [MCP Apps](https://modelcontextprotocol.io/extensions/apps/overview),
it shows a timer in the conversation:

* A circular progress bar counts down the Pomodoro, with the time remaining in
  the middle.
* The ring is green for most of the Pomodoro, turns yellow when 20% of the time
  is left, and turns red when 5% or less is left.
* If you asked to start a Pomodoro, the assistant can start the countdown for
  you. If you only asked to see the timer, it waits for you to click **Start**.
  Nothing is recorded until the countdown starts. Then the Pomodoro is recorded
  in your database, just as `naked-time pomodoro start` does.
* When the countdown started without a click, click **Enable sound** so that the
  alarm can play.
* When the time is up, the Pomodoro is recorded as completed and the same alarm
  sound plays as in the command line program. Click **Start another** to do
  another one of the same length.

If your assistant does not support MCP Apps, it cannot show the timer. Use
`naked-time pomodoro start` instead.

### Good to know

* **Closing the timer ends the Pomodoro.** There is no cancel button. If you
  close the timer or the conversation before the time is up, the Pomodoro stays
  recorded as incomplete, the same as ending `naked-time pomodoro start` early.
  If the assistant reopens the timer, it picks up a running Pomodoro where it
  left off.
* **Starting depends on the assistant.** If the timer appears but does not
  start, click **Start**. Assistants that support tools offered by MCP Apps, or
  by [WebMCP](https://webmachinelearning.github.io/webmcp/), can also start a
  timer that is already open, using its `start_pomodoro` tool.
* **The alarm may be silent.** Assistants decide whether a timer may play
  sound. If the alarm cannot play, the timer says so and still records your
  Pomodoro.
* **A Pomodoro has to last.** Naked Time only records a Pomodoro as completed
  once about its full length has passed since the countdown started, so you cannot
  finish one early by asking the assistant to.
