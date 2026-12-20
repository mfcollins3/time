// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! End-to-end tests: a real MCP client talks to the server over an in-memory
//! pipe, so tool schemas, annotations, results and errors are all exercised.

use std::path::Path;
use std::sync::{Arc, Mutex};

use rmcp::model::{
    CallToolRequestParams, CallToolResult, ClientCapabilities, ClientInfo, ElicitRequestParams,
    ElicitResult, ElicitationAction, Implementation,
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

#[tokio::test]
async fn the_server_advertises_five_annotated_tools() {
    let h = harness(None).await;
    let tools = h.client.list_all_tools().await.unwrap();
    let mut names: Vec<_> = tools.iter().map(|t| t.name.to_string()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "add_pomodoro",
            "delete_pomodoro",
            "get_pomodoro",
            "list_pomodoros",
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
        assert_eq!(client.list_all_tools().await.unwrap().len(), 5);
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
