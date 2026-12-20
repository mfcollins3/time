// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! The `mcp` command: runs Naked Time as an MCP server.

use std::error::Error;
use std::net::{IpAddr, SocketAddr};

use clap::Args;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

use crate::db::Database;
use crate::i18n::fl;
use crate::mcp::transport;

#[derive(Args)]
pub struct HttpArgs {
    /// TCP port to listen on.
    #[arg(long)]
    pub port: Option<u16>,
    /// IP address to listen on.
    #[arg(long, default_value = "127.0.0.1")]
    pub host: IpAddr,
}

/// Picks the port to listen on: `--port`, then the `PORT` environment
/// variable, then 0, which asks the operating system for a free port.
pub fn resolve_port(flag: Option<u16>, env: Option<&str>) -> Result<u16, String> {
    if let Some(port) = flag {
        return Ok(port);
    }
    match env.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value
            .parse()
            .map_err(|_| fl!("error-invalid-port", value = value)),
        None => Ok(0),
    }
}

/// Serves MCP over standard input and output.
pub fn stdio() -> Result<(), Box<dyn Error>> {
    let db = Database::open_default()?;
    Runtime::new()?.block_on(transport::serve_stdio(db))
}

/// Serves MCP over HTTP until interrupted.
pub fn http(args: HttpArgs) -> Result<(), Box<dyn Error>> {
    let port = resolve_port(args.port, std::env::var("PORT").ok().as_deref())?;
    let db = Database::open_default()?;
    Runtime::new()?.block_on(async {
        let listener = TcpListener::bind(SocketAddr::new(args.host, port)).await?;
        transport::serve_http(db, listener, async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flag_wins_over_the_environment() {
        assert_eq!(resolve_port(Some(9000), Some("8765")), Ok(9000));
        assert_eq!(resolve_port(Some(0), Some("8765")), Ok(0));
    }

    #[test]
    fn the_environment_is_used_without_a_flag() {
        assert_eq!(resolve_port(None, Some("8765")), Ok(8765));
        assert_eq!(resolve_port(None, Some(" 8765\n")), Ok(8765));
    }

    #[test]
    fn a_random_port_is_requested_when_nothing_is_set() {
        assert_eq!(resolve_port(None, None), Ok(0));
        assert_eq!(resolve_port(None, Some("")), Ok(0));
        assert_eq!(resolve_port(None, Some("  ")), Ok(0));
    }

    #[test]
    fn an_invalid_environment_value_is_an_error_even_though_it_is_not_a_flag() {
        for bad in ["abc", "70000", "-1", "80.5"] {
            let error = resolve_port(None, Some(bad)).unwrap_err();
            assert!(error.contains(bad), "{error}");
        }
        // A flag makes the environment irrelevant, even if it is garbage.
        assert_eq!(resolve_port(Some(1234), Some("abc")), Ok(1234));
    }
}
