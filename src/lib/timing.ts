import type { ContentPayload } from "@/types";

type Countdown = Extract<ContentPayload, { kind: "countdown" }>;
type Loop = Extract<ContentPayload, { kind: "loop" }>;

const HALF_DAY = 12 * 60 * 60 * 1000;

/** When a countdown shown at `shownAt` reaches zero. */
export function countdownEnd(payload: Countdown, shownAt: number): number {
  if (!payload.until) {
    return shownAt + (payload.seconds ?? 0) * 1000;
  }
  const [hours, minutes] = payload.until.split(":").map(Number);
  const end = new Date(shownAt);
  end.setHours(hours, minutes, 0, 0);
  // Shown at 23:50 for midnight: that is tomorrow, not this morning.
  if (shownAt - end.getTime() > HALF_DAY) {
    end.setDate(end.getDate() + 1);
  }
  return end.getTime();
}

/** Time left as people read it: `4:59`, `1:02:03`. */
export function formatLeft(ms: number): string {
  const total = Math.max(0, Math.ceil(ms / 1000));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const pad = (value: number) => String(value).padStart(2, "0");
  return hours > 0
    ? `${hours}:${pad(minutes)}:${pad(total % 60)}`
    : `${minutes}:${pad(total % 60)}`;
}

/** Which slide of a loop is up `elapsed` milliseconds after it started. */
export function loopIndex(payload: Loop, elapsed: number): number {
  const turns = Math.floor(
    Math.max(0, elapsed) / (Math.max(1, payload.seconds) * 1000),
  );
  return turns % Math.max(1, payload.slides.length);
}
