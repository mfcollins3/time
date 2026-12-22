# Copyright 2026 Michael F. Collins, III
# Licensed under the Naked Time license. See LICENSE.md for details.

## Application
app-about = Naked Time helps you plan your day and track time spent on important activities.

## Help scaffolding
help-usage-heading = Usage:
help-commands-heading = Commands
help-options-heading = Options
help-command-placeholder = COMMAND
help-flag-help = Print help
help-flag-version = Print version

## Commands
cmd-pomodoro-about = Work with Pomodoros
cmd-pomodoro-start-about = Start a Pomodoro and record it
cmd-pomodoro-list-about = List recorded Pomodoros, most recent first
cmd-pomodoro-delete-about = Delete a recorded Pomodoro
cmd-pomodoro-restore-about = Restore a deleted Pomodoro
cmd-pomodoro-purge-about = Permanently remove deleted Pomodoros (cannot be undone)
cmd-pomodoro-update-about = Change the start or end time of a recorded Pomodoro
cmd-pomodoro-add-about = Record a completed Pomodoro that was done outside Naked Time
cmd-mcp-about = Run Naked Time as a Model Context Protocol (MCP) server
cmd-mcp-stdio-about = Serve MCP over standard input and output
cmd-mcp-http-about = Serve MCP over HTTP

## Arguments
arg-format-help = Output format: table, csv, or json (default: table)
arg-format-placeholder = FORMAT
arg-duration-help = How long the Pomodoro lasts, in minutes, from 1 to { $max } (default { $default })
arg-limit-help = Show at most this many Pomodoros
arg-deleted-help = Show only deleted Pomodoros
arg-limit-placeholder = N
arg-duration-placeholder = MINUTES
arg-start-time-help = Only show Pomodoros started at or after this time (YYYY-MM-DD, YYYY-MM-DDTHH:MM[:SS], or RFC 3339)
arg-end-time-help = Only show Pomodoros started before this time; a date alone includes that whole day
arg-time-placeholder = TIME
arg-pomodoro-id-help = ID (UUID) of the Pomodoro to delete
arg-pomodoro-id-placeholder = ID
arg-restore-pomodoro-id-help = ID (UUID) of the deleted Pomodoro to restore
arg-purge-pomodoro-id-help = ID (UUID) of a deleted Pomodoro to purge; purges all deleted Pomodoros if omitted
arg-purge-before-help = Only purge Pomodoros deleted before this time; a date alone means the start of that day
arg-update-pomodoro-id-help = ID (UUID) of the Pomodoro to update
arg-update-start-time-help = New start time (YYYY-MM-DDTHH:MM[:SS] or RFC 3339)
arg-update-end-time-help = New end time (YYYY-MM-DDTHH:MM[:SS] or RFC 3339)
arg-add-start-time-help = When the Pomodoro started (YYYY-MM-DDTHH:MM[:SS] or RFC 3339)
arg-add-end-time-help = When the Pomodoro ended (YYYY-MM-DDTHH:MM[:SS] or RFC 3339)
arg-add-pomodoro-id-help = ID (UUID) for the Pomodoro; a new UUIDv7 is generated if omitted
arg-port-help = TCP port to listen on (default: the PORT environment variable, otherwise a random port)
arg-port-placeholder = PORT
arg-host-help = IP address to listen on (default: 127.0.0.1)
arg-host-placeholder = ADDRESS

## MCP server
mcp-http-listening = Naked Time MCP server listening on { $url }
mcp-http-no-auth-warning = Warning: the MCP server has no authentication. Anyone who can reach { $address } can read and change your Pomodoros.
mcp-delete-confirm = Delete the Pomodoro that started at { $start } ({ $id })?
mcp-delete-cancelled = Deletion cancelled. Nothing was changed.
mcp-delete-not-found = No Pomodoro with the ID { $id } exists, so nothing was deleted.

