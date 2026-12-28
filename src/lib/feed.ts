import { setClock } from "@/lib/clock";
import { webCode } from "@/lib/env";
import { EVENTS, type EventMap, type EventName } from "@/lib/events";
import type { AppSettings, PresentationState } from "@/types";

/** What the page of a phone, tablet or video program knows about the service. */
export type FeedStatus = "connecting" | "on" | "lost" | "code" | "wait";

interface News {
  version: number;
  now: number;
  live: PresentationState;
  presentation: AppSettings["presentation"];
  /** The last things said, while Selah listens. */
  said: string[];
}

type Handler = (payload: never) => void;
const handlers = new Map<EventName, Set<Handler>>();
let latest: News | undefined;

/** The same events Selah's windows get, for a page in a browser. */
export function onFeed<K extends EventName>(
  event: K,
  handler: (payload: EventMap[K]) => void,
): () => void {
  const set = handlers.get(event) ?? new Set();
  handlers.set(event, set.add(handler as Handler));
  return () => set.delete(handler as Handler);
}

function tell<K extends EventName>(event: K, payload: EventMap[K]) {
  handlers.get(event)?.forEach((handler) => handler(payload as never));
}

function spread(news: News) {
  const before = latest;
  latest = news;
  setClock(news.now);
  if (before?.version === news.version) {
    return;
  }
  if (JSON.stringify(before?.said) !== JSON.stringify(news.said)) {
    tell(EVENTS.captions, news.said);
  }
  const { current, mode, shownAt, message } = news.live;
  tell(EVENTS.presentationChanged, {
    item: current,
    mode,
    projected: true,
    shownAt,
    message,
  });
  if (
    JSON.stringify(before?.presentation) !== JSON.stringify(news.presentation)
  ) {
    tell(EVENTS.presentationSettings, news.presentation);
  }
}

/** Asks Selah, giving up when the page closes or the network went away. */
async function ask(address: string, stopped: AbortSignal): Promise<Response> {
  const request = new AbortController();
  const giveUp = () => request.abort();
  stopped.addEventListener("abort", giveUp);
  const timer = window.setTimeout(giveUp, 30_000);
  try {
    return await fetch(address, {
      headers: { "X-Selah-Code": webCode() },
      signal: request.signal,
    });
  } finally {
    window.clearTimeout(timer);
    stopped.removeEventListener("abort", giveUp);
  }
}

const pause = (ms: number) =>
  new Promise((resolve) => window.setTimeout(resolve, ms));

/**
 * Follows the service for as long as the page is open, and picks it up again
 * after the network was away. Each request waits on the computer running Selah
 * until something changes, so news arrives at once.
 */
export function followService(
  onStatus: (status: FeedStatus) => void,
): () => void {
  const stopped = new AbortController();
  void (async () => {
    while (!stopped.signal.aborted) {
      let status: FeedStatus;
      try {
        const after = latest ? `?after=${latest.version}` : "";
        const response = await ask(`/api/live${after}`, stopped.signal);
        if (response.ok) {
          spread((await response.json()) as News);
          onStatus("on");
          continue;
        }
        status =
          response.status === 401
            ? "code"
            : response.status === 429
              ? "wait"
              : "lost";
      } catch {
        status = "lost";
      }
      if (stopped.signal.aborted) {
        return;
      }
      onStatus(status);
      if (status === "code") {
        return; // Asking again needs another code.
      }
      // Selah may have been started again, which counts from the beginning.
      latest = undefined;
      await pause(status === "wait" ? 10_000 : 1500);
    }
  })();
  return () => stopped.abort();
}
