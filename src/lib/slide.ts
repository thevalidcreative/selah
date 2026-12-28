import { clockNow } from "@/lib/clock";
import { countdownEnd, formatLeft, loopIndex } from "@/lib/timing";
import type { PresentationItem } from "@/types";

/** The words of a slide, for places that do not draw it as it is projected. */
export interface SlideWords {
  heading?: string;
  /** Which part of a song this is. */
  part?: string;
  text: string;
  /** The same words in a second language. */
  second?: string;
}

/** What a slide says right now, or `undefined` when it has no words. */
export function slideWords(
  item: Pick<PresentationItem, "payload">,
  shownAt: number,
  now = clockNow(),
): SlideWords | undefined {
  const { payload } = item;
  switch (payload.kind) {
    case "song":
      return {
        heading: payload.title,
        part: payload.label,
        text: payload.text,
        second: payload.second,
      };
    case "scripture":
      return {
        heading: payload.heading || payload.reference,
        text: payload.text,
        second: payload.second,
      };
    case "text":
      return { heading: payload.heading, text: payload.text };
    case "countdown":
      return {
        heading: payload.heading,
        text: formatLeft(countdownEnd(payload, shownAt) - now),
      };
    case "loop": {
      const slide = payload.slides[loopIndex(payload, now - shownAt)];
      return slide && slideWords({ payload: slide }, shownAt, now);
    }
    case "media":
      return undefined;
  }
}

/** Whether a slide says something else as time goes by. */
export function changesByItself(
  item: Pick<PresentationItem, "payload"> | undefined,
): boolean {
  return item?.payload.kind === "countdown" || item?.payload.kind === "loop";
}

/**
 * Words set for the bottom of a picture, where there is only room for two or
 * three lines: the lines of a longer verse are put next to each other.
 */
export function lowerThirdLines(text: string): string {
  const lines = text
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);
  if (lines.length <= 2) {
    return lines.join("\n");
  }
  const pairs: string[] = [];
  for (let at = 0; at < lines.length; at += 2) {
    pairs.push(lines.slice(at, at + 2).join(" / "));
  }
  return pairs.join("\n");
}
