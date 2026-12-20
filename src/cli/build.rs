// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! Builds the Pomodoro timer view in `app/` into a single HTML file that the
//! MCP server embeds. Needs Node.js and pnpm.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn pnpm(app: &PathBuf, out: &PathBuf, args: &[&str]) {
    // On Windows pnpm is a `.cmd` file, which `Command` only finds via cmd.
    let mut command = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/C", "pnpm"]);
        c
    } else {
        Command::new("pnpm")
    };
    let status = command
        .args(args)
        .current_dir(app)
        .env("NAKED_TIME_APP_OUT_DIR", out)
        .status()
        .unwrap_or_else(|e| {
            panic!(
                "could not run pnpm ({e}). Building naked-time needs Node.js and pnpm to \
                 build the Pomodoro timer view in src/cli/app."
            )
        });
    assert!(
        status.success(),
        "`pnpm {}` failed in {}",
        args.join(" "),
        app.display()
    );
}

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let app = manifest.join("app");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("app");

    for path in [
        "app/src",
        "app/index.html",
        "app/package.json",
        "app/pnpm-lock.yaml",
        "app/tsconfig.json",
        "app/vite.config.ts",
        "assets/alarm.mp3",
        "build.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }

    pnpm(&app, &out, &["install", "--frozen-lockfile"]);
    pnpm(&app, &out, &["build"]);
}
