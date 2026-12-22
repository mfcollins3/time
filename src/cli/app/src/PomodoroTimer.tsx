// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import {
  type Ref,
  useCallback,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from "react";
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
  /** The last request to start that was acted on, so it is not repeated. */
  lastRequest?: number;
};

export type Started = { id: string; durationSeconds: number };

export interface TimerHandle {
  /** Starts a Pomodoro without a click. Rejects with a message for the user. */
  start: () => Promise<Started>;
}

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
  /** The length of the next Pomodoro. */
  durationSeconds?: number;
  /** For development only: shortens the Pomodoro. */
  durationOverride?: number;
  /** A request from the assistant to start; each new value is acted on once. */
  startRequest?: number;
  ref?: Ref<TimerHandle>;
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
  durationSeconds = DEFAULT_SECONDS,
  durationOverride,
  startRequest,
  ref,
}: Props) {
  const resume = resumable(saved) ? saved : null;
  const [phase, setPhase] = useState<Phase>(resume ? "running" : "idle");
  const [id, setId] = useState<string | null>(resume?.id ?? null);
  const [startedAt, setStartedAt] = useState<number>(resume?.startedAt ?? 0);
  // The length of the Pomodoro that is running or has just completed.
  const [total, setTotal] = useState<number>(durationOverride ?? resume?.total ?? 0);
  const [now, setNow] = useState<number>(() => Date.now());
  const [error, setError] = useState<string | null>(null);
  const [recorded, setRecorded] = useState(false);
  const [alarmBlocked, setAlarmBlocked] = useState(false);
  // A resumed Pomodoro has had no click either, so its alarm may be blocked.
  const [sound, setSound] = useState<"locked" | "enabled" | null>(resume ? "locked" : null);
  const audio = useRef<HTMLAudioElement | null>(null);
  const finishing = useRef(false);
  const busy = useRef(resume !== null);
  const lastRequest = useRef(saved.lastRequest);

  const running = phase === "running";
  useEffect(() => {
    if (!running) return;
    const timer = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(timer);
  }, [running]);

  // Before a Pomodoro starts, show the length it will have.
  const planned = durationOverride ?? durationSeconds;
  const remaining =
    phase === "completed"
      ? 0
      : phase === "running"
        ? remainingSeconds(startedAt, now, total)
        : planned;

  const complete = useCallback(
    async (pomodoroId: string) => {
      if (finishing.current) return;
      finishing.current = true;
      busy.current = false;
      setPhase("completed");
      onSave({ ...EMPTY_SAVED, lastRequest: lastRequest.current });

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

  // Playing audio is only allowed once the user has interacted with the page,
  // so "play" a muted clip inside a click to unlock the alarm.
  const unlock = () => {
    const clip = createAudio();
    audio.current = clip;
    clip.muted = true;
    return Promise.resolve()
      .then(() => clip.play())
      .then(() => {
        clip.pause();
        clip.currentTime = 0;
      })
      .finally(() => {
        clip.muted = false;
      });
  };

  const start = async ({ gesture }: { gesture: boolean }): Promise<Started> => {
    if (busy.current) throw new Error(strings.alreadyRunning);
    busy.current = true;
    setError(null);
    setRecorded(false);
    setAlarmBlocked(false);
    finishing.current = false;
    setPhase("starting");

    if (gesture) {
      setSound(null);
      void unlock().catch(() => {});
    } else {
      // An element unlocked by an earlier click can still play the alarm.
      setSound(audio.current ? null : "locked");
    }

    try {
      const started = await begin();
      const startTime = Date.now();
      const length = durationOverride ?? started.durationSeconds;
      setId(started.id);
      setStartedAt(startTime);
      setTotal(length);
      setNow(startTime);
      setPhase("running");
      onSave({
        version: 1,
        id: started.id,
        startedAt: startTime,
        total: length,
        lastRequest: lastRequest.current,
      });
      return started;
    } catch {
      busy.current = false;
      setError(strings.errorBegin);
      setPhase("idle");
      throw new Error(strings.errorBegin);
    }
  };

  const enableSound = () => {
    void unlock().then(
      () => setSound("enabled"),
      () => {
        audio.current = null;
      },
    );
  };

  useImperativeHandle(ref, () => ({ start: () => start({ gesture: false }) }));

  useEffect(() => {
    if (startRequest === undefined || startRequest === lastRequest.current) return;
    lastRequest.current = startRequest;
    // A refusal or failure is already shown, or there is nothing to do.
    void start({ gesture: false }).catch(() => {});
  });

  const fraction = remainingFraction(
    remaining,
    phase === "running" || phase === "completed" ? total : planned,
  );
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
        {running && sound === "enabled" && <p>{strings.soundEnabled}</p>}
        {error && <p className="error">{error}</p>}
      </div>
      {canStart && (
        <button type="button" className="start" onClick={() => void start({ gesture: true }).catch(() => {})}>
          {phase === "completed" ? strings.startAgain : strings.start}
        </button>
      )}
      {running && sound === "locked" && (
        <button type="button" className="start" onClick={enableSound}>
          {strings.enableSound}
        </button>
      )}
      {phase === "starting" && <p>{strings.starting}</p>}
    </main>
  );
}
