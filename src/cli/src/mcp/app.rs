// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! The Pomodoro timer MCP App: the view served to the host and the metadata
//! that links tools to it.

use jiff::SignedDuration;
use rmcp::ErrorData as McpError;
use rmcp::model::{ListResourcesResult, Meta, ReadResourceResult, Resource, ResourceContents};
use serde_json::{Value, json};

use crate::commands::pomodoro::POMODORO_SECONDS;
use crate::i18n::fl;

/// The URI of the timer view, which the timer tools name in `_meta.ui`.
pub const TIMER_URI: &str = "ui://naked-time/pomodoro-timer.html";

/// The MIME type that marks an HTML resource as an MCP App view.
pub const MCP_APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// How much earlier than a full Pomodoro the view may finish it. The view and
/// the server keep time separately, so a little slack avoids rejecting a
/// Pomodoro that really ran its whole length.
const FINISH_SLACK: SignedDuration = SignedDuration::from_secs(5);

/// The page built from `app/`, with a placeholder for the localized strings.
const TIMER_HTML: &str = include_str!(concat!(env!("OUT_DIR"), "/app/index.html"));

/// The element in [`TIMER_HTML`] that the localized strings replace.
const STRINGS_PLACEHOLDER: &str =
    r#"<script id="naked-time-strings" type="application/json">{}</script>"#;

/// The length of a Pomodoro, which the view counts down.
pub fn duration() -> SignedDuration {
    SignedDuration::from_secs(POMODORO_SECONDS as i64)
}

/// The shortest time that must pass before a Pomodoro can be finished.
pub fn minimum() -> SignedDuration {
    duration() - FINISH_SLACK
}

/// `_meta` for a tool that is part of the timer. `visibility` lists who may
/// call it: `"model"`, `"app"`, or both.
pub fn ui_meta(visibility: &[&str]) -> Meta {
    let Value::Object(map) = json!({
        "ui": { "resourceUri": TIMER_URI, "visibility": visibility }
    }) else {
        unreachable!("the value is an object literal");
    };
    Meta(map)
}

/// Meta for a tool that the model and the view may both call.
pub fn model_and_app() -> Meta {
    ui_meta(&["model", "app"])
}

/// Meta for a tool that only the view calls.
pub fn app_only() -> Meta {
    ui_meta(&["app"])
}

fn view_meta() -> Meta {
    let Value::Object(map) = json!({ "ui": { "prefersBorder": true } }) else {
        unreachable!("the value is an object literal");
    };
    Meta(map)
}

pub fn list() -> ListResourcesResult {
    ListResourcesResult::with_all_items(vec![
        Resource::new(TIMER_URI, "pomodoro-timer")
            .with_title(fl!("mcp-timer-title"))
            .with_description(fl!("mcp-timer-description"))
            .with_mime_type(MCP_APP_MIME_TYPE)
            .with_meta(view_meta()),
    ])
}

pub fn read(uri: &str) -> Result<ReadResourceResult, McpError> {
    if uri != TIMER_URI {
        return Err(McpError::resource_not_found(
            format!("Unknown resource: {uri}"),
            Some(json!({ "uri": uri })),
        ));
    }
    Ok(ReadResourceResult::new(vec![
        ResourceContents::text(timer_html(), TIMER_URI)
            .with_mime_type(MCP_APP_MIME_TYPE)
            .with_meta(view_meta()),
    ]))
}

/// The localized strings for the view, keyed as the view expects.
fn strings() -> Value {
    json!({
        "start": fl!("app-start"),
        "startAgain": fl!("app-start-again"),
        "connecting": fl!("app-connecting"),
        "starting": fl!("app-starting"),
        "complete": fl!("app-complete"),
        "recorded": fl!("app-recorded"),
        "errorBegin": fl!("app-error-begin"),
        "errorFinish": fl!("app-error-finish"),
        "alarmBlocked": fl!("app-alarm-blocked"),
        "timeRemaining": fl!("app-time-remaining"),
        "enableSound": fl!("app-enable-sound"),
        "soundEnabled": fl!("app-sound-enabled"),
        "alreadyRunning": fl!("app-already-running"),
    })
}

/// The view with the localized strings written into it. `<` is escaped so no
/// string can end the script element early.
fn timer_html() -> String {
    let json = strings().to_string().replace('<', "\\u003c");
    TIMER_HTML.replacen(
        STRINGS_PLACEHOLDER,
        &format!(r#"<script id="naked-time-strings" type="application/json">{json}</script>"#),
        1,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_has_the_placeholder_for_strings() {
        assert!(TIMER_HTML.contains(STRINGS_PLACEHOLDER));
    }

    #[test]
    fn the_view_plays_the_alarm_from_the_embedded_asset() {
        // The alarm is inlined as a data URL, so the page needs no network.
        assert!(TIMER_HTML.contains("data:audio/mpeg;base64,"));
    }

    #[test]
    fn strings_are_written_into_the_page_and_the_placeholder_is_gone() {
        let html = timer_html();
        assert!(!html.contains(STRINGS_PLACEHOLDER));
        assert!(html.contains(r#""start":"Start""#));
    }

    #[test]
    fn a_pomodoro_may_finish_five_seconds_early() {
        assert_eq!(duration(), SignedDuration::from_secs(1500));
        assert_eq!(minimum(), SignedDuration::from_secs(1495));
    }

    #[test]
    fn tool_meta_names_the_view_and_the_visibility() {
        let both = serde_json::to_value(model_and_app()).unwrap();
        assert_eq!(both["ui"]["resourceUri"], TIMER_URI);
        assert_eq!(both["ui"]["visibility"], json!(["model", "app"]));
        let app = serde_json::to_value(app_only()).unwrap();
        assert_eq!(app["ui"]["visibility"], json!(["app"]));
    }

    #[test]
    fn reading_another_uri_is_resource_not_found() {
        let error = read("ui://naked-time/other.html").unwrap_err();
        assert!(error.message.contains("other.html"));
    }
}
