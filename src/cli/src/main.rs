// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

mod commands;
mod db;
mod i18n;
mod mcp;

use std::process::ExitCode;

use clap::builder::styling::Style;
use clap::{
    Arg, ArgAction, Command as ClapCommand, CommandFactory, FromArgMatches, Parser, Subcommand,
};

use crate::commands::mcp::HttpArgs;
use crate::commands::pomodoro::{
    AddArgs, DEFAULT_POMODORO_MINUTES, DeleteArgs, ListArgs, MAX_POMODORO_MINUTES, PurgeArgs,
    RestoreArgs, StartArgs, UpdateArgs,
};
use crate::i18n::fl;

// User-facing text is not set here. It is applied from the localized
// resources in `localized_command`.
#[derive(Parser)]
#[command(name = "naked-time", version, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(subcommand, arg_required_else_help = true)]
    Pomodoro(PomodoroCommand),
    #[command(subcommand, arg_required_else_help = true)]
    Mcp(McpCommand),
}

#[derive(Subcommand)]
enum McpCommand {
    Stdio,
    Http(HttpArgs),
}

#[derive(Subcommand)]
enum PomodoroCommand {
    Start(StartArgs),
    List(ListArgs),
    Delete(DeleteArgs),
    Restore(RestoreArgs),
    Purge(PurgeArgs),
    Update(UpdateArgs),
    Add(AddArgs),
}

/// Builds the command line definition with all text localized, including
/// clap's own help scaffolding.
fn localized_command() -> ClapCommand {
    localize(Cli::command(), true)
}

