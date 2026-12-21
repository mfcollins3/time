// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { describe, expect, it, vi } from "vitest";
import { startRequest, startTool } from "./assistant";
import { DEFAULT_STRINGS } from "./strings";

const NOW = 1_800_000_000_000;

const result = (structuredContent?: Record<string, unknown>) => ({
  content: [],
  structuredContent,
});

describe("startRequest", () => {
  it("returns the stamp of a fresh request to start", () => {
    const shown = result({ start: true, requested_at_ms: NOW - 1000 });
    expect(startRequest(shown, NOW)).toBe(NOW - 1000);
  });

  it("ignores a result that does not ask to start", () => {
    expect(startRequest(result({ start: false }), NOW)).toBeUndefined();
    expect(startRequest(result(), NOW)).toBeUndefined();
    expect(startRequest(result({ start: true }), NOW)).toBeUndefined();
  });

  it("ignores a request replayed later, or stamped far in the future", () => {
    const old = result({ start: true, requested_at_ms: NOW - 61_000 });
    const early = result({ start: true, requested_at_ms: NOW + 61_000 });
    expect(startRequest(old, NOW)).toBeUndefined();
    expect(startRequest(early, NOW)).toBeUndefined();
  });
});

describe("startTool", () => {
  it("reports the Pomodoro that was started", async () => {
    const start = vi.fn().mockResolvedValue({ id: "abc", durationSeconds: 1500 });
    const outcome = await startTool({ start }, DEFAULT_STRINGS);
    expect(outcome.isError).toBeUndefined();
    expect(outcome.structuredContent).toEqual({ id: "abc", duration_seconds: 1500 });
  });

  it("returns the reason when the timer refuses", async () => {
    const start = vi.fn().mockRejectedValue(new Error(DEFAULT_STRINGS.alreadyRunning));
    const outcome = await startTool({ start }, DEFAULT_STRINGS);
    expect(outcome.isError).toBe(true);
    expect(outcome.content).toEqual([{ type: "text", text: DEFAULT_STRINGS.alreadyRunning }]);
  });

  it("is an error before the timer is ready", async () => {
    const outcome = await startTool(null, DEFAULT_STRINGS);
    expect(outcome.isError).toBe(true);
    expect(outcome.content).toEqual([{ type: "text", text: DEFAULT_STRINGS.errorBegin }]);
  });
});
