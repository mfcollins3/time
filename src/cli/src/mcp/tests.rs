// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! End-to-end tests: a real MCP client talks to the server over an in-memory
//! pipe, so tool schemas, annotations, results and errors are all exercised.

use std::path::Path;
use std::sync::{Arc, Mutex};

use jiff::{SignedDuration, Timestamp};
use rmcp::model::{
    CallToolRequestParams, CallToolResult, ClientCapabilities, ClientInfo, ElicitRequestParams,
    ElicitResult, ElicitationAction, Implementation, ReadResourceRequestParams,
};
use rmcp::service::{RequestContext, RoleClient, RunningService};
use rmcp::{ClientHandler, ErrorData as McpError, ServiceExt};
use serde_json::{Value, json};
use uuid::Uuid;

use super::NakedTimeServer;
use crate::db::{AddOutcome, Database};

/// A client that optionally supports elicitation and answers every form the
/// same way, remembering what it was asked.
#[derive(Clone)]
struct TestClient {
    /// `None`: the client does not advertise elicitation.
    answer: Option<(ElicitationAction, Option<Value>)>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl ClientHandler for TestClient {
    fn get_info(&self) -> ClientInfo {
        let builder = ClientCapabilities::builder();
        let capabilities = if self.answer.is_some() {
            builder.enable_elicitation().build()
        } else {
            builder.build()
        };
        ClientInfo::new(capabilities, Implementation::new("test-client", "0"))
    }

    async fn create_elicitation(
        &self,
        request: ElicitRequestParams,
        _context: RequestContext<RoleClient>,
    ) -> Result<ElicitResult, McpError> {
        if let ElicitRequestParams::FormElicitationParams { message, .. } = request {
            self.asked.lock().unwrap().push(message);
        }
        let (action, content) = self.answer.clone().expect("client does not elicit");
        let mut result = ElicitResult::new(action);
        if let Some(content) = content {
            result = result.with_content(content);
        }
        Ok(result)
    }
}

struct Harness {
    client: RunningService<RoleClient, TestClient>,
    db: Arc<Mutex<Database>>,
    asked: Arc<Mutex<Vec<String>>>,
}

async fn harness(answer: Option<(ElicitationAction, Option<Value>)>) -> Harness {
    let db = Arc::new(Mutex::new(Database::open(Path::new(":memory:")).unwrap()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (client_io, server_io) = tokio::io::duplex(64 * 1024);
    let server = NakedTimeServer::new(db.clone());
    tokio::spawn(async move {
        if let Ok(running) = server.serve(server_io).await {
            let _ = running.waiting().await;
        }
    });
    let client = TestClient {
        answer,
        asked: asked.clone(),
    }
    .serve(client_io)
    .await
    .unwrap();
    Harness { client, db, asked }
}

impl Harness {
    fn db(&self) -> std::sync::MutexGuard<'_, Database> {
        self.db.lock().unwrap()
    }

    async fn call(&self, tool: &'static str, args: Value) -> CallToolResult {
        let Value::Object(args) = args else {
            panic!("arguments must be an object");
        };
        self.client
            .call_tool(CallToolRequestParams::new(tool).with_arguments(args))
            .await
            .unwrap()
    }

    /// Calls a tool that must succeed and returns its structured result.
    async fn ok(&self, tool: &'static str, args: Value) -> Value {
        let result = self.call(tool, args).await;
        assert_ne!(result.is_error, Some(true), "{tool} failed: {result:?}");
        result.structured_content.expect("structured content")
    }

    /// Calls a tool that must fail and returns its error text.
    async fn err(&self, tool: &'static str, args: Value) -> String {
        let result = self.call(tool, args).await;
        assert_eq!(
            result.is_error,
            Some(true),
            "{tool} should fail: {result:?}"
        );
        serde_json::to_value(&result.content[0]).unwrap()["text"]
            .as_str()
            .unwrap()
            .to_string()
    }

    async fn add(&self, start: &str, end: &str) -> String {
        let row = self
            .ok(
                "add_pomodoro",
                json!({ "start_time": start, "end_time": end }),
            )
            .await;
        row["id"].as_str().unwrap().to_string()
    }
}

fn confirm(yes: bool) -> Option<(ElicitationAction, Option<Value>)> {
    Some((ElicitationAction::Accept, Some(json!({ "confirm": yes }))))
}

fn ids(page: &Value) -> Vec<String> {
    page["pomodoros"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["start_time"].as_str().unwrap().to_string())
        .collect()
}

const TIMER_URI: &str = "ui://naked-time/pomodoro-timer.html";

#[tokio::test]
async fn the_server_advertises_eight_annotated_tools() {
    let h = harness(None).await;
    let tools = h.client.list_all_tools().await.unwrap();
    let mut names: Vec<_> = tools.iter().map(|t| t.name.to_string()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "add_pomodoro",
            "begin_pomodoro",
            "delete_pomodoro",
            "finish_pomodoro",
            "get_pomodoro",
            "list_pomodoros",
            "show_pomodoro_timer",
            "update_pomodoro"
        ]
    );
    for tool in &tools {
        let a = tool.annotations.as_ref().expect("annotations");
        assert!(a.title.is_some(), "{} has no title", tool.name);
        assert!(a.read_only_hint.is_some(), "{} read_only", tool.name);
        assert!(a.destructive_hint.is_some(), "{} destructive", tool.name);
        assert!(tool.description.is_some(), "{} description", tool.name);
        let reads = matches!(tool.name.as_ref(), "list_pomodoros" | "get_pomodoro");
        assert_eq!(a.read_only_hint, Some(reads), "{}", tool.name);
        let destroys = tool.name == "delete_pomodoro";
        assert_eq!(a.destructive_hint, Some(destroys), "{}", tool.name);
    }
}

#[tokio::test]
async fn the_timer_tools_link_to_the_view_and_say_who_may_call_them() {
    let h = harness(None).await;
    let tools = h.client.list_all_tools().await.unwrap();
    let ui = |name: &str| -> Option<Value> {
        let tool = tools.iter().find(|t| t.name == name).unwrap();
        serde_json::to_value(&tool.meta).unwrap()["ui"]
            .clone()
            .into()
    };

    let show = ui("show_pomodoro_timer").unwrap();
    assert_eq!(show["resourceUri"], TIMER_URI);
    assert_eq!(show["visibility"], json!(["model", "app"]));
    for name in ["begin_pomodoro", "finish_pomodoro"] {
        let ui = ui(name).unwrap();
        assert_eq!(ui["resourceUri"], TIMER_URI, "{name}");
        assert_eq!(ui["visibility"], json!(["app"]), "{name}");
    }
    // The tools that are not part of the timer have no view.
    for name in ["list_pomodoros", "get_pomodoro", "add_pomodoro"] {
        let tool = tools.iter().find(|t| t.name == name).unwrap();
        assert!(tool.meta.is_none(), "{name}");
    }
}

#[tokio::test]
async fn the_timer_view_is_served_as_an_mcp_app_resource() {
    let h = harness(None).await;
    let info = h.client.peer_info().expect("initialized");
    assert!(info.capabilities.resources.is_some());

    let listed = h.client.list_all_resources().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].uri, TIMER_URI);
    assert_eq!(
        listed[0].mime_type.as_deref(),
        Some("text/html;profile=mcp-app")
    );

    let read = h
        .client
        .read_resource(ReadResourceRequestParams::new(TIMER_URI))
        .await
        .unwrap();
    assert_eq!(read.contents.len(), 1);
    let content = serde_json::to_value(&read.contents[0]).unwrap();
    assert_eq!(content["uri"], TIMER_URI);
    assert_eq!(content["mimeType"], "text/html;profile=mcp-app");
    assert_eq!(content["_meta"]["ui"]["prefersBorder"], true);
    let html = content["text"].as_str().unwrap();
    assert!(html.contains("<html"), "{}", &html[..html.len().min(200)]);
}

