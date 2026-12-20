// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! A Model Context Protocol (MCP) server that exposes the Pomodoro database.

mod tools;
pub mod transport;

#[cfg(test)]
mod tests;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::{Implementation, ServerCapabilities, ServerInfo};
use rmcp::{ServerHandler, tool_handler};

use crate::db::Database;

const INSTRUCTIONS: &str = "Naked Time records Pomodoros: 25-minute focus sessions. \
Use list_pomodoros to browse them (newest first, paged with a cursor), get_pomodoro to \
read one, add_pomodoro to record a finished one, update_pomodoro to change its times, and \
delete_pomodoro to remove one. Times are returned as UTC ISO-8601 timestamps.";

/// The MCP server. It is cheap to clone: every clone shares one database
/// connection, which is how the HTTP transport gives each session a handler.
#[derive(Clone)]
pub struct NakedTimeServer {
    db: Arc<Mutex<Database>>,
    tool_router: ToolRouter<Self>,
}

impl NakedTimeServer {
    pub fn new(db: Arc<Mutex<Database>>) -> Self {
        Self {
            db,
            tool_router: Self::tool_router(),
        }
    }

    /// Locks the database. A panic in another tool call cannot leave the
    /// connection in a bad state, so a poisoned lock is still usable.
    fn db(&self) -> MutexGuard<'_, Database> {
        self.db.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for NakedTimeServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("naked-time", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}