mcp-timer-title = Pomodoro timer
mcp-timer-description = A countdown for a Pomodoro. Click Start to begin; the Pomodoro is recorded in Naked Time and an alarm plays when it finishes.
mcp-timer-shown = The Pomodoro timer is shown. Nothing is recorded until the user clicks Start, and the Pomodoro is recorded as complete when { $minutes ->
    [one] { $minutes } minute is
   *[other] { $minutes } minutes are
} up.
mcp-timer-started = The Pomodoro timer is shown and starts counting down by itself. The Pomodoro is recorded when the countdown starts and marked complete when { $minutes ->
    [one] { $minutes } minute is
   *[other] { $minutes } minutes are
} up. If no timer appears, nothing was recorded.

## MCP App
app-start = Start
app-start-again = Start another
app-connecting = Connecting…
app-starting = Starting…
app-complete = Pomodoro complete
app-recorded = Recorded in Naked Time.
app-error-begin = The Pomodoro could not be started.
app-error-finish = The Pomodoro could not be recorded as complete.
app-alarm-blocked = The alarm could not be played here.
app-time-remaining = Time remaining
app-enable-sound = Enable sound
app-sound-enabled = Sound is on.
app-already-running = A Pomodoro is already running.

## Pomodoro
pomodoro-end-prompt = A Pomodoro is in progress. End it? (y/N)
pomodoro-answer-yes = y
pomodoro-answer-no = n
pomodoro-list-empty = No Pomodoros recorded yet.
pomodoro-list-empty-deleted = No deleted Pomodoros.
pomodoro-list-header-id = ID
pomodoro-list-header-start = Start
pomodoro-list-header-end = End
pomodoro-list-header-status = Status
pomodoro-list-header-deleted = Deleted
pomodoro-purge-none = No deleted Pomodoros to purge.
pomodoro-purge-summary = { $count ->
    [one] Purged { $count } deleted Pomodoro.
   *[other] Purged { $count } deleted Pomodoros.
}
pomodoro-status-completed = Completed
pomodoro-status-incomplete = Incomplete

## Errors
error-prefix = Error: { $message }
error-no-home-dir = Unable to determine the home directory.
error-invalid-time = '{ $value }' is not a valid date or time. Use YYYY-MM-DD, YYYY-MM-DDTHH:MM[:SS], or RFC 3339.
error-time-range = --start-time must be earlier than --end-time.
error-invalid-pomodoro-id = '{ $value }' is not a valid Pomodoro ID. Pomodoro IDs are UUIDs.
error-invalid-update-time = '{ $value }' is not a valid time. Use YYYY-MM-DDTHH:MM[:SS] or RFC 3339.
error-pomodoro-not-found = No Pomodoro with the ID { $value } was found.
error-pomodoro-not-deleted = No deleted Pomodoro with the ID { $value } was found. Use 'pomodoro list --deleted' to see deleted Pomodoros.
error-update-time-range = The start time of a Pomodoro must be earlier than its end time.
error-add-time-range = The start time of a Pomodoro must be earlier than its end time.
error-pomodoro-id-exists = A Pomodoro with the ID { $value } already exists.
error-invalid-port = '{ $value }' is not a valid port. Use a number from 0 to 65535.
error-invalid-cursor = The cursor is not valid. Pass the next_cursor value from a previous list_pomodoros call unchanged.
error-cursor-filter-mismatch = The cursor was issued for a different start_time and end_time. Pass the same start_time and end_time that were used to get the cursor.
error-mcp-time-range = start_time must be earlier than end_time.
error-mcp-limit = limit must be a whole number from 1 to { $max }.
error-mcp-no-update-times = Provide start_time, end_time, or both.
error-mcp-duration = duration_minutes must be a whole number from 1 to { $max }.
error-mcp-finish-too-early = It has not been { $minutes ->
    [one] { $minutes } minute
   *[other] { $minutes } minutes
} since the Pomodoro { $value } started, so it cannot be finished yet.
error-mcp-already-finished = The Pomodoro { $value } was already finished.
