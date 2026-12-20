// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! Keeps the MCP bundle (MCPB) manifest in step with the code it describes.

use std::collections::BTreeSet;

use serde_json::Value;

use super::NakedTimeServer;

fn manifest() -> Value {
    serde_json::from_str(include_str!("../../mcpb/manifest.json"))
        .expect("mcpb/manifest.json is valid JSON")
}

#[test]
fn the_manifest_version_matches_the_crate_version() {
    assert_eq!(manifest()["version"], env!("CARGO_PKG_VERSION"));
}

#[test]
fn the_manifest_lists_exactly_the_tools_the_server_offers() {
    let manifest = manifest();
    let listed: BTreeSet<String> = manifest["tools"]
        .as_array()
        .expect("tools is an array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool has a name").to_string())
        .collect();
    let offered: BTreeSet<String> = NakedTimeServer::tool_router()
        .list_all()
        .into_iter()
        .map(|tool| tool.name.to_string())
        .collect();
    assert_eq!(listed, offered);
    assert_eq!(manifest["tools_generated"], false);
}

#[test]
fn the_manifest_launches_the_binary_as_a_stdio_server() {
    let manifest = manifest();
    let server = &manifest["server"];
    assert_eq!(manifest["manifest_version"], "0.3");
    assert_eq!(server["type"], "binary");
    assert_eq!(server["entry_point"], "server/naked-time");
    assert_eq!(
        server["mcp_config"]["args"],
        serde_json::json!(["mcp", "stdio"])
    );
    assert_eq!(
        server["mcp_config"]["command"],
        "${__dirname}/server/naked-time"
    );
    assert_eq!(
        server["mcp_config"]["platform_overrides"]["win32"]["command"],
        "${__dirname}/server/naked-time.exe"
    );
}