fn localize(cmd: ClapCommand, root: bool) -> ClapCommand {
    let about = match cmd.get_name() {
        "naked-time" => Some(fl!("app-about")),
        "pomodoro" => Some(fl!("cmd-pomodoro-about")),
        "mcp" => Some(fl!("cmd-mcp-about")),
        "stdio" => Some(fl!("cmd-mcp-stdio-about")),
        "http" => Some(fl!("cmd-mcp-http-about")),
        "start" => Some(fl!("cmd-pomodoro-start-about")),
        "list" => Some(fl!("cmd-pomodoro-list-about")),
        "delete" => Some(fl!("cmd-pomodoro-delete-about")),
        "restore" => Some(fl!("cmd-pomodoro-restore-about")),
        "purge" => Some(fl!("cmd-pomodoro-purge-about")),
        "update" => Some(fl!("cmd-pomodoro-update-about")),
        "add" => Some(fl!("cmd-pomodoro-add-about")),
        _ => None,
    };

    let header = Style::new().bold().underline();
    let template = format!(
        "{{about-with-newline}}\n{header}{}{header:#} {{usage}}\n\n{{all-args}}{{after-help}}",
        fl!("help-usage-heading")
    );

    let names: Vec<String> = cmd
        .get_subcommands()
        .map(|sub| sub.get_name().to_string())
        .collect();

    let mut cmd = cmd
        .disable_help_flag(true)
        .disable_help_subcommand(true)
        .subcommand_help_heading(fl!("help-commands-heading"))
        .next_help_heading(fl!("help-options-heading"))
        .subcommand_value_name(fl!("help-command-placeholder"))
        .help_template(template)
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .action(ArgAction::Help)
                .global(false)
                .help(fl!("help-flag-help")),
        );
    if let Some(about) = about {
        cmd = cmd.about(about);
    }
    if cmd.get_name() == "start" {
        cmd = cmd
            .mut_arg("duration", |a| {
                a.help(fl!(
                    "arg-duration-help",
                    default = DEFAULT_POMODORO_MINUTES,
                    max = MAX_POMODORO_MINUTES
                ))
                .value_name(fl!("arg-duration-placeholder"))
            })
            .mut_arg("format", |a| {
                a.help(fl!("arg-format-help"))
                    .value_name(fl!("arg-format-placeholder"))
            });
    }
    if cmd.get_name() == "list" {
        cmd = cmd
            .mut_arg("format", |a| {
                a.help(fl!("arg-format-help"))
                    .value_name(fl!("arg-format-placeholder"))
            })
            .mut_arg("limit", |a| {
                a.help(fl!("arg-limit-help"))
                    .value_name(fl!("arg-limit-placeholder"))
            })
            .mut_arg("start_time", |a| {
                a.help(fl!("arg-start-time-help"))
                    .value_name(fl!("arg-time-placeholder"))
            })
            .mut_arg("end_time", |a| {
                a.help(fl!("arg-end-time-help"))
                    .value_name(fl!("arg-time-placeholder"))
            })
            .mut_arg("deleted", |a| a.help(fl!("arg-deleted-help")));
    }
    if cmd.get_name() == "delete" {
        cmd = cmd.mut_arg("id", |a| {
            a.help(fl!("arg-pomodoro-id-help"))
                .value_name(fl!("arg-pomodoro-id-placeholder"))
        });
    }
    if cmd.get_name() == "restore" {
        cmd = cmd.mut_arg("id", |a| {
            a.help(fl!("arg-restore-pomodoro-id-help"))
                .value_name(fl!("arg-pomodoro-id-placeholder"))
        });
    }
    if cmd.get_name() == "purge" {
        cmd = cmd
            .mut_arg("ids", |a| {
                a.help(fl!("arg-purge-pomodoro-id-help"))
                    .value_name(fl!("arg-pomodoro-id-placeholder"))
            })
            .mut_arg("before", |a| {
                a.help(fl!("arg-purge-before-help"))
                    .value_name(fl!("arg-time-placeholder"))
            });
    }
    if cmd.get_name() == "update" {
        cmd = cmd
            .mut_arg("id", |a| {
                a.help(fl!("arg-update-pomodoro-id-help"))
                    .value_name(fl!("arg-pomodoro-id-placeholder"))
            })
            .mut_arg("start_time", |a| {
                a.help(fl!("arg-update-start-time-help"))
                    .value_name(fl!("arg-time-placeholder"))
            })
            .mut_arg("end_time", |a| {
                a.help(fl!("arg-update-end-time-help"))
                    .value_name(fl!("arg-time-placeholder"))
            });
    }
    if cmd.get_name() == "add" {
        cmd = cmd
            .mut_arg("format", |a| {
                a.help(fl!("arg-format-help"))
                    .value_name(fl!("arg-format-placeholder"))
            })
            .mut_arg("start_time", |a| {
                a.help(fl!("arg-add-start-time-help"))
                    .value_name(fl!("arg-time-placeholder"))
            })
            .mut_arg("end_time", |a| {
                a.help(fl!("arg-add-end-time-help"))
                    .value_name(fl!("arg-time-placeholder"))
            })
            .mut_arg("id", |a| {
                a.help(fl!("arg-add-pomodoro-id-help"))
                    .value_name(fl!("arg-pomodoro-id-placeholder"))
            });
    }
    if cmd.get_name() == "http" {
        cmd = cmd
            .mut_arg("port", |a| {
                a.help(fl!("arg-port-help"))
                    .value_name(fl!("arg-port-placeholder"))
            })
            .mut_arg("host", |a| {
                a.help(fl!("arg-host-help"))
                    .value_name(fl!("arg-host-placeholder"))
            });
    }
    if root {
        cmd = cmd.disable_version_flag(true).arg(
            Arg::new("version")
                .short('V')
                .long("version")
                .action(ArgAction::Version)
                .help(fl!("help-flag-version")),
        );
    }
    for name in names {
        cmd = cmd.mut_subcommand(name, |sub| localize(sub, false));
    }
    cmd
}

