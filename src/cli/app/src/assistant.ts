// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

/** How the assistant starts the timer: a tool result, or the view's own tool. */

import type { CallToolResult } from "@modelcontextprotocol/client";
import type { TimerHandle } from "./PomodoroTimer";
import type { Strings } from "./strings";

/** A host may replay an old result, for example in a reopened conversation. */
const FRESH_MS = 60_000;

/** The stamp of the request to start in `result`, if it has one that is fresh. */
export function startRequest(
  result: { structuredContent?: unknown },
  now: number,
): number | undefined {
  const data = result.structuredContent as
    | { start?: boolean; requested_at_ms?: number }
    | undefined;
  const stamp = data?.requested_at_ms;
  if (data?.start !== true || typeof stamp !== "number") return undefined;
  return Math.abs(now - stamp) <= FRESH_MS ? stamp : undefined;
}

/** The body of the `start_pomodoro` tool. */
export async function startTool(
  timer: TimerHandle | null,
  strings: Strings,
): Promise<CallToolResult> {
  try {
    if (!timer) throw new Error(strings.errorBegin);
    const { id, durationSeconds } = await timer.start();
    const content = { id, duration_seconds: durationSeconds };
    return {
      content: [{ type: "text", text: JSON.stringify(content) }],
      structuredContent: content,
    };
  } catch (error) {
    return { isError: true, content: [{ type: "text", text: (error as Error).message }] };
  }
}
