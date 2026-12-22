// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

/** Which host ring color to use for the remaining time. */
export type RingColor = "success" | "warning" | "danger";

/** Whole seconds left, rounded up, so "0:00" is only shown once time is up. */
export function remainingSeconds(
  startedAtMs: number,
  nowMs: number,
  totalSeconds: number,
): number {
  const elapsedMs = Math.max(0, nowMs - startedAtMs);
  const remaining = Math.ceil((totalSeconds * 1000 - elapsedMs) / 1000);
  return Math.min(totalSeconds, Math.max(0, remaining));
}

/** Formats seconds as `m:ss`, the same as the CLI countdown. */
export function formatRemaining(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

/** The share of the Pomodoro still left, from 0 to 1. */
export function remainingFraction(remaining: number, total: number): number {
  if (total <= 0) return 0;
  return Math.min(1, Math.max(0, remaining / total));
}

/** Green, then yellow at 20% remaining, then red at 5% remaining. */
export function ringColor(fraction: number): RingColor {
  if (fraction <= 0.05) return "danger";
  if (fraction <= 0.2) return "warning";
  return "success";
}

/** The `stroke-dashoffset` that leaves `fraction` of the ring drawn. */
export function ringDashOffset(fraction: number, circumference: number): number {
  return circumference * (1 - fraction);
}

/** The Pomodoro length in a timer tool result, if it has a usable one. */
export function durationFromResult(result: {
  isError?: boolean;
  structuredContent?: unknown;
}): number | undefined {
  if (result.isError) return undefined;
  const data = result.structuredContent as { duration_seconds?: unknown } | undefined;
  const seconds = data?.duration_seconds;
  return typeof seconds === "number" && Number.isInteger(seconds) && seconds > 0
    ? seconds
    : undefined;
}
