#!/usr/bin/env bash
# Copyright 2026 Michael F. Collins, III
# Licensed under the Naked Time license. See LICENSE.md for details.
#
# Packages the Naked Time CLI as an MCP bundle (MCPB) for Claude Desktop and
# other MCPB hosts.
#
# The MCPB manifest can choose a command per operating system but not per CPU
# architecture, so one bundle is built for each Rust target.
#
# Usage: package-mcpb.sh <target> <binary> <version> <output-dir>
#
#   target      Rust target triple, e.g. aarch64-apple-darwin
#   binary      path to the (already signed) naked-time executable
#   version     release name, e.g. v1.2.3 or v1.2.3-abc1234; used in the file name
#   output-dir  directory that receives naked-time-<version>-<target>.mcpb

set -euo pipefail

if [ "$#" -ne 4 ]; then
  echo "usage: $0 <target> <binary> <version> <output-dir>" >&2
  exit 2
fi

target="$1"
binary="$2"
version="$3"
out_dir="$4"

# Pinned so that packaging is reproducible.
MCPB_VERSION="2.1.2"

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mcpb_src="$repo_root/src/cli/mcpb"

case "$target" in
  *-apple-darwin) os="darwin"; exe="naked-time" ;;
  *-windows-msvc) os="win32"; exe="naked-time.exe" ;;
  *-linux-gnu) os="linux"; exe="naked-time" ;;
  *)
    echo "error: unsupported target: $target" >&2
    exit 2
    ;;
esac

if [ ! -f "$binary" ]; then
  echo "error: binary not found: $binary" >&2
  exit 1
fi
if [ ! -f "$mcpb_src/icon.png" ]; then
  echo "error: $mcpb_src/icon.png is missing" >&2
  exit 1
fi

# The manifest version is numeric: strip the leading "v" and any "-<sha>".
manifest_version="${version#v}"
manifest_version="${manifest_version%%-*}"

mkdir -p "$out_dir"
out_dir="$(cd "$out_dir" && pwd)"
bundle="$out_dir/naked-time-${version}-${target}.mcpb"

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

mkdir -p "$stage/server"
cp "$binary" "$stage/server/$exe"
chmod 755 "$stage/server/$exe"
cp "$mcpb_src/icon.png" "$stage/icon.png"
cp "$repo_root/LICENSE.md" "$stage/LICENSE.md"

# Narrow the manifest to this bundle's OS and stamp the release version.
jq --arg version "$manifest_version" --arg os "$os" \
  '.version = $version | .compatibility.platforms = [$os]' \
  "$mcpb_src/manifest.json" > "$stage/manifest.json"

mcpb() { pnpm dlx "@anthropic-ai/mcpb@$MCPB_VERSION" "$@"; }

mcpb validate "$stage/manifest.json"
rm -f "$bundle"
mcpb pack "$stage" "$bundle"
mcpb info "$bundle"

# Smoke test: the packaged server must start and list its tools. Skipped when
# the binary cannot run on this machine, that is, when its operating system or
# CPU architecture differs from the host's. (The Windows job packages the ARM64
# binary on an x64 runner, for example.)
host_os="$(uname -s)"
case "$(uname -m)" in
  x86_64 | amd64 | AMD64) host_arch="x86_64" ;;
  arm64 | aarch64 | ARM64) host_arch="aarch64" ;;
  *) host_arch="$(uname -m)" ;;
esac
target_arch="${target%%-*}"
if [ "$host_arch" = "$target_arch" ]; then
  runnable="$os"
else
  runnable=""
fi
case "$host_os:$runnable" in
  Darwin:darwin | Linux:linux | MINGW*:win32 | MSYS*:win32 | CYGWIN*:win32)
    home="$(mktemp -d)"
    request='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"package-mcpb","version":"0"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}'
    # The server exits when stdin closes.
    reply="$(printf '%s\n' "$request" \
      | HOME="$home" USERPROFILE="$home" "$stage/server/$exe" mcp stdio)" || {
      echo "error: smoke test could not run the packaged server" >&2
      rm -rf "$home"
      exit 1
    }
    rm -rf "$home"
    tools="$(printf '%s\n' "$reply" | jq -rs '[.[] | select(.id == 2) | .result.tools[].name] | sort | join(",")')"
    expected="add_pomodoro,begin_pomodoro,delete_pomodoro,finish_pomodoro,get_pomodoro,list_pomodoros,show_pomodoro_timer,update_pomodoro"
    if [ "$tools" != "$expected" ]; then
      echo "error: smoke test listed unexpected tools: $tools" >&2
      exit 1
    fi
    echo "smoke test passed: $tools"
    ;;
  *)
    echo "skipping smoke test: cannot run $target binaries on $(uname -s) $(uname -m)"
    ;;
esac

echo "built $bundle"
