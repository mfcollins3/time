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

## Connect an assistant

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
