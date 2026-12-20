// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! Runs the MCP server over standard input and output or over HTTP.

use std::error::Error;
use std::future::Future;
use std::io;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use rmcp::ServiceExt;
use rmcp::transport::stdio;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use super::NakedTimeServer;
use crate::db::Database;
use crate::i18n::fl;

/// The path the HTTP transport is served at.
pub const HTTP_PATH: &str = "/mcp";

/// Serves MCP over standard input and output until the client disconnects.
/// Nothing else may write to standard output while this runs.
pub async fn serve_stdio(db: Database) -> Result<(), Box<dyn Error>> {
    let server = NakedTimeServer::new(Arc::new(Mutex::new(db)));
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}

/// The `Host` header values the HTTP transport accepts. The library only
/// accepts loopback names by default, to defeat DNS rebinding of a local
/// server. Binding elsewhere has to widen that, or every request would fail.
pub(super) fn http_config(address: std::net::SocketAddr) -> StreamableHttpServerConfig {
    let config = StreamableHttpServerConfig::default();
    let ip: IpAddr = address.ip();
    if ip.is_loopback() {
        config
    } else if ip.is_unspecified() {
        config.disable_allowed_hosts()
    } else {
        let mut hosts = config.allowed_hosts.clone();
        hosts.push(ip.to_string());
        hosts.push(address.to_string());
        config.with_allowed_hosts(hosts)
    }
}

/// Serves MCP over streamable HTTP on `listener` until `shutdown` completes.
/// Logs the address it is listening on to standard error.
pub async fn serve_http(
    db: Database,
    listener: TcpListener,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let address = listener.local_addr()?;
    let db = Arc::new(Mutex::new(db));
    let cancel = CancellationToken::new();

    let service = StreamableHttpService::new(
        move || Ok(NakedTimeServer::new(db.clone())),
        Arc::new(LocalSessionManager::default()),
        http_config(address).with_cancellation_token(cancel.child_token()),
    );
    let router = axum::Router::new().nest_service(HTTP_PATH, service);

    eprintln!(
        "{}",
        fl!(
            "mcp-http-listening",
            url = format!("http://{address}{HTTP_PATH}")
        )
    );
    if !address.ip().is_loopback() {
        eprintln!(
            "{}",
            fl!("mcp-http-no-auth-warning", address = address.to_string())
        );
    }

    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            shutdown.await;
            // Open event streams would otherwise keep the shutdown waiting.
            cancel.cancel();
        })
        .await?;
    Ok(())
}
