import { describe, expect, it } from "vitest";

import { lowerThirdLines, slideWords } from "./slide";

describe("lowerThirdLines", () => {
  it("leaves short words alone", () => {
    expect(lowerThirdLines("one\ntwo")).toBe("one\ntwo");
  });

  it("puts the lines of a verse next to each other", () => {
    expect(lowerThirdLines("one\ntwo\n\nthree\nfour\nfive")).toBe(
      "one / two\nthree / four\nfive",
    );
  });
});

describe("slideWords", () => {
  it("reads the time left on a countdown", () => {
    const payload = { kind: "countdown", seconds: 90, thenNext: false } as const;
    expect(slideWords({ payload }, 1000, 31_000)?.text).toBe("1:00");
  });

  it("follows a loop to the notice that is up", () => {
    const slides = ["first", "second"].map((text) => ({
      kind: "text" as const,
      text,
    }));
    const payload = { kind: "loop" as const, title: "", seconds: 5, slides };
    expect(slideWords({ payload }, 0, 6000)?.text).toBe("second");
  });

  it("finds no words in a picture", () => {
    expect(
      slideWords({ payload: { kind: "media", path: "/a.png" } }, 0, 0),
    ).toBeUndefined();
  });
});
