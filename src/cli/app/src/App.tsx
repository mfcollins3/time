// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import type { McpUiHostContext } from "@modelcontextprotocol/ext-apps";
import { useApp, useHostStyles, useViewState } from "@modelcontextprotocol/ext-apps/react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import alarmUrl from "../../assets/alarm.mp3?inline";
import { startRequest, startTool } from "./assistant";
import { EMPTY_SAVED, PomodoroTimer, type Saved, type TimerHandle } from "./PomodoroTimer";
import { loadStrings } from "./strings";
import { durationFromResult } from "./timer";

/** A `?duration=SECONDS` override, honored only by the dev server. */
function devDuration(): number | undefined {
  if (!import.meta.env.DEV) return undefined;
  const value = Number(new URLSearchParams(location.search).get("duration"));
  return Number.isFinite(value) && value > 0 ? value : undefined;
}

export function App() {
  const strings = useMemo(() => loadStrings(), []);
  const [hostContext, setHostContext] = useState<McpUiHostContext | undefined>();

  const [request, setRequest] = useState<number | undefined>();
  const timer = useRef<TimerHandle>(null);
  // The length the assistant asked for, from the result that showed the timer.
  const [duration, setDuration] = useState<number | undefined>();

  const { app, error } = useApp({
    appInfo: { name: "Naked Time Pomodoro Timer", version: "1.0.0" },
    capabilities: { tools: { listChanged: true } },
    onAppCreated: (created) => {
      // Registered before connecting, so that no notification is missed.
      created.addEventListener("toolresult", (result) => {
        setDuration(durationFromResult(result));
        const stamp = startRequest(result, Date.now());
        if (stamp !== undefined) setRequest(stamp);
      });
      // The SDK also offers this to WebMCP agents through document.modelContext.
      created.registerTool(
        "start_pomodoro",
        {
          title: "Start Pomodoro",
          description: "Start the countdown in this Pomodoro timer now.",
          annotations: { readOnlyHint: false },
        },
        () => startTool(timer.current, strings),
      );
      created.onhostcontextchanged = (ctx) => setHostContext((prev) => ({ ...prev, ...ctx }));
    },
  });

  useEffect(() => {
    if (app) setHostContext((prev) => ({ ...app.getHostContext(), ...prev }));
  }, [app]);

  useHostStyles(app, hostContext);
  const [saved, setSaved] = useViewState<Saved>(app, EMPTY_SAVED);

  const begin = useCallback(async () => {
    const result = await app!.callServerTool({
      name: "begin_pomodoro",
      arguments: duration === undefined ? {} : { duration_minutes: duration / 60 },
    });
    const data = result.structuredContent as
      | { id?: string; duration_seconds?: number }
      | undefined;
    if (result.isError || !data?.id || !data.duration_seconds) {
      throw new Error("begin_pomodoro failed");
    }
    return { id: data.id, durationSeconds: data.duration_seconds };
  }, [app, duration]);

  const finish = useCallback(
    async (id: string) => {
      const result = await app!.callServerTool({ name: "finish_pomodoro", arguments: { id } });
      if (result.isError) throw new Error("finish_pomodoro failed");
    },
    [app],
  );

  const createAudio = useCallback(() => new Audio(alarmUrl), []);

  const insets = hostContext?.safeAreaInsets;
  const style = insets
    ? { padding: `${insets.top}px ${insets.right}px ${insets.bottom}px ${insets.left}px` }
    : undefined;

  if (error) {
    return <p className="error">{error.message}</p>;
  }
  if (!app) {
    return <p className="connecting">{strings.connecting}</p>;
  }
  return (
    <div style={style}>
      <PomodoroTimer
        ref={timer}
        startRequest={request}
        begin={begin}
        finish={finish}
        saved={saved}
        onSave={setSaved}
        strings={strings}
        createAudio={createAudio}
        durationSeconds={duration}
        durationOverride={devDuration()}
      />
    </div>
  );
}
