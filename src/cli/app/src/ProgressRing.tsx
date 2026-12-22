// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { ringDashOffset, type RingColor } from "./timer";

const RADIUS = 88;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

interface Props {
  /** The share of the time still left, 0 to 1. */
  fraction: number;
  color: RingColor;
  /** The time to show in the middle, e.g. `24:59`. */
  time: string;
  /** The accessible name of the time, e.g. "Time remaining". */
  label: string;
}

/** A circular progress ring with the time remaining in the middle. */
export function ProgressRing({ fraction, color, time, label }: Props) {
  return (
    <div className="ring">
      <svg viewBox="0 0 200 200" data-testid="ring" data-color={color} aria-hidden="true">
        <circle className="ring-track" cx="100" cy="100" r={RADIUS} />
        <circle
          className={`ring-progress ring-${color}`}
          cx="100"
          cy="100"
          r={RADIUS}
          strokeDasharray={CIRCUMFERENCE}
          strokeDashoffset={ringDashOffset(fraction, CIRCUMFERENCE)}
        />
      </svg>
      <span
        // Times of 1000 minutes or more need a smaller font to fit.
        className={time.length > 6 ? "ring-time ring-time-long" : "ring-time"}
        role="timer"
        aria-label={label}
      >
        {time}
      </span>
    </div>
  );
}
