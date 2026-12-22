// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { describe, expect, it } from "vitest";
import {
  formatRemaining,
  remainingFraction,
  remainingSeconds,
  ringColor,
  ringDashOffset,
  durationFromResult,
} from "./timer";

describe("remainingSeconds", () => {
  it("counts down from the total", () => {
    expect(remainingSeconds(1_000, 1_000, 1500)).toBe(1500);
    expect(remainingSeconds(1_000, 61_000, 1500)).toBe(1440);
  });

  it("rounds a partial second up so 0:00 only shows when finished", () => {
    expect(remainingSeconds(0, 1, 1500)).toBe(1500);
    expect(remainingSeconds(0, 1_499_001, 1500)).toBe(1);
    expect(remainingSeconds(0, 1_500_000, 1500)).toBe(0);
  });

  it("clamps to the range 0..total", () => {
    expect(remainingSeconds(10_000, 0, 1500)).toBe(1500);
    expect(remainingSeconds(0, 9_999_999, 1500)).toBe(0);
  });
});

describe("formatRemaining", () => {
  it("formats minutes and zero-padded seconds like the CLI", () => {
    expect(formatRemaining(1500)).toBe("25:00");
    expect(formatRemaining(599)).toBe("9:59");
    expect(formatRemaining(61)).toBe("1:01");
    expect(formatRemaining(0)).toBe("0:00");
  });
});

describe("remainingFraction", () => {
  it("is remaining over total, clamped, and 0 for an empty total", () => {
    expect(remainingFraction(750, 1500)).toBe(0.5);
    expect(remainingFraction(-5, 1500)).toBe(0);
    expect(remainingFraction(2000, 1500)).toBe(1);
    expect(remainingFraction(0, 0)).toBe(0);
  });
});

describe("ringColor", () => {
  it("is success while more than 20% remains", () => {
    expect(ringColor(1)).toBe("success");
    expect(ringColor(0.2001)).toBe("success");
  });

  it("is warning at 20% down to just above 5%", () => {
    expect(ringColor(0.2)).toBe("warning");
    expect(ringColor(0.1)).toBe("warning");
    expect(ringColor(0.0501)).toBe("warning");
  });

  it("is danger at 5% or less", () => {
    expect(ringColor(0.05)).toBe("danger");
    expect(ringColor(0.01)).toBe("danger");
    expect(ringColor(0)).toBe("danger");
  });

  it("switches at exactly 5 minutes and 75 seconds of a 25 minute Pomodoro", () => {
    expect(ringColor(remainingFraction(301, 1500))).toBe("success");
    expect(ringColor(remainingFraction(300, 1500))).toBe("warning");
    expect(ringColor(remainingFraction(76, 1500))).toBe("warning");
    expect(ringColor(remainingFraction(75, 1500))).toBe("danger");
  });
});

describe("ringDashOffset", () => {
  it("is the unfilled part of the circumference", () => {
    expect(ringDashOffset(1, 100)).toBe(0);
    expect(ringDashOffset(0.25, 100)).toBe(75);
    expect(ringDashOffset(0, 100)).toBe(100);
  });
});

describe("durationFromResult", () => {
  it("reads the length from a timer tool result", () => {
    expect(durationFromResult({ structuredContent: { duration_seconds: 3000 } })).toBe(3000);
  });

  it("ignores errors and results without a positive whole length", () => {
    expect(
      durationFromResult({ isError: true, structuredContent: { duration_seconds: 3000 } }),
    ).toBeUndefined();
    expect(durationFromResult({})).toBeUndefined();
    for (const duration_seconds of [0, -60, 1.5, "60", null]) {
      expect(durationFromResult({ structuredContent: { duration_seconds } })).toBeUndefined();
    }
  });
});