#[tokio::test]
async fn the_timer_view_carries_localized_strings_in_place_of_the_placeholder() {
    let h = harness(None).await;
    let read = h
        .client
        .read_resource(ReadResourceRequestParams::new(TIMER_URI))
        .await
        .unwrap();
    let content = serde_json::to_value(&read.contents[0]).unwrap();
    let html = content["text"].as_str().unwrap();

    let marker = "<script id=\"naked-time-strings\" type=\"application/json\">";
    let from = html.find(marker).expect("strings script") + marker.len();
    let json_text = &html[from..from + html[from..].find("</script>").unwrap()];
    let strings: Value = serde_json::from_str(json_text).unwrap();
    for key in [
        "start",
        "startAgain",
        "connecting",
        "starting",
        "complete",
        "recorded",
        "errorBegin",
        "errorFinish",
        "alarmBlocked",
        "timeRemaining",
        "enableSound",
        "soundEnabled",
        "alreadyRunning",
    ] {
        let text = strings[key].as_str().unwrap_or_default();
        assert!(!text.is_empty(), "missing string {key}: {strings}");
    }
    assert_eq!(strings["start"], "Start");
}

#[tokio::test]
async fn reading_an_unknown_resource_is_an_error() {
    let h = harness(None).await;
    let result = h
        .client
        .read_resource(ReadResourceRequestParams::new(
            "ui://naked-time/nothing.html",
        ))
        .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn showing_the_timer_records_nothing() {
    let h = harness(None).await;
    let shown = h.ok("show_pomodoro_timer", json!({})).await;
    assert_eq!(shown["duration_seconds"], 1500);
    let page = h.ok("list_pomodoros", json!({})).await;
    assert!(page["pomodoros"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn showing_the_timer_gives_text_for_clients_without_apps() {
    let h = harness(None).await;
    let result = h.call("show_pomodoro_timer", json!({})).await;
    let text = serde_json::to_value(&result.content[0]).unwrap()["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(text.contains("Start"), "{text}");
}

#[tokio::test]
async fn the_timer_tool_takes_an_optional_start_flag() {
    let h = harness(None).await;
    let tools = h.client.list_all_tools().await.unwrap();
    let show = tools
        .iter()
        .find(|t| t.name == "show_pomodoro_timer")
        .unwrap();
    let schema = serde_json::to_value(&show.input_schema).unwrap();
    assert!(schema["properties"]["start"].is_object(), "{schema}");
    assert!(
        !schema["required"]
            .as_array()
            .is_some_and(|r| r.iter().any(|v| v == "start")),
        "{schema}"
    );
}

#[tokio::test]
async fn asking_to_start_tells_the_view_but_the_server_records_nothing() {
    let h = harness(None).await;
    let shown = h.ok("show_pomodoro_timer", json!({ "start": true })).await;
    assert_eq!(shown["start"], true);
    assert_eq!(shown["duration_seconds"], 1500);
    let page = h.ok("list_pomodoros", json!({})).await;
    assert!(page["pomodoros"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn a_request_to_start_is_stamped_so_the_view_can_tell_a_replay() {
    let h = harness(None).await;
    let before = Timestamp::now().as_millisecond();
    let shown = h.ok("show_pomodoro_timer", json!({ "start": true })).await;
    let after = Timestamp::now().as_millisecond();
    let stamp = shown["requested_at_ms"].as_i64().expect("a stamp");
    assert!((before..=after).contains(&stamp), "{stamp}");
    let waiting = h.ok("show_pomodoro_timer", json!({})).await;
    assert_eq!(waiting["requested_at_ms"], Value::Null);
}

#[tokio::test]
async fn the_timer_waits_for_a_click_unless_asked_to_start() {
    let h = harness(None).await;
    for args in [json!({}), json!({ "start": false })] {
        let shown = h.ok("show_pomodoro_timer", args).await;
        assert_eq!(shown["start"], false);
    }
    // A client may leave the arguments out altogether.
    let result = h
        .client
        .call_tool(CallToolRequestParams::new("show_pomodoro_timer"))
        .await
        .unwrap();
    assert_eq!(result.structured_content.unwrap()["start"], false);
}

#[tokio::test]
async fn the_text_says_whether_the_timer_was_asked_to_start() {
    let h = harness(None).await;
    let text = |result: CallToolResult| {
        serde_json::to_value(&result.content[0]).unwrap()["text"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let waiting = text(h.call("show_pomodoro_timer", json!({})).await);
    let starting = text(
        h.call("show_pomodoro_timer", json!({ "start": true }))
            .await,
    );
    assert_ne!(waiting, starting);
    assert!(starting.contains("starts"), "{starting}");
}

#[tokio::test]
async fn the_instructions_tell_the_model_to_ask_the_timer_to_start() {
    let h = harness(None).await;
    let info = h.client.peer_info().expect("initialized");
    let instructions = info.instructions.clone().expect("instructions");
    assert!(
        instructions.contains("show_pomodoro_timer with `start` set to true"),
        "{instructions}"
    );
}

#[tokio::test]
async fn beginning_a_pomodoro_records_an_unfinished_one() {
    let h = harness(None).await;
    let begun = h.ok("begin_pomodoro", json!({})).await;
    assert_eq!(begun["status"], "incomplete");
    assert_eq!(begun["end_time"], Value::Null);
    assert_eq!(begun["duration_seconds"], 1500);
    let id = begun["id"].as_str().unwrap();
    let got = h.ok("get_pomodoro", json!({ "id": id })).await;
    assert_eq!(got["start_time"], begun["start_time"]);
    assert_eq!(got["status"], "incomplete");
}

#[tokio::test]
async fn finishing_straight_after_beginning_is_too_early_and_changes_nothing() {
    let h = harness(None).await;
    let begun = h.ok("begin_pomodoro", json!({})).await;
    let id = begun["id"].as_str().unwrap();

    let error = h.err("finish_pomodoro", json!({ "id": id })).await;

    assert!(error.contains("not been 25 minutes"), "{error}");
    let got = h.ok("get_pomodoro", json!({ "id": id })).await;
    assert_eq!(got["status"], "incomplete");
}

#[tokio::test]
async fn a_pomodoro_can_be_finished_once_its_time_has_passed() {
    let h = harness(None).await;
    let begun = h.ok("begin_pomodoro", json!({})).await;
    let id = begun["id"].as_str().unwrap();
    let started = Timestamp::now() - SignedDuration::from_secs(1500);
    h.db().backdate_start(&id.parse().unwrap(), started);

    let finished = h.ok("finish_pomodoro", json!({ "id": id })).await;

    assert_eq!(finished["id"], id);
    assert_eq!(finished["status"], "completed");
    assert!(finished["end_time"].is_string());
    let got = h.ok("get_pomodoro", json!({ "id": id })).await;
    assert_eq!(got["status"], "completed");
}

#[tokio::test]
async fn finishing_allows_a_few_seconds_of_clock_slack() {
    let h = harness(None).await;
    let begun = h.ok("begin_pomodoro", json!({})).await;
    let id = begun["id"].as_str().unwrap();
    let started = Timestamp::now() - SignedDuration::from_secs(1500 - 4);
    h.db().backdate_start(&id.parse().unwrap(), started);

    let finished = h.ok("finish_pomodoro", json!({ "id": id })).await;

    assert_eq!(finished["status"], "completed");
}

#[tokio::test]
async fn a_pomodoro_cannot_be_finished_twice() {
    let h = harness(None).await;
    let begun = h.ok("begin_pomodoro", json!({})).await;
    let id = begun["id"].as_str().unwrap();
    let started = Timestamp::now() - SignedDuration::from_secs(1500);
    h.db().backdate_start(&id.parse().unwrap(), started);
    h.ok("finish_pomodoro", json!({ "id": id })).await;

    let error = h.err("finish_pomodoro", json!({ "id": id })).await;

    assert!(error.contains("already finished"), "{error}");
}

#[tokio::test]
async fn finishing_reports_unknown_and_malformed_ids() {
    let h = harness(None).await;
    let unknown = Uuid::now_v7().to_string();
    let error = h.err("finish_pomodoro", json!({ "id": unknown })).await;
    assert!(error.contains(&unknown), "{error}");
    let error = h.err("finish_pomodoro", json!({ "id": "nope" })).await;
    assert!(error.contains("nope"), "{error}");
}

#[tokio::test]
async fn the_timer_defaults_to_25_minutes_without_arguments() {
    let h = harness(None).await;
    for tool in ["show_pomodoro_timer", "begin_pomodoro"] {
        let result = h
            .client
            .call_tool(CallToolRequestParams::new(tool))
            .await
            .unwrap();
        assert_eq!(
            result.structured_content.unwrap()["duration_seconds"],
            1500,
            "{tool}"
        );
    }
}

#[tokio::test]
async fn the_timer_tools_take_a_length_in_minutes() {
    let h = harness(None).await;
    for tool in ["show_pomodoro_timer", "begin_pomodoro"] {
        for (minutes, seconds) in [(1, 60), (50, 3000), (1440, 86400)] {
            let result = h.ok(tool, json!({ "duration_minutes": minutes })).await;
            assert_eq!(result["duration_seconds"], seconds, "{tool} {minutes}");
        }
    }
}

#[tokio::test]
async fn a_length_out_of_range_is_an_error_and_records_nothing() {
    let h = harness(None).await;
    for tool in ["show_pomodoro_timer", "begin_pomodoro"] {
        for minutes in [0, 1441] {
            let error = h.err(tool, json!({ "duration_minutes": minutes })).await;
            assert!(error.contains("1440"), "{error}");
        }
    }
    let page = h.ok("list_pomodoros", json!({})).await;
    assert!(page["pomodoros"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn the_timer_tools_declare_an_optional_length() {
    let h = harness(None).await;
    let tools = h.client.list_all_tools().await.unwrap();
    for name in ["show_pomodoro_timer", "begin_pomodoro"] {
        let tool = tools.iter().find(|t| t.name == name).unwrap();
        let schema = serde_json::to_value(&tool.input_schema).unwrap();
        let property = &schema["properties"]["duration_minutes"];
        assert_eq!(property["minimum"], 1, "{name} {schema}");
        assert_eq!(property["maximum"], 1440, "{name} {schema}");
        assert!(schema["required"].is_null(), "{name} {schema}");
    }
}

#[tokio::test]
async fn showing_the_timer_says_how_long_it_runs() {
    let h = harness(None).await;
    for (minutes, words) in [(1, "1 minute is"), (50, "50 minutes are")] {
        let result = h
            .call(
                "show_pomodoro_timer",
                json!({ "duration_minutes": minutes }),
            )
            .await;
        let text = serde_json::to_value(&result.content[0]).unwrap();
        let text = text["text"].as_str().unwrap();
        assert!(text.contains(words), "{text}");
    }
}

#[tokio::test]
async fn a_pomodoro_is_held_to_the_length_it_began_with() {
    let h = harness(None).await;
    for (minutes, elapsed, finishes) in [(10, 10, true), (50, 25, false), (1, 0, false)] {
        let begun = h
            .ok("begin_pomodoro", json!({ "duration_minutes": minutes }))
            .await;
        let id = begun["id"].as_str().unwrap();
        let started = Timestamp::now() - SignedDuration::from_secs(elapsed * 60);
        h.db().backdate_start(&id.parse().unwrap(), started);

        if finishes {
            let finished = h.ok("finish_pomodoro", json!({ "id": id })).await;
            assert_eq!(finished["status"], "completed");
        } else {
            let error = h.err("finish_pomodoro", json!({ "id": id })).await;
            let words = if minutes == 1 {
                "been 1 minute since".to_string()
            } else {
                format!("been {minutes} minutes since")
            };
            assert!(error.contains(&words), "{error}");
        }
    }
}

#[tokio::test]
async fn server_info_names_the_product() {
    let h = harness(None).await;
    let info = h.client.peer_info().expect("initialized");
    assert_eq!(info.server_info.name, "naked-time");
    assert!(info.instructions.as_deref().unwrap().contains("Pomodoro"));
}

#[tokio::test]
async fn add_get_update_and_list_round_trip() {
    let h = harness(None).await;
    let id = Uuid::now_v7().to_string();
    let added = h
        .ok(
            "add_pomodoro",
            json!({
                "id": id,
                "start_time": "2026-12-01T09:00:00Z",
                "end_time": "2026-12-01T09:25:00Z"
            }),
        )
        .await;
    assert_eq!(
        added,
        json!({
            "id": id,
            "start_time": "2026-12-01T09:00:00.000Z",
            "end_time": "2026-12-01T09:25:00.000Z",
            "status": "completed"
        })
    );
    assert_eq!(h.ok("get_pomodoro", json!({ "id": id })).await, added);

    let updated = h
        .ok(
            "update_pomodoro",
            json!({ "id": id, "end_time": "2026-12-01T09:30:00Z" }),
        )
        .await;
    assert_eq!(updated["start_time"], "2026-12-01T09:00:00.000Z");
    assert_eq!(updated["end_time"], "2026-12-01T09:30:00.000Z");

    let page = h.ok("list_pomodoros", json!({})).await;
    assert_eq!(page["pomodoros"], json!([updated]));
    assert_eq!(page["next_cursor"], Value::Null);
}

#[tokio::test]
async fn add_generates_a_uuid_v7_when_no_id_is_given() {
    let h = harness(None).await;
    let id = h.add("2026-12-01T09:00:00Z", "2026-12-01T09:25:00Z").await;
    assert_eq!(Uuid::parse_str(&id).unwrap().get_version_num(), 7);
}

#[tokio::test]
async fn list_filters_by_start_and_end_time() {
    let h = harness(None).await;
    for day in 1..=5 {
        h.add(
            &format!("2026-12-0{day}T09:00:00Z"),
            &format!("2026-12-0{day}T09:25:00Z"),
        )
        .await;
    }
    let page = h
        .ok(
            "list_pomodoros",
            json!({
                "start_time": "2026-12-02T00:00:00Z",
                "end_time": "2026-12-04T00:00:00Z"
            }),
        )
        .await;
    assert_eq!(
        ids(&page),
        ["2026-12-03T09:00:00.000Z", "2026-12-02T09:00:00.000Z"]
    );
}

#[tokio::test]
async fn list_pages_follow_next_cursor_until_it_is_null() {
    let h = harness(None).await;
    for day in 1..=7 {
        h.add(
            &format!("2026-12-0{day}T09:00:00Z"),
            &format!("2026-12-0{day}T09:25:00Z"),
        )
        .await;
    }
    let mut sizes = Vec::new();
    let mut all = Vec::new();
    let mut cursor = Value::Null;
    loop {
        let mut args = json!({ "limit": 3 });
        if !cursor.is_null() {
            args["cursor"] = cursor.clone();
        }
        let page = h.ok("list_pomodoros", args).await;
        sizes.push(page["pomodoros"].as_array().unwrap().len());
        all.extend(ids(&page));
        cursor = page["next_cursor"].clone();
        if cursor.is_null() {
            break;
        }
    }
    assert_eq!(sizes, [3, 3, 1]);
    let expected: Vec<String> = (1..=7)
        .rev()
        .map(|d| format!("2026-12-0{d}T09:00:00.000Z"))
        .collect();
    assert_eq!(all, expected);
}

#[tokio::test]
async fn list_uses_a_default_page_size_of_25() {
    let h = harness(None).await;
    for minute in 0..30 {
        h.add(
            &format!("2026-12-01T09:{minute:02}:00Z"),
            &format!("2026-12-01T09:{minute:02}:30Z"),
        )
        .await;
    }
    let page = h.ok("list_pomodoros", json!({})).await;
    assert_eq!(page["pomodoros"].as_array().unwrap().len(), 25);
    assert!(page["next_cursor"].is_string());
}

#[tokio::test]
async fn list_rejects_bad_arguments() {
    let h = harness(None).await;
    h.add("2026-12-01T09:00:00Z", "2026-12-01T09:25:00Z").await;
    h.add("2026-12-02T09:00:00Z", "2026-12-02T09:25:00Z").await;

    assert!(
        h.err("list_pomodoros", json!({ "limit": 0 }))
            .await
            .contains("limit")
    );
    assert!(
        h.err("list_pomodoros", json!({ "limit": 101 }))
            .await
            .contains("limit")
    );
    assert!(
        h.err("list_pomodoros", json!({ "start_time": "yesterday" }))
            .await
            .contains("yesterday")
    );
    assert!(
        h.err(
            "list_pomodoros",
            json!({ "start_time": "2026-12-05", "end_time": "2026-12-01" })
        )
        .await
        .contains("earlier")
    );
    assert!(
        h.err("list_pomodoros", json!({ "cursor": "garbage" }))
            .await
            .contains("cursor")
    );

    // A cursor is only good for the filters it was issued for.
    let first = h
        .ok(
            "list_pomodoros",
            json!({ "limit": 1, "start_time": "2026-11-01T00:00:00Z" }),
        )
        .await;
    let cursor = first["next_cursor"].clone();
    assert!(cursor.is_string());
    assert!(
        h.err("list_pomodoros", json!({ "limit": 1, "cursor": cursor }))
            .await
            .contains("different")
    );
}

#[tokio::test]
async fn tools_report_errors_instead_of_failing_the_call() {
    let h = harness(None).await;
    let id = h.add("2026-12-01T09:00:00Z", "2026-12-01T09:25:00Z").await;
    let unknown = Uuid::now_v7().to_string();

    // Unknown and malformed IDs.
    assert!(
        h.err("get_pomodoro", json!({ "id": unknown }))
            .await
            .contains(&unknown)
    );
    assert!(
        h.err("get_pomodoro", json!({ "id": "nope" }))
            .await
            .contains("UUID")
    );
    assert!(
        h.err(
            "update_pomodoro",
            json!({ "id": unknown, "end_time": "2026-12-01T10:00:00Z" })
        )
        .await
        .contains(&unknown)
    );

    // Add: bad range, bare date, bad time, duplicate ID.
    assert!(
        h.err(
            "add_pomodoro",
            json!({ "start_time": "2026-12-01T09:25:00Z", "end_time": "2026-12-01T09:00:00Z" })
        )
        .await
        .contains("earlier")
    );
    assert!(
        h.err(
            "add_pomodoro",
            json!({ "start_time": "2026-12-01", "end_time": "2026-12-01T09:00:00Z" })
        )
        .await
        .contains("2026-12-01")
    );
    assert!(
        h.err(
            "add_pomodoro",
            json!({ "start_time": "soon", "end_time": "2026-12-01T09:00:00Z" })
        )
        .await
        .contains("soon")
    );
    assert!(
        h.err(
            "add_pomodoro",
            json!({
                "id": id,
                "start_time": "2026-12-02T09:00:00Z",
                "end_time": "2026-12-02T09:25:00Z"
            })
        )
        .await
        .contains("already exists")
    );

    // Update: nothing to change, and a range that would be invalid.
    assert!(
        h.err("update_pomodoro", json!({ "id": id }))
            .await
            .contains("start_time")
    );
    assert!(
        h.err(
            "update_pomodoro",
            json!({ "id": id, "start_time": "2026-12-01T10:00:00Z" })
        )
        .await
        .contains("earlier")
    );

    // Nothing above changed the Pomodoro.
    let row = h.ok("get_pomodoro", json!({ "id": id })).await;
    assert_eq!(row["start_time"], "2026-12-01T09:00:00.000Z");
}

#[tokio::test]
async fn delete_without_elicitation_soft_deletes() {
    let h = harness(None).await;
    let keep = h.add("2026-12-01T09:00:00Z", "2026-12-01T09:25:00Z").await;
    let id = h.add("2026-12-02T09:00:00Z", "2026-12-02T09:25:00Z").await;

    let result = h.ok("delete_pomodoro", json!({ "id": id })).await;
    assert_eq!(result, json!({ "id": id, "deleted": true }));

    // Gone from reads and updates...
    let page = h.ok("list_pomodoros", json!({})).await;
    assert_eq!(page["pomodoros"].as_array().unwrap().len(), 1);
    assert_eq!(page["pomodoros"][0]["id"], keep);
    h.err("get_pomodoro", json!({ "id": id })).await;
    h.err(
        "update_pomodoro",
        json!({ "id": id, "end_time": "2026-12-02T10:00:00Z" }),
    )
    .await;

    // ...but the row is still there: its ID cannot be reused.
    let outcome =
        h.db.lock()
            .unwrap()
            .add_pomodoro(
                &Uuid::parse_str(&id).unwrap(),
                "2026-12-03T09:00:00Z".parse().unwrap(),
                "2026-12-03T09:25:00Z".parse().unwrap(),
            )
            .unwrap();
    assert_eq!(outcome, AddOutcome::DuplicateId);

    // Deleting again is not an error, and does not claim to have deleted.
    let again = h.ok("delete_pomodoro", json!({ "id": id })).await;
    assert_eq!(again["deleted"], false);
}

#[tokio::test]
async fn delete_of_an_unknown_id_reports_not_deleted_without_asking() {
    let h = harness(confirm(true)).await;
    let unknown = Uuid::now_v7().to_string();
    let result = h.ok("delete_pomodoro", json!({ "id": unknown })).await;
    assert_eq!(result["deleted"], false);
    assert!(result["message"].as_str().unwrap().contains(&unknown));
    assert!(h.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn delete_asks_for_confirmation_when_the_client_supports_it() {
    let h = harness(confirm(true)).await;
    let id = h.add("2026-12-01T09:00:00Z", "2026-12-01T09:25:00Z").await;
    let result = h.ok("delete_pomodoro", json!({ "id": id })).await;
    assert_eq!(result["deleted"], true);
    let asked = h.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].contains(&id), "{}", asked[0]);
    assert!(
        asked[0].contains("2026-12-01T09:00:00.000Z"),
        "{}",
        asked[0]
    );
}

#[tokio::test]
async fn delete_changes_nothing_unless_the_user_confirms() {
    let answers = [
        confirm(false),
        Some((ElicitationAction::Decline, None)),
        Some((ElicitationAction::Cancel, None)),
    ];
    for answer in answers {
        let h = harness(answer.clone()).await;
        let id = h.add("2026-12-01T09:00:00Z", "2026-12-01T09:25:00Z").await;
        let result = h.ok("delete_pomodoro", json!({ "id": id })).await;
        assert_eq!(result["deleted"], false, "{answer:?}");
        assert!(
            result["message"].as_str().unwrap().contains("cancelled"),
            "{answer:?}"
        );
        assert_eq!(h.asked.lock().unwrap().len(), 1);
        h.ok("get_pomodoro", json!({ "id": id })).await;
    }
}

#[test]
fn deleted_pomodoros_are_still_counted_as_taken_ids() {
    // Guards the documented behavior that IDs are never recycled.
    let db = Database::open(Path::new(":memory:")).unwrap();
    let id = Uuid::now_v7();
    let (s, e) = (
        "2026-12-01T09:00:00Z".parse().unwrap(),
        "2026-12-01T09:25:00Z".parse().unwrap(),
    );
    db.add_pomodoro(&id, s, e).unwrap();
    db.delete_pomodoro(&id).unwrap();
    assert_eq!(db.add_pomodoro(&id, s, e).unwrap(), AddOutcome::DuplicateId);
}

mod http {
    use std::net::SocketAddr;

    use rmcp::model::{CallToolRequestParams, ClientInfo};
    use rmcp::transport::StreamableHttpClientTransport;
    use tokio::net::TcpListener;
    use tokio::sync::oneshot;

    use super::*;
    use crate::mcp::transport::{HTTP_PATH, http_config, serve_http};

    #[tokio::test]
    async fn serves_tools_over_http_and_shuts_down_cleanly() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (stop, stopped) = oneshot::channel::<()>();
        let db = Database::open(Path::new(":memory:")).unwrap();
        let server = tokio::spawn(serve_http(db, listener, async move {
            let _ = stopped.await;
        }));

        let url = format!("http://{address}{HTTP_PATH}");
        let client = ClientInfo::default()
            .serve(StreamableHttpClientTransport::from_uri(url))
            .await
            .unwrap();
        assert_eq!(client.list_all_tools().await.unwrap().len(), 8);
        let added = client
            .call_tool(
                CallToolRequestParams::new("add_pomodoro").with_arguments(
                    json!({
                        "start_time": "2026-12-01T09:00:00Z",
                        "end_time": "2026-12-01T09:25:00Z"
                    })
                    .as_object()
                    .unwrap()
                    .clone(),
                ),
            )
            .await
            .unwrap();
        assert_ne!(added.is_error, Some(true));
        let listed = client
            .call_tool(CallToolRequestParams::new("list_pomodoros"))
            .await
            .unwrap();
        let page = listed.structured_content.unwrap();
        assert_eq!(page["pomodoros"].as_array().unwrap().len(), 1);

        // Shutdown completes even though the client is still connected.
        stop.send(()).unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(10), server)
            .await
            .expect("server should stop")
            .unwrap()
            .unwrap();
    }

    #[test]
    fn loopback_binds_keep_the_default_host_allow_list() {
        let config = http_config("127.0.0.1:8080".parse::<SocketAddr>().unwrap());
        assert!(config.allowed_hosts.contains(&"localhost".to_string()));
        assert!(!config.allowed_hosts.contains(&"127.0.0.1:8080".to_string()));
    }

    #[test]
    fn a_specific_non_loopback_address_is_added_to_the_allow_list() {
        let config = http_config("192.168.1.20:8080".parse::<SocketAddr>().unwrap());
        assert!(config.allowed_hosts.contains(&"192.168.1.20".to_string()));
        assert!(
            config
                .allowed_hosts
                .contains(&"192.168.1.20:8080".to_string())
        );
        assert!(config.allowed_hosts.contains(&"localhost".to_string()));
    }

    #[test]
    fn the_wildcard_address_cannot_know_its_host_names() {
        let config = http_config("0.0.0.0:8080".parse::<SocketAddr>().unwrap());
        assert!(config.allowed_hosts.is_empty());
    }
}

#[tokio::test]
async fn a_request_to_start_can_carry_a_length() {
    let h = harness(None).await;
    let args = json!({ "start": true, "duration_minutes": 50 });
    let result = h.call("show_pomodoro_timer", args).await;
    let text = serde_json::to_string(&result.content).unwrap();
    assert!(text.contains("50"), "{text}");
    let shown = result.structured_content.unwrap();
    assert_eq!(shown["start"], true);
    assert_eq!(shown["duration_seconds"], 3000);
}
