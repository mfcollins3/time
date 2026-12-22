// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createRef } from "react";
import { PomodoroTimer, EMPTY_SAVED, type Saved, type TimerHandle } from "./PomodoroTimer";
import { DEFAULT_STRINGS } from "./strings";

const TOTAL = 1500;
const T0 = Date.UTC(2026, 11, 20, 12, 0, 0);

function fakeAudio(play = vi.fn().mockResolvedValue(undefined)) {
  return { play, pause: vi.fn(), muted: false, currentTime: 0 };
}

let rerender: ReturnType<typeof render>["rerender"];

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
  ({ rerender } = render(<PomodoroTimer {...props} />));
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

  it("shows the requested length, even when it arrives after the first render", async () => {
    const { props } = setup();
    rerender(<PomodoroTimer {...props} durationSeconds={3000} />);
    expect(screen.getByRole("timer").textContent).toBe("50:00");
  });

  it("keeps a running Pomodoro's length when the requested length changes", async () => {
    const { props } = setup();
    await start();
    rerender(<PomodoroTimer {...props} durationSeconds={60} />);
    await advance(60);
    expect(screen.getByRole("timer").textContent).toBe("24:00");
    expect(props.finish).not.toHaveBeenCalled();
  });

  it("keeps a resumed Pomodoro's length when the requested length differs", async () => {
    const saved: Saved = { version: 1, id: "xyz", startedAt: T0 - 60_000, total: TOTAL };
    setup({ saved, durationSeconds: 3000 });
    expect(screen.getByRole("timer").textContent).toBe("24:00");
  });

  it("shrinks a time too long to fit inside the ring", () => {
    const { props } = setup({ durationSeconds: 999 * 60 });
    expect(screen.getByRole("timer").classList.contains("ring-time-long")).toBe(false);
    rerender(<PomodoroTimer {...props} durationSeconds={1000 * 60} />);
    expect(screen.getByRole("timer").classList.contains("ring-time-long")).toBe(true);
  });

  it("counts down the length the server returns", async () => {
    setup({
      durationSeconds: 3000,
      begin: vi.fn().mockResolvedValue({ id: "abc", durationSeconds: 3000 }),
    });
    await start();
    await advance(60);
    expect(screen.getByRole("timer").textContent).toBe("49:00");
  });

  it("uses the duration override, when given, for the ring", async () => {
    setup({ durationOverride: 60 });
    expect(screen.getByRole("timer").textContent).toBe("1:00");
  });
});

describe("PomodoroTimer started by the assistant", () => {
  const enableSound = () => screen.queryByRole("button", { name: DEFAULT_STRINGS.enableSound });

  async function setupAsync(overrides: Parameters<typeof setup>[0]) {
    let result!: ReturnType<typeof setup>;
    await act(async () => {
      result = setup(overrides);
    });
    return result;
  }

  it("starts without a click when asked to, and remembers the request", async () => {
    const { props, audio } = await setupAsync({ startRequest: 7 });
    expect(props.begin).toHaveBeenCalledTimes(1);
    expect(audio.play).not.toHaveBeenCalled();
    expect(props.onSave).toHaveBeenLastCalledWith({
      version: 1,
      id: "abc",
      startedAt: T0,
      total: TOTAL,
      lastRequest: 7,
    } satisfies Saved);
  });

  it("does not repeat a request it has already handled", async () => {
    const { props } = await setupAsync({
      startRequest: 7,
      saved: { ...EMPTY_SAVED, lastRequest: 7 },
    });
    expect(props.begin).not.toHaveBeenCalled();
  });

  it("keeps the handled request after the Pomodoro completes", async () => {
    const { props } = await setupAsync({ startRequest: 7 });
    await advance(TOTAL);
    expect(props.onSave).toHaveBeenLastCalledWith({ ...EMPTY_SAVED, lastRequest: 7 });
    expect(props.begin).toHaveBeenCalledTimes(1);
  });

  it("does not begin again while a Pomodoro is running", async () => {
    const saved: Saved = { version: 1, id: "xyz", startedAt: T0, total: TOTAL };
    const { props } = await setupAsync({ startRequest: 7, saved });
    expect(props.begin).not.toHaveBeenCalled();
  });

  it("offers to enable sound, and unlocks the audio when clicked", async () => {
    const { audio } = await setupAsync({ startRequest: 7 });
    await act(async () => {
      fireEvent.click(enableSound()!);
    });
    expect(audio.play).toHaveBeenCalledTimes(1);
    expect(audio.pause).toHaveBeenCalled();
    expect(audio.muted).toBe(false);
    expect(enableSound()).toBeNull();
    expect(screen.getByText(DEFAULT_STRINGS.soundEnabled)).toBeTruthy();
  });

  it("keeps offering to enable sound when the audio cannot be unlocked", async () => {
    const audio = fakeAudio(vi.fn().mockRejectedValue(new Error("NotAllowedError")));
    await setupAsync({
      startRequest: 7,
      createAudio: () => audio as unknown as HTMLAudioElement,
    });
    await act(async () => {
      fireEvent.click(enableSound()!);
    });
    expect(enableSound()).toBeTruthy();
  });

  it("offers to enable sound for a resumed Pomodoro", async () => {
    const saved: Saved = { version: 1, id: "xyz", startedAt: T0, total: TOTAL };
    await setupAsync({ saved });
    expect(enableSound()).toBeTruthy();
  });

  it("does not offer to enable sound after the user clicked Start", async () => {
    setup();
    await start();
    expect(enableSound()).toBeNull();
  });

  it("can be started through its handle, returning the new Pomodoro", async () => {
    const ref = createRef<TimerHandle>();
    const { props } = setup({ ref });
    let started;
    await act(async () => {
      started = await ref.current!.start();
    });
    expect(started).toEqual({ id: "abc", durationSeconds: TOTAL });
    expect(props.begin).toHaveBeenCalledTimes(1);
  });

  it("refuses a second start through its handle", async () => {
    const ref = createRef<TimerHandle>();
    const { props } = setup({ ref });
    let second: Promise<unknown>;
    await act(async () => {
      const first = ref.current!.start();
      second = ref.current!.start();
      second.catch(() => {});
      await first;
    });
    await expect(second!).rejects.toThrow(DEFAULT_STRINGS.alreadyRunning);
    expect(props.begin).toHaveBeenCalledTimes(1);
  });

  it("reports through its handle that the Pomodoro could not begin", async () => {
    const ref = createRef<TimerHandle>();
    setup({ ref, begin: vi.fn().mockRejectedValue(new Error("no")) });
    await act(async () => {
      await expect(ref.current!.start()).rejects.toThrow(DEFAULT_STRINGS.errorBegin);
    });
    expect(screen.getByRole("button", { name: "Start" })).toBeTruthy();
  });
});
