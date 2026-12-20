// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { PomodoroTimer, EMPTY_SAVED, type Saved } from "./PomodoroTimer";
import { DEFAULT_STRINGS } from "./strings";

const TOTAL = 1500;
const T0 = Date.UTC(2026, 11, 20, 12, 0, 0);

function fakeAudio(play = vi.fn().mockResolvedValue(undefined)) {
  return { play, pause: vi.fn(), muted: false, currentTime: 0 };
}

function setup(overrides: Partial<Parameters<typeof PomodoroTimer>[0]> = {}) {
  const audio = fakeAudio();
  const props = {
    begin: vi.fn().mockResolvedValue({ id: "abc", durationSeconds: TOTAL }),
    finish: vi.fn().mockResolvedValue(undefined),
    saved: EMPTY_SAVED,
    onSave: vi.fn(),
    strings: DEFAULT_STRINGS,
    createAudio: () => audio as unknown as HTMLAudioElement,
    ...overrides,
  };
  render(<PomodoroTimer {...props} />);
  return { props, audio };
}

async function advance(seconds: number) {
  await act(async () => {
    vi.advanceTimersByTime(seconds * 1000);
  });
}

async function start() {
  await act(async () => {
    fireEvent.click(screen.getByRole("button", { name: "Start" }));
  });
}

const color = () => screen.getByTestId("ring").getAttribute("data-color");

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"] });
  vi.setSystemTime(T0);
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("PomodoroTimer", () => {
  it("shows a full green ring and a Start button before starting", () => {
    const { props } = setup();
    expect(screen.getByRole("timer").textContent).toBe("25:00");
    expect(color()).toBe("success");
    expect(screen.getByRole("button", { name: "Start" })).toBeTruthy();
    expect(props.begin).not.toHaveBeenCalled();
  });

  it("begins a Pomodoro only when Start is clicked and then counts down", async () => {
    const { props } = setup();
    await start();
    expect(props.begin).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("button", { name: "Start" })).toBeNull();
    await advance(60);
    expect(screen.getByRole("timer").textContent).toBe("24:00");
  });

  it("unlocks the audio inside the click so the alarm can play later", async () => {
    const { audio } = setup();
    await start();
    expect(audio.play).toHaveBeenCalledTimes(1);
    expect(audio.muted).toBe(false);
    expect(audio.pause).toHaveBeenCalled();
  });

  it("turns yellow at 20% remaining and red at 5% remaining", async () => {
    setup();
    await start();
    await advance(1199);
    expect(screen.getByRole("timer").textContent).toBe("5:01");
    expect(color()).toBe("success");
    await advance(1);
    expect(screen.getByRole("timer").textContent).toBe("5:00");
    expect(color()).toBe("warning");
    await advance(224);
    expect(screen.getByRole("timer").textContent).toBe("1:16");
    expect(color()).toBe("warning");
    await advance(1);
    expect(screen.getByRole("timer").textContent).toBe("1:15");
    expect(color()).toBe("danger");
  });

  it("records the Pomodoro and plays the alarm when the time is up", async () => {
    const { props, audio } = setup();
    await start();
    audio.play.mockClear();
    await advance(TOTAL);
    expect(props.finish).toHaveBeenCalledTimes(1);
    expect(props.finish).toHaveBeenCalledWith("abc");
    expect(audio.play).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("timer").textContent).toBe("0:00");
    expect(screen.getByText(DEFAULT_STRINGS.complete)).toBeTruthy();
    expect(screen.getByText(DEFAULT_STRINGS.recorded)).toBeTruthy();
    expect(props.onSave).toHaveBeenLastCalledWith(EMPTY_SAVED);
  });

  it("still completes if the alarm cannot be played", async () => {
    const { props, audio } = setup();
    await start();
    audio.play.mockRejectedValue(new Error("NotAllowedError"));
    await advance(TOTAL);
    expect(props.finish).toHaveBeenCalledTimes(1);
    expect(screen.getByText(DEFAULT_STRINGS.complete)).toBeTruthy();
    expect(screen.getByText(DEFAULT_STRINGS.alarmBlocked)).toBeTruthy();
  });

  it("lets the user start another Pomodoro after completing one", async () => {
    const { props } = setup();
    await start();
    await advance(TOTAL);
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: DEFAULT_STRINGS.startAgain }));
    });
    expect(props.begin).toHaveBeenCalledTimes(2);
    expect(screen.getByRole("timer").textContent).toBe("25:00");
  });

  it("shows an error and keeps Start available when the Pomodoro cannot begin", async () => {
    const { props } = setup({ begin: vi.fn().mockRejectedValue(new Error("no")) });
    await start();
    expect(screen.getByText(DEFAULT_STRINGS.errorBegin)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Start" })).toBeTruthy();
    expect(props.onSave).not.toHaveBeenCalled();
  });

  it("shows an error when the completion cannot be recorded", async () => {
    setup({ finish: vi.fn().mockRejectedValue(new Error("no")) });
    await start();
    await advance(TOTAL);
    expect(screen.getByText(DEFAULT_STRINGS.errorFinish)).toBeTruthy();
    expect(screen.queryByText(DEFAULT_STRINGS.recorded)).toBeNull();
  });

  it("saves the running Pomodoro so the view can resume after a reload", async () => {
    const { props } = setup();
    await start();
    expect(props.onSave).toHaveBeenLastCalledWith({
      version: 1,
      id: "abc",
      startedAt: T0,
      total: TOTAL,
    } satisfies Saved);
  });

  it("resumes a saved Pomodoro without beginning a new one", async () => {
    const saved: Saved = { version: 1, id: "xyz", startedAt: T0 - 60_000, total: TOTAL };
    const { props } = setup({ saved });
    expect(props.begin).not.toHaveBeenCalled();
    expect(screen.getByRole("timer").textContent).toBe("24:00");
    await advance(1);
    expect(screen.getByRole("timer").textContent).toBe("23:59");
  });

  it("finishes a saved Pomodoro whose time ran out while the view was closed", async () => {
    const saved: Saved = { version: 1, id: "xyz", startedAt: T0 - (TOTAL + 5) * 1000, total: TOTAL };
    const { props } = setup({ saved });
    await advance(1);
    expect(props.finish).toHaveBeenCalledWith("xyz");
    expect(screen.getByText(DEFAULT_STRINGS.complete)).toBeTruthy();
  });

  it("ignores saved state from a different version", () => {
    const saved = { version: 2, id: "xyz", startedAt: T0, total: TOTAL } as unknown as Saved;
    setup({ saved });
    expect(screen.getByRole("button", { name: "Start" })).toBeTruthy();
  });

  it("uses the duration override, when given, for the ring", async () => {
    setup({ durationOverride: 60 });
    expect(screen.getByRole("timer").textContent).toBe("1:00");
  });
});
