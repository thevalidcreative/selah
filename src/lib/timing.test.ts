import { describe, expect, it } from "vitest";

import { countdownEnd, formatLeft, loopIndex } from "@/lib/timing";

const at = (hours: number, minutes: number, day = 4) =>
  new Date(2026, 0, day, hours, minutes).getTime();

describe("countdownEnd", () => {
  it("counts a length from when it was shown", () => {
    expect(
      countdownEnd({ kind: "countdown", seconds: 300, thenNext: false }, 1000),
    ).toBe(301_000);
  });

  it("counts to a time of day, past midnight when need be", () => {
    const until = (time: string) =>
      ({ kind: "countdown", until: time, thenNext: false }) as const;
    expect(countdownEnd(until("09:30"), at(9, 0))).toBe(at(9, 30));
    expect(countdownEnd(until("00:00"), at(23, 50))).toBe(at(0, 0, 5));
    // Already gone: it stays at zero instead of waiting for tomorrow.
    expect(countdownEnd(until("09:30"), at(9, 35))).toBe(at(9, 30));
  });
});

it("formats time left", () => {
  expect(formatLeft(299_100)).toBe("5:00");
  expect(formatLeft(9_000)).toBe("0:09");
  expect(formatLeft(3_723_000)).toBe("1:02:03");
  expect(formatLeft(-50)).toBe("0:00");
});

it("takes turns around a loop", () => {
  const loop = {
    kind: "loop" as const,
    title: "",
    seconds: 5,
    slides: [
      { kind: "text" as const, text: "a" },
      { kind: "text" as const, text: "b" },
    ],
  };
  expect([0, 4_999, 5_000, 10_000].map((ms) => loopIndex(loop, ms))).toEqual([
    0, 0, 1, 0,
  ]);
});
