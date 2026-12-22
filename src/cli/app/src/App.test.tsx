// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";

type Listener = (result: unknown) => void;

const host = vi.hoisted(() => {
  const listeners = new Map<string, Listener>();
  const app = {
    addEventListener: (event: string, listener: Listener) => listeners.set(event, listener),
    registerTool: vi.fn(),
    getHostContext: () => undefined,
    callServerTool: vi.fn(),
  };
  return { listeners, app, options: undefined as undefined | Record<string, any> };
});

vi.mock("@modelcontextprotocol/ext-apps/react", async () => {
  const { useState } = await import("react");
  return {
    useApp: (options: Record<string, any>) => {
      host.options = options;
      useState(() => options.onAppCreated(host.app));
      return { app: host.app, error: null };
    },
    useHostStyles: () => {},
    useViewState: (_app: unknown, initial: unknown) => useState(initial),
  };
});

beforeEach(() => {
  host.listeners.clear();
  host.app.registerTool.mockReset();
  host.app.callServerTool.mockReset();
  host.app.callServerTool.mockResolvedValue({
    structuredContent: { id: "abc", duration_seconds: 3000 },
  });
  vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue(undefined);
  vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

async function start() {
  await act(async () => {
    fireEvent.click(screen.getByRole("button", { name: "Start" }));
  });
}

describe("App", () => {
  it("shows the requested length and begins a Pomodoro of that length", async () => {
    render(<App />);
    act(() => host.listeners.get("toolresult")!({ structuredContent: { duration_seconds: 3000 } }));
    expect(screen.getByRole("timer").textContent).toBe("50:00");
    await start();
    expect(host.app.callServerTool).toHaveBeenCalledWith({
      name: "begin_pomodoro",
      arguments: { duration_minutes: 50 },
    });
  });

  it("leaves the length to the server when the host sends no tool result", async () => {
    render(<App />);
    expect(screen.getByRole("timer").textContent).toBe("25:00");
    await start();
    expect(host.app.callServerTool).toHaveBeenCalledWith({
      name: "begin_pomodoro",
      arguments: {},
    });
  });

  it("starts another Pomodoro of the same length", async () => {
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
    render(<App />);
    act(() => host.listeners.get("toolresult")!({ structuredContent: { duration_seconds: 3000 } }));
    await start();
    await act(async () => {
      vi.advanceTimersByTime(3000 * 1000);
    });
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Start another" }));
    });
    expect(screen.getByRole("timer").textContent).toBe("50:00");
    expect(host.app.callServerTool).toHaveBeenLastCalledWith({
      name: "begin_pomodoro",
      arguments: { duration_minutes: 50 },
    });
    vi.useRealTimers();
  });

  it("begins when the tool result asks to start", async () => {
    render(<App />);
    expect(host.app.callServerTool).not.toHaveBeenCalled();
    await act(async () => {
      host.listeners.get("toolresult")!({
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
    render(<App />);
    expect(host.options!.capabilities).toEqual({ tools: { listChanged: true } });
    const [name, config, handler] = host.app.registerTool.mock.calls[0];
    expect(name).toBe("start_pomodoro");
    expect(config.annotations).toEqual({ readOnlyHint: false });
    let outcome: any;
    await act(async () => {
      outcome = await handler({});
    });
    expect(outcome.structuredContent).toEqual({ id: "abc", duration_seconds: 3000 });
  });

  it("begins at the requested length when the result also asks to start", async () => {
    render(<App />);
    await act(async () => {
      host.listeners.get("toolresult")!({
        structuredContent: { start: true, requested_at_ms: Date.now(), duration_seconds: 3000 },
      });
    });
    expect(host.app.callServerTool).toHaveBeenCalledExactlyOnceWith({
      name: "begin_pomodoro",
      arguments: { duration_minutes: 50 },
    });
    expect(screen.getByRole("timer").textContent).toBe("50:00");
  });

  it("does not name a length in the start_pomodoro tool description", () => {
    render(<App />);
    const [, config] = host.app.registerTool.mock.calls[0];
    expect(config.description).toBe("Start the countdown in this Pomodoro timer now.");
  });
});