fn main() -> ExitCode {
    i18n::init();

    let matches = localized_command().get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    let result = match cli.command {
        Command::Pomodoro(PomodoroCommand::Start(args)) => commands::pomodoro::start(args),
        Command::Pomodoro(PomodoroCommand::List(args)) => commands::pomodoro::list(args),
        Command::Pomodoro(PomodoroCommand::Delete(args)) => commands::pomodoro::delete(args),
        Command::Pomodoro(PomodoroCommand::Restore(args)) => commands::pomodoro::restore(args),
        Command::Pomodoro(PomodoroCommand::Purge(args)) => commands::pomodoro::purge(args),
        Command::Pomodoro(PomodoroCommand::Update(args)) => commands::pomodoro::update(args),
        Command::Pomodoro(PomodoroCommand::Add(args)) => commands::pomodoro::add(args),
        Command::Mcp(McpCommand::Stdio) => commands::mcp::stdio(),
        Command::Mcp(McpCommand::Http(args)) => commands::mcp::http(args),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", fl!("error-prefix", message = error.to_string()));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn help(args: &[&str]) -> String {
        localized_command()
            .try_get_matches_from(args)
            .expect_err("help should exit early")
            .to_string()
    }

    #[test]
    fn command_definition_is_valid() {
        localized_command().debug_assert();
    }

    #[test]
    fn root_help_is_localized() {
        let text = help(&["naked-time", "--help"]);
        assert!(text.contains("Usage:"), "{text}");
        assert!(text.contains("Commands:"), "{text}");
        assert!(text.contains("Options:"), "{text}");
        assert!(text.contains("Work with Pomodoros"), "{text}");
        assert!(text.contains("Print help"), "{text}");
        assert!(text.contains("Print version"), "{text}");
        assert!(!text.contains("Print this message"), "{text}");
    }

    #[test]
    fn subcommand_help_is_localized() {
        let text = help(&["naked-time", "pomodoro", "start", "--help"]);
        assert!(text.contains("Start a Pomodoro and record it"), "{text}");
        assert!(text.contains("-d, --duration <MINUTES>"), "{text}");
        assert!(text.contains("How long the Pomodoro lasts"), "{text}");
        assert!(text.contains("from 1 to 1440 (default 25)"), "{text}");
        assert!(text.contains("--format <FORMAT>"), "{text}");
        assert!(text.contains("Print help"), "{text}");
    }

    #[test]
    fn start_arguments_parse_and_validate() {
        let parse = |args: &[&str]| {
            let command = ["naked-time", "pomodoro", "start"];
            localized_command().try_get_matches_from(command.iter().chain(args))
        };
        assert!(parse(&[]).is_ok());
        assert!(parse(&["--format", "json"]).is_ok());
        assert!(parse(&["-f", "csv"]).is_ok());
        assert!(parse(&["--format", "xml"]).is_err());
        assert!(parse(&["json"]).is_err());
        assert!(parse(&["--duration", "50"]).is_ok());
        assert!(parse(&["-d", "1", "--format", "json"]).is_ok());
        assert!(parse(&["--duration", "1440"]).is_ok());
        assert!(parse(&["--duration", "0"]).is_err());
        assert!(parse(&["--duration=-5"]).is_err());
        assert!(parse(&["--duration", "1441"]).is_err());
        assert!(parse(&["--duration", "abc"]).is_err());
        assert!(parse(&["--duration", "2.5"]).is_err());
        assert!(parse(&["--duration"]).is_err());
    }

    #[test]
    fn start_duration_defaults_and_parses() {
        let duration = |args: &[&str]| {
            let command = ["naked-time", "pomodoro", "start"];
            let matches = localized_command()
                .try_get_matches_from(command.iter().chain(args))
                .unwrap();
            let start = matches
                .subcommand_matches("pomodoro")
                .and_then(|m| m.subcommand_matches("start"))
                .unwrap();
            *start.get_one::<u64>("duration").unwrap()
        };
        assert_eq!(duration(&[]), 25);
        assert_eq!(duration(&["-d", "50"]), 50);
        assert_eq!(duration(&["--duration", "90"]), 90);
    }

    #[test]
    fn list_help_is_localized() {
        let text = help(&["naked-time", "pomodoro", "list", "--help"]);
        assert!(text.contains("most recent first"), "{text}");
        assert!(text.contains("--start-time <TIME>"), "{text}");
        assert!(text.contains("--format <FORMAT>"), "{text}");
        assert!(text.contains("--deleted"), "{text}");
        assert!(text.contains("Show only deleted Pomodoros"), "{text}");
    }

    #[test]
    fn list_arguments_parse_and_validate() {
        let parse = |args: &[&str]| localized_command().try_get_matches_from(args);
        assert!(
            parse(&[
                "naked-time",
                "pomodoro",
                "list",
                "--format",
                "csv",
                "--limit",
                "5",
                "--start-time",
                "2026-12-01"
            ])
            .is_ok()
        );
        assert!(parse(&["naked-time", "pomodoro", "list", "--deleted"]).is_ok());
        assert!(
            parse(&[
                "naked-time",
                "pomodoro",
                "list",
                "--deleted",
                "--format",
                "json",
                "--limit",
                "3"
            ])
            .is_ok()
        );
        assert!(parse(&["naked-time", "pomodoro", "list", "--deleted=maybe"]).is_err());
        assert!(parse(&["naked-time", "pomodoro", "list", "--format", "xml"]).is_err());
        assert!(parse(&["naked-time", "pomodoro", "list", "--limit", "0"]).is_err());
        assert!(
            parse(&[
                "naked-time",
                "pomodoro",
                "list",
                "--start-time",
                "yesterday"
            ])
            .is_err()
        );
    }

    #[test]
    fn add_help_is_localized() {
        let text = help(&["naked-time", "pomodoro", "add", "--help"]);
        assert!(text.contains("Record a completed Pomodoro"), "{text}");
        assert!(text.contains("--start-time <TIME>"), "{text}");
        assert!(text.contains("--end-time <TIME>"), "{text}");
        assert!(text.contains("--id <ID>"), "{text}");
        assert!(text.contains("--format <FORMAT>"), "{text}");
    }

    #[test]
    fn add_arguments_parse_and_validate() {
        let parse = |extra: &[&str]| {
            let mut args = vec!["naked-time", "pomodoro", "add"];
            args.extend_from_slice(extra);
            localized_command().try_get_matches_from(args)
        };
        let start = ["--start-time", "2026-12-01T09:00"];
        let end = ["--end-time", "2026-12-01T09:25"];
        let both = [start, end].concat();
        assert!(parse(&both).is_ok());
        assert!(parse(&[&both[..], &["--format", "json"]].concat()).is_ok());
        assert!(
            parse(&[&both[..], &["--id", "0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b"]].concat()).is_ok()
        );
        assert!(parse(&start).is_err());
        assert!(parse(&end).is_err());
        assert!(parse(&[]).is_err());
        assert!(
            parse(&[
                "--start-time",
                "2026-12-01",
                "--end-time",
                "2026-12-01T09:25"
            ])
            .is_err()
        );
        assert!(parse(&[&both[..], &["--id", "nope"]].concat()).is_err());
        assert!(parse(&[&both[..], &["--format", "xml"]].concat()).is_err());
    }

    #[test]
    fn delete_help_is_localized() {
        let text = help(&["naked-time", "pomodoro", "delete", "--help"]);
        assert!(text.contains("Delete a recorded Pomodoro"), "{text}");
        assert!(text.contains("<ID>"), "{text}");
    }

    #[test]
    fn delete_arguments_parse_and_validate() {
        let parse = |args: &[&str]| localized_command().try_get_matches_from(args);
        assert!(
            parse(&[
                "naked-time",
                "pomodoro",
                "delete",
                "0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b"
            ])
            .is_ok()
        );
        assert!(parse(&["naked-time", "pomodoro", "delete"]).is_err());
        assert!(parse(&["naked-time", "pomodoro", "delete", "nope"]).is_err());
    }

    #[test]
    fn restore_help_is_localized() {
        let text = help(&["naked-time", "pomodoro", "restore", "--help"]);
        assert!(text.contains("Restore a deleted Pomodoro"), "{text}");
        assert!(text.contains("<ID>"), "{text}");
    }

    #[test]
    fn restore_arguments_parse_and_validate() {
        let parse = |args: &[&str]| localized_command().try_get_matches_from(args);
        assert!(
            parse(&[
                "naked-time",
                "pomodoro",
                "restore",
                "0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b"
            ])
            .is_ok()
        );
        assert!(parse(&["naked-time", "pomodoro", "restore"]).is_err());
        assert!(parse(&["naked-time", "pomodoro", "restore", "nope"]).is_err());
    }

    #[test]
    fn update_help_is_localized() {
        let text = help(&["naked-time", "pomodoro", "update", "--help"]);
        assert!(text.contains("Change the start or end time"), "{text}");
        assert!(text.contains("<ID>"), "{text}");
        assert!(text.contains("--start-time <TIME>"), "{text}");
        assert!(text.contains("--end-time <TIME>"), "{text}");
    }

    #[test]
    fn update_arguments_parse_and_validate() {
        let parse = |args: &[&str]| localized_command().try_get_matches_from(args);
        let id = "0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b";
        fn with<'a>(extra: &[&'a str]) -> Vec<&'a str> {
            let mut args = vec!["naked-time", "pomodoro", "update"];
            args.extend_from_slice(extra);
            args
        }
        assert!(parse(&with(&[id, "--start-time", "2026-12-01T09:00"])).is_ok());
        assert!(parse(&with(&[id, "--end-time", "2026-12-01T09:25:00Z"])).is_ok());
        assert!(
            parse(&with(&[
                id,
                "--start-time",
                "2026-12-01T09:00",
                "--end-time",
                "2026-12-01T09:25"
            ]))
            .is_ok()
        );
        assert!(parse(&with(&[id])).is_err());
        assert!(parse(&with(&[id, "--end-time", "2026-12-01"])).is_err());
        assert!(parse(&with(&["nope", "--end-time", "2026-12-01T09:25"])).is_err());
        assert!(parse(&with(&["--end-time", "2026-12-01T09:25"])).is_err());
    }

    #[test]
    fn mcp_help_is_localized() {
        let text = help(&["naked-time", "mcp", "--help"]);
        assert!(text.contains("Model Context Protocol"), "{text}");
        assert!(text.contains("stdio"), "{text}");
        assert!(text.contains("http"), "{text}");
        let text = help(&["naked-time", "mcp", "http", "--help"]);
        assert!(text.contains("--port <PORT>"), "{text}");
        assert!(text.contains("--host <ADDRESS>"), "{text}");
        assert!(text.contains("PORT environment variable"), "{text}");
    }

    #[test]
    fn purge_help_is_localized() {
        let text = help(&["naked-time", "pomodoro", "purge", "--help"]);
        assert!(
            text.contains("Permanently remove deleted Pomodoros"),
            "{text}"
        );
        assert!(text.contains("[ID]..."), "{text}");
        assert!(text.contains("--before <TIME>"), "{text}");
        assert!(text.contains("cannot be undone"), "{text}");
    }

    #[test]
    fn purge_arguments_parse_and_validate() {
        let parse = |extra: &[&str]| {
            let mut args = vec!["naked-time", "pomodoro", "purge"];
            args.extend_from_slice(extra);
            localized_command().try_get_matches_from(args)
        };
        let a = "0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b";
        let b = "0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7c";
        assert!(parse(&[]).is_ok());
        assert!(parse(&[a]).is_ok());
        assert!(parse(&[a, b]).is_ok());
        assert!(parse(&["--before", "2026-12-01"]).is_ok());
        assert!(parse(&["--before", "2026-12-01T09:30:00Z"]).is_ok());
        assert!(parse(&["nope"]).is_err());
        assert!(parse(&["--before", "yesterday"]).is_err());
        assert!(parse(&["--before"]).is_err());
        assert!(parse(&[a, "--before", "2026-12-01"]).is_err());
    }

    #[test]
    fn mcp_requires_a_subcommand() {
        let parse = |args: &[&str]| localized_command().try_get_matches_from(args);
        assert!(parse(&["naked-time", "mcp"]).is_err());
        assert!(parse(&["naked-time", "mcp", "stdio"]).is_ok());
        assert!(parse(&["naked-time", "mcp", "carrier-pigeon"]).is_err());
    }

    #[test]
    fn the_mcpb_manifest_launches_a_command_that_parses() {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../mcpb/manifest.json")).unwrap();
        let mut args = vec!["naked-time".to_string()];
        args.extend(
            manifest["server"]["mcp_config"]["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|arg| arg.as_str().unwrap().to_string()),
        );
        assert!(localized_command().try_get_matches_from(args).is_ok());
    }

    #[test]
    fn mcp_http_arguments_parse_and_validate() {
        let parse = |extra: &[&str]| {
            let mut args = vec!["naked-time", "mcp", "http"];
            args.extend_from_slice(extra);
            localized_command().try_get_matches_from(args)
        };
        assert!(parse(&[]).is_ok());
        assert!(parse(&["--port", "8080"]).is_ok());
        assert!(parse(&["--port", "0"]).is_ok());
        assert!(parse(&["--host", "0.0.0.0", "--port", "9000"]).is_ok());
        assert!(parse(&["--host", "::1"]).is_ok());
        assert!(parse(&["--port", "abc"]).is_err());
        assert!(parse(&["--port", "70000"]).is_err());
        assert!(parse(&["--host", "nope"]).is_err());
    }
}
