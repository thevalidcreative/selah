import type { ContentPayload } from "@/types";

/** What an item holds, as a line of text for the operator. */
export function payloadSummary(payload: ContentPayload): string {
  switch (payload.kind) {
    case "media":
      return payload.path;
    case "countdown":
      return payload.until ? `Counting down to ${payload.until}` : "Counting down";
    case "loop":
      return `${payload.slides.length} taking turns`;
    default:
      return payload.text;
  }
}
