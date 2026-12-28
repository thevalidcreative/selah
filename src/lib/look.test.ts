import { describe, expect, it } from "vitest";

import { hasDarkWords, lookFor, STANDARD_LOOK } from "@/lib/look";
import type { PresentationItem, Theme } from "@/types";

const theme = (id: string): Theme => ({ ...STANDARD_LOOK, id, name: id });
const settings = {
  ...STANDARD_LOOK,
  themes: [theme("songs"), theme("special")],
  songThemeId: "songs",
};
const song = (themeId?: string) =>
  ({
    themeId,
    payload: { kind: "song", title: "", text: "", index: 1, total: 1 },
  }) as PresentationItem;

describe("lookFor", () => {
  it("prefers the item's theme, then its kind, then the standard look", () => {
    expect(lookFor(song("special"), settings)).toBe(settings.themes[1]);
    expect(lookFor(song(), settings)).toBe(settings.themes[0]);
    expect(lookFor(null, settings)).toBe(settings);
  });

  it("passes over a theme that was deleted", () => {
    expect(lookFor(song("gone"), settings)).toBe(settings.themes[0]);
  });
});

it("keeps words white over a picture, whatever the colour behind it", () => {
  const pale = { ...STANDARD_LOOK, background: "#ffffff" };
  expect(hasDarkWords(pale)).toBe(true);
  expect(hasDarkWords({ ...pale, backgroundFile: "/a.jpg" })).toBe(false);
});
