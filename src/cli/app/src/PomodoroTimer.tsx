// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { useCallback, useEffect, useRef, useState } from "react";
import { ProgressRing } from "./ProgressRing";
import type { Strings } from "./strings";
import {
  formatRemaining,
  remainingFraction,
  remainingSeconds,
  ringColor,
} from "./timer";

/** The length of a Pomodoro until the server says otherwise. */
export const DEFAULT_SECONDS = 25 * 60;

/** What the host keeps for the view so a reload can resume a Pomodoro. */
export type Saved = {
  version: 1;
  id: string | null;
  startedAt: number | null;
  total: number | null;
};

export const EMPTY_SAVED: Saved = { version: 1, id: null, startedAt: null, total: null };

type Phase = "idle" | "starting" | "running" | "completed";

interface Props {
  /** Records a Pomodoro starting now. */
  begin: () => Promise<{ id: string; durationSeconds: number }>;
  /** Records that the Pomodoro `id` finished. */
  finish: (id: string) => Promise<void>;
  saved: Saved;
  onSave: (saved: Saved) => void;
  strings: Strings;
  createAudio: () => HTMLAudioElement;
  /** For development only: shortens the Pomodoro. */
  durationOverride?: number;
}

function resumable(saved: Saved): saved is Saved & { id: string; startedAt: number; total: number } {
  return saved.version === 1 && saved.id !== null && saved.startedAt !== null && saved.total !== null;
}

export function PomodoroTimer({
  begin,
  finish,
  saved,
  onSave,
  strings,
  createAudio,
  durationOverride,
}: Props) {
  const resume = resumable(saved) ? saved : null;
  const [phase, setPhase] = useState<Phase>(resume ? "running" : "idle");
  const [id, setId] = useState<string | null>(resume?.id ?? null);
  const [startedAt, setStartedAt] = useState<number>(resume?.startedAt ?? 0);
  const [total, setTotal] = useState<number>(
    durationOverride ?? resume?.total ?? DEFAULT_SECONDS,
  );
  const [now, setNow] = useState<number>(() => Date.now());
  const [error, setError] = useState<string | null>(null);
  const [recorded, setRecorded] = useState(false);
  const [alarmBlocked, setAlarmBlocked] = useState(false);
  const audio = useRef<HTMLAudioElement | null>(null);
  const finishing = useRef(false);

  const running = phase === "running";
  useEffect(() => {
    if (!running) return;
    const timer = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(timer);
  }, [running]);

  const remaining =
    phase === "completed"
      ? 0
      : phase === "running"
        ? remainingSeconds(startedAt, now, total)
        : total;

  const complete = useCallback(
    async (pomodoroId: string) => {
      if (finishing.current) return;
      finishing.current = true;
      setPhase("completed");
      onSave(EMPTY_SAVED);

      // Play the alarm at once; recording the Pomodoro can take a moment.
      const alarm = audio.current ?? createAudio();
      try {
        alarm.currentTime = 0;
        await alarm.play();
      } catch {
        setAlarmBlocked(true);
      }

      try {
        await finish(pomodoroId);
        setRecorded(true);
      } catch {
        setError(strings.errorFinish);
      }
    },
    [createAudio, finish, onSave, strings.errorFinish],
  );

  useEffect(() => {
    if (phase === "running" && id !== null && remaining === 0) {
      void complete(id);
    }
  }, [phase, id, remaining, complete]);

  const start = async () => {
    setError(null);
    setRecorded(false);
    setAlarmBlocked(false);
    finishing.current = false;
    setPhase("starting");

    // Playing audio is only allowed once the user has interacted with the
    // page, so "play" a muted clip now, inside the click, to unlock the alarm.
    const unlock = createAudio();
    audio.current = unlock;
    unlock.muted = true;
    void Promise.resolve()
      .then(() => unlock.play())
      .then(() => {
        unlock.pause();
        unlock.currentTime = 0;
      })
      .catch(() => {})
      .finally(() => {
        unlock.muted = false;
      });

    try {
      const started = await begin();
      const startTime = Date.now();
      const length = durationOverride ?? started.durationSeconds;
      setId(started.id);
      setStartedAt(startTime);
      setTotal(length);
      setNow(startTime);
      setPhase("running");
      onSave({ version: 1, id: started.id, startedAt: startTime, total: length });
    } catch {
      setError(strings.errorBegin);
      setPhase("idle");
    }
  };

  const fraction = remainingFraction(remaining, total);
  const canStart = phase === "idle" || phase === "completed";

  return (
    <main className="timer">
      <ProgressRing
        fraction={fraction}
        color={ringColor(fraction)}
        time={formatRemaining(remaining)}
        label={strings.timeRemaining}
      />
      <div className="messages" role="status">
        {phase === "completed" && <p className="complete">{strings.complete}</p>}
        {recorded && <p>{strings.recorded}</p>}
        {alarmBlocked && <p>{strings.alarmBlocked}</p>}
        {error && <p className="error">{error}</p>}
      </div>
      {canStart && (
        <button type="button" className="start" onClick={() => void start()}>
          {phase === "completed" ? strings.startAgain : strings.start}
        </button>
      )}
      {phase === "starting" && <p>{strings.starting}</p>}
    </main>
  );
}
