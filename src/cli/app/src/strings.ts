// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

/** Every user-facing string in the view. The server injects localized values. */
export interface Strings {
  start: string;
  startAgain: string;
  connecting: string;
  starting: string;
  complete: string;
  recorded: string;
  errorBegin: string;
  errorFinish: string;
  alarmBlocked: string;
  timeRemaining: string;
  enableSound: string;
  soundEnabled: string;
  alreadyRunning: string;
}

/** English text used when the server injects nothing (tests and `vite dev`). */
export const DEFAULT_STRINGS: Strings = {
  start: "Start",
  startAgain: "Start another",
  connecting: "Connecting…",
  starting: "Starting…",
  complete: "Pomodoro complete",
  recorded: "Recorded in Naked Time.",
  errorBegin: "The Pomodoro could not be started.",
  errorFinish: "The Pomodoro could not be recorded as complete.",
  alarmBlocked: "The alarm could not be played here.",
  timeRemaining: "Time remaining",
  enableSound: "Enable sound",
  soundEnabled: "Sound is on.",
  alreadyRunning: "A Pomodoro is already running.",
};

/** Reads the JSON the server wrote into the page, over the defaults. */
export function loadStrings(doc: Document = document): Strings {
  const el = doc.getElementById("naked-time-strings");
  try {
    const injected = JSON.parse(el?.textContent ?? "{}") as Partial<Strings>;
    return { ...DEFAULT_STRINGS, ...injected };
  } catch {
    return DEFAULT_STRINGS;
  }
}
