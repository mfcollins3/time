// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! The MCP tools: one per action, with reads and writes in separate tools.

use jiff::SignedDuration;
use jiff::tz::TimeZone;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::service::{ElicitationError, ElicitationMode, Peer, RoleServer};
use rmcp::{ErrorData as McpError, elicit_safe, schemars, tool, tool_router};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{NakedTimeServer, app};
use crate::commands::pomodoro::{
    Bound, DEFAULT_POMODORO_MINUTES, MAX_POMODORO_MINUTES, Row, parse_instant_arg,
    parse_pomodoro_id, parse_time_arg,
};
use crate::db::{AddOutcome, FinishOutcome, ListQuery, PageCursor, Pomodoro, UpdateOutcome};
use crate::i18n::fl;

const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListParams {
    /// Only include Pomodoros that started at or after this time. Accepts YYYY-MM-DD,
    /// YYYY-MM-DDTHH:MM[:SS] (local time of the machine running Naked Time), or an
    /// RFC 3339 timestamp.
    start_time: Option<String>,
    /// Only include Pomodoros that started before this time. A date alone includes that
    /// whole day. Same formats as start_time.
    end_time: Option<String>,
    /// Page size, from 1 to 100. Defaults to 25.
    #[schemars(range(min = 1, max = 100))]
    limit: Option<u32>,
    /// The next_cursor from the previous page. Use it with the same start_time and
    /// end_time. Omit it to get the first page.
    cursor: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct IdParams {
    /// The Pomodoro's ID, a UUID, as returned by list_pomodoros.
    id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct AddParams {
    /// When the Pomodoro started: a local date and time (YYYY-MM-DDTHH:MM[:SS]) or an
    /// RFC 3339 timestamp. A date alone is not accepted.
    start_time: String,
    /// When the Pomodoro ended. Same formats as start_time. Must be after start_time.
    end_time: String,
    /// An ID (UUID) for the Pomodoro. A new one is generated if omitted.
    id: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateParams {
    /// The ID (UUID) of the Pomodoro to change.
    id: String,
    /// The new start time: a local date and time (YYYY-MM-DDTHH:MM[:SS]) or an
    /// RFC 3339 timestamp. Omit to keep the current start time.
    start_time: Option<String>,
    /// The new end time. Same formats as start_time. Omit to keep the current end time.
    end_time: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FinishParams {
    /// The ID (UUID) of the Pomodoro that `begin_pomodoro` returned.
    id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct TimerParams {
    /// How long the Pomodoro lasts, in minutes, from 1 to 1440. Omit it to get the
    /// default of 25 minutes, unless the user asks for a different length.
    #[schemars(range(min = 1, max = 1440))]
    duration_minutes: Option<u32>,
}

impl TimerParams {
    /// The requested length, or the default, if it is in range.
    fn length(&self) -> Result<SignedDuration, CallToolResult> {
        let minutes = self
            .duration_minutes
            .map_or(DEFAULT_POMODORO_MINUTES, u64::from);
        if !(1..=MAX_POMODORO_MINUTES).contains(&minutes) {
            return Err(failure(fl!(
                "error-mcp-duration",
                max = MAX_POMODORO_MINUTES
            )));
        }
        Ok(SignedDuration::from_secs(minutes as i64 * 60))
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ShowTimerParams {
    /// Start the countdown right away instead of waiting for the user to click Start.
    /// Set it to true when the user asked to start a Pomodoro now.
    start: Option<bool>,
    #[serde(flatten)]
    timer: TimerParams,
}

/// The form shown to the user to confirm a deletion.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct DeleteConfirmation {
    /// Confirm deletion
    confirm: bool,
}
elicit_safe!(DeleteConfirmation);

fn failure(message: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message.into())])
}

fn row_json(pomodoro: &Pomodoro) -> Value {
    serde_json::to_value(Row::from(pomodoro)).expect("a row always serializes")
}

fn parse_id(text: &str) -> Result<Uuid, CallToolResult> {
    parse_pomodoro_id(text).map_err(failure)
}

/// Parses an optional time filter and resolves it in the system time zone.
fn parse_filter(
    text: Option<&str>,
    tz: &TimeZone,
    bound: Bound,
) -> Result<Option<jiff::Timestamp>, CallToolResult> {
    text.map(|t| {
        parse_time_arg(t)
            .and_then(|arg| arg.resolve(tz, bound).map_err(|e| e.to_string()))
            .map_err(failure)
    })
    .transpose()
}

/// Parses a required instant (no bare dates) and resolves it.
fn parse_instant(text: &str, tz: &TimeZone) -> Result<jiff::Timestamp, CallToolResult> {
    parse_instant_arg(text)
        .and_then(|arg| arg.resolve(tz, Bound::Start).map_err(|e| e.to_string()))
        .map_err(failure)
}

#[tool_router(vis = "pub(super)")]
impl NakedTimeServer {
    #[tool(
        description = "List recorded Pomodoros, newest first, one page at a time. Returns \
`pomodoros` (each with id, start_time, end_time, status) and `next_cursor`. When \
`next_cursor` is not null, pass it back as `cursor` with the same start_time and end_time \
to get the next page; null means there are no more. Deleted Pomodoros are not listed. To \
read one Pomodoro by ID use get_pomodoro.",
        annotations(
            title = "List Pomodoros",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn list_pomodoros(
        &self,
        Parameters(params): Parameters<ListParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(self.list(params).unwrap_or_else(|e| e))
    }

    #[tool(
        description = "Get one Pomodoro by ID. Returns its id, start_time, end_time and \
status (completed, or incomplete if it never finished). Fails if the ID is unknown or \
the Pomodoro was deleted; use list_pomodoros to find IDs.",
        annotations(
            title = "Get Pomodoro",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn get_pomodoro(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(self.get(params).unwrap_or_else(|e| e))
    }

    #[tool(
        description = "Record a completed Pomodoro that was done outside Naked Time. \
Returns the new Pomodoro. Fails if start_time is not before end_time or the ID is already \
used (including by a deleted Pomodoro). To change an existing Pomodoro use \
update_pomodoro.",
        annotations(
            title = "Add Pomodoro",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    fn add_pomodoro(
        &self,
        Parameters(params): Parameters<AddParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(self.add(params).unwrap_or_else(|e| e))
    }

    #[tool(
        description = "Change the start time, end time, or both of a recorded Pomodoro. \
Returns the updated Pomodoro. Fails if the ID is unknown or deleted, or the new start is \
not before the end. To remove a Pomodoro use delete_pomodoro.",
        annotations(
            title = "Update Pomodoro",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn update_pomodoro(
        &self,
        Parameters(params): Parameters<UpdateParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(self.update(params).unwrap_or_else(|e| e))
    }

    #[tool(
        description = "Show the Pomodoro timer, a countdown. It runs for 25 minutes unless you \
pass `duration_minutes`, which you should do only when the user asks for a different length. \
Use this when the user wants to do a Pomodoro now. With `start` true the countdown starts by \
itself; otherwise the user starts it by clicking Start. The timer records the Pomodoro when the \
countdown starts and marks it complete when the time is up. Hosts that cannot show the timer \
only receive a text description, and nothing is recorded.",
        annotations(
            title = "Show Pomodoro Timer",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        ),
        meta = app::model_and_app()
    )]
    fn show_pomodoro_timer(
        &self,
        Parameters(params): Parameters<ShowTimerParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(Self::timer_result(params).unwrap_or_else(|e| e))
    }

    #[tool(
        description = "Used by the Pomodoro timer when the user clicks Start: records a \
Pomodoro that starts now and returns it with `duration_seconds`. Not for direct use; to show \
the timer call show_pomodoro_timer, and to record a Pomodoro that is already over use \
add_pomodoro.",
        annotations(
            title = "Begin Pomodoro",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        ),
        meta = app::app_only()
    )]
    fn begin_pomodoro(
        &self,
        Parameters(params): Parameters<TimerParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(self.begin(params).unwrap_or_else(|e| e))
    }

    #[tool(
        description = "Used by the Pomodoro timer when the countdown ends: marks the \
Pomodoro `id` as completed now. Fails if the Pomodoro is unknown, already finished, or has \
not run for the length it began with. Not for direct use; to correct a recorded Pomodoro use \
update_pomodoro.",
        annotations(
            title = "Finish Pomodoro",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        ),
        meta = app::app_only()
    )]
    fn finish_pomodoro(
        &self,
        Parameters(params): Parameters<FinishParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(self.finish(params).unwrap_or_else(|e| e))
    }

    #[tool(
        description = "Delete a Pomodoro by ID. The Pomodoro stops appearing in \
list_pomodoros and get_pomodoro; its data is kept rather than erased. Asks the user to \
confirm when their client supports it. Returns `deleted`: true if it was deleted, false \
if the ID was unknown, already deleted, or the user declined.",
        annotations(
            title = "Delete Pomodoro",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn delete_pomodoro(
        &self,
        peer: Peer<RoleServer>,
        Parameters(params): Parameters<IdParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(self.delete(&peer, params).await.unwrap_or_else(|e| e))
    }
}

impl NakedTimeServer {
    fn list(&self, params: ListParams) -> Result<CallToolResult, CallToolResult> {
        let tz = TimeZone::system();
        let since = parse_filter(params.start_time.as_deref(), &tz, Bound::Start)?;
        let until = parse_filter(params.end_time.as_deref(), &tz, Bound::End)?;
        if let (Some(since), Some(until)) = (since, until)
            && since >= until
        {
            return Err(failure(fl!("error-mcp-time-range")));
        }
        let limit = params.limit.unwrap_or(DEFAULT_PAGE_SIZE);
        if !(1..=MAX_PAGE_SIZE).contains(&limit) {
            return Err(failure(fl!("error-mcp-limit", max = MAX_PAGE_SIZE)));
        }
        let after = params
            .cursor
            .as_deref()
            .map(|text| {
                let cursor =
                    PageCursor::decode(text).map_err(|_| failure(fl!("error-invalid-cursor")))?;
                if cursor.matches(since, until, false) {
                    Ok(cursor)
                } else {
                    Err(failure(fl!("error-cursor-filter-mismatch")))
                }
            })
            .transpose()?;

        let query = ListQuery {
            since,
            until,
            limit: Some(limit),
            after,
            deleted: false,
        };
        let (pomodoros, next) = self
            .db()
            .list_pomodoros_page(&query)
            .map_err(|e| failure(e.to_string()))?;
        Ok(CallToolResult::structured(json!({
            "pomodoros": pomodoros.iter().map(row_json).collect::<Vec<_>>(),
            "next_cursor": next.map(|c| c.encode()),
        })))
    }

    fn get(&self, params: IdParams) -> Result<CallToolResult, CallToolResult> {
        let id = parse_id(&params.id)?;
        match self
            .db()
            .get_pomodoro(&id)
            .map_err(|e| failure(e.to_string()))?
        {
            Some(pomodoro) => Ok(CallToolResult::structured(row_json(&pomodoro))),
            None => Err(failure(fl!(
                "error-pomodoro-not-found",
                value = id.to_string()
            ))),
        }
    }

    fn add(&self, params: AddParams) -> Result<CallToolResult, CallToolResult> {
        let tz = TimeZone::system();
        let start = parse_instant(&params.start_time, &tz)?;
        let end = parse_instant(&params.end_time, &tz)?;
        if start >= end {
            return Err(failure(fl!("error-add-time-range")));
        }
        let id = match params.id.as_deref() {
            Some(text) => parse_id(text)?,
            None => Uuid::now_v7(),
        };
        match self
            .db()
            .add_pomodoro(&id, start, end)
            .map_err(|e| failure(e.to_string()))?
        {
            AddOutcome::Added(pomodoro) => Ok(CallToolResult::structured(row_json(&pomodoro))),
            AddOutcome::DuplicateId => Err(failure(fl!(
                "error-pomodoro-id-exists",
                value = id.to_string()
            ))),
        }
    }

    fn update(&self, params: UpdateParams) -> Result<CallToolResult, CallToolResult> {
        let id = parse_id(&params.id)?;
        if params.start_time.is_none() && params.end_time.is_none() {
            return Err(failure(fl!("error-mcp-no-update-times")));
        }
        let tz = TimeZone::system();
        let start = params
            .start_time
            .as_deref()
            .map(|t| parse_instant(t, &tz))
            .transpose()?;
        let end = params
            .end_time
            .as_deref()
            .map(|t| parse_instant(t, &tz))
            .transpose()?;

        let db = self.db();
        match db
            .update_pomodoro(&id, start, end)
            .map_err(|e| failure(e.to_string()))?
        {
            UpdateOutcome::Updated => {}
            UpdateOutcome::NotFound => {
                return Err(failure(fl!(
                    "error-pomodoro-not-found",
                    value = id.to_string()
                )));
            }
            UpdateOutcome::InvalidRange => return Err(failure(fl!("error-update-time-range"))),
        }
        match db.get_pomodoro(&id).map_err(|e| failure(e.to_string()))? {
            Some(pomodoro) => Ok(CallToolResult::structured(row_json(&pomodoro))),
            None => Err(failure(fl!(
                "error-pomodoro-not-found",
                value = id.to_string()
            ))),
        }
    }

    async fn delete(
        &self,
        peer: &Peer<RoleServer>,
        params: IdParams,
    ) -> Result<CallToolResult, CallToolResult> {
        let id = parse_id(&params.id)?;
        // The lock must not be held across the elicitation round trip.
        let existing = self
            .db()
            .get_pomodoro(&id)
            .map_err(|e| failure(e.to_string()))?;
        let Some(existing) = existing else {
            return Ok(Self::deletion_result(
                &id,
                false,
                fl!("mcp-delete-not-found", id = id.to_string()),
            ));
        };

        // Ask the user when the client can show a form. Without that, the
        // tool's destructive hint lets the host show its own approval prompt.
        if peer
            .supported_elicitation_modes()
            .contains(&ElicitationMode::Form)
        {
            let message = fl!(
                "mcp-delete-confirm",
                start = existing.start_time.as_str(),
                id = id.to_string()
            );
            match peer.elicit::<DeleteConfirmation>(message).await {
                Ok(Some(DeleteConfirmation { confirm: true })) => {}
                Ok(_) | Err(ElicitationError::UserDeclined | ElicitationError::UserCancelled) => {
                    return Ok(Self::deletion_result(
                        &id,
                        false,
                        fl!("mcp-delete-cancelled"),
                    ));
                }
                // If the confirmation could not be obtained, change nothing.
                Err(e) => return Err(failure(e.to_string())),
            }
        }

        let deleted = self
            .db()
            .delete_pomodoro(&id)
            .map_err(|e| failure(e.to_string()))?;
        Ok(Self::deletion_result(&id, deleted, String::new()))
    }

    fn timer_result(params: ShowTimerParams) -> Result<CallToolResult, CallToolResult> {
        let length = params.timer.length()?;
        let minutes = length.as_secs() / 60;
        let start = params.start.unwrap_or(false);
        let text = if start {
            fl!("mcp-timer-started", minutes = minutes)
        } else {
            fl!("mcp-timer-shown", minutes = minutes)
        };
        let mut result = CallToolResult::success(vec![ContentBlock::text(text)]);
        let mut content = json!({
            "duration_seconds": length.as_secs(),
            "start": start,
        });
        if start {
            // Lets the view ignore a result that the host replays later.
            content["requested_at_ms"] = json!(jiff::Timestamp::now().as_millisecond());
        }
        result.structured_content = Some(content);
        Ok(result)
    }

    fn begin(&self, params: TimerParams) -> Result<CallToolResult, CallToolResult> {
        let length = params.length()?;
        let pomodoro = self
            .db()
            .begin_pomodoro(length)
            .map_err(|e| failure(e.to_string()))?;
        let mut row = row_json(&pomodoro);
        row["duration_seconds"] = json!(length.as_secs());
        Ok(CallToolResult::structured(row))
    }

    fn finish(&self, params: FinishParams) -> Result<CallToolResult, CallToolResult> {
        let id = parse_id(&params.id)?;
        let outcome = self
            .db()
            .finish_pomodoro(&id, jiff::Timestamp::now(), app::FINISH_SLACK)
            .map_err(|e| failure(e.to_string()))?;
        match outcome {
            FinishOutcome::Finished(pomodoro) => {
                Ok(CallToolResult::structured(row_json(&pomodoro)))
            }
            FinishOutcome::NotFound => Err(failure(fl!(
                "error-pomodoro-not-found",
                value = id.to_string()
            ))),
            FinishOutcome::AlreadyFinished => Err(failure(fl!(
                "error-mcp-already-finished",
                value = id.to_string()
            ))),
            FinishOutcome::TooEarly(length) => {
                let minutes = length.as_secs() / 60;
                Err(failure(fl!(
                    "error-mcp-finish-too-early",
                    minutes = minutes,
                    value = id.to_string()
                )))
            }
        }
    }

    fn deletion_result(id: &Uuid, deleted: bool, note: String) -> CallToolResult {
        let mut value = json!({ "id": id.to_string(), "deleted": deleted });
        if !note.is_empty() {
            value["message"] = Value::String(note);
        }
        CallToolResult::structured(value)
    }
}
