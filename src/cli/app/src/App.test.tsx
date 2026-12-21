// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { act, cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";

const host = vi.hoisted(() => {
  const app = {
    ontoolresult: undefined as undefined | ((result: unknown) => void),
    onhostcontextchanged: undefined,
    registerTool: vi.fn(),
    getHostContext: () => undefined,
    callServerTool: vi.fn(),
  };
  return { app, options: undefined as undefined | Record<string, any>, created: false };
});

vi.mock("@modelcontextprotocol/ext-apps/react", async () => {
  const { useState } = await import("react");
  return {
    useApp: (options: Record<string, any>) => {
      host.options = options;
      if (!host.created) {
        host.created = true;
        options.onAppCreated(host.app);
      }
      return { app: host.app, error: null };
    },
    useHostStyles: () => {},
    useViewState: (_app: unknown, initial: unknown) => useState(initial),
  };
});

const begun = { structuredContent: { id: "abc", duration_seconds: 1500 } };

afterEach(() => {
  cleanup();
  host.created = false;
  host.app.registerTool.mockReset();
  host.app.callServerTool.mockReset();
});

describe("App", () => {
  it("begins when the tool result asks to start", async () => {
    host.app.callServerTool.mockResolvedValue(begun);
    render(<App />);
    expect(host.app.callServerTool).not.toHaveBeenCalled();
    await act(async () => {
      host.app.ontoolresult!({
        content: [],
        structuredContent: { start: true, requested_at_ms: Date.now() },
      });
    });
    expect(host.app.callServerTool).toHaveBeenCalledWith({
      name: "begin_pomodoro",
      arguments: {},
    });
  });

  it("offers the host a start_pomodoro tool that starts the timer", async () => {
    host.app.callServerTool.mockResolvedValue(begun);
    render(<App />);
    expect(host.options!.capabilities).toEqual({ tools: { listChanged: true } });
    const [name, config, handler] = host.app.registerTool.mock.calls[0];
    expect(name).toBe("start_pomodoro");
    expect(config.annotations).toEqual({ readOnlyHint: false });
    let outcome: any;
    await act(async () => {
      outcome = await handler({});
    });
    expect(outcome.structuredContent).toEqual({ id: "abc", duration_seconds: 1500 });
  });
});
