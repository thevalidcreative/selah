/**
 * Typed helpers around Tauri's event system.
 *
 * Event names mirror `src-tauri/src/events.rs`. The presentation window uses
 * the same helpers as the operator UI.
 */

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";

import { inApp } from "@/lib/env";
import { onFeed } from "@/lib/feed";

import type {
  AppSettings,
  AudioCaptureState,
  DetectionEvent,
  MediaPlaybackCommand,
  MediaPlaybackState,
  PresentationChangedEvent,
  PresentationDisplayEvent,
  SpeechLevelEvent,
  Transcript,
} from "../types";

export const EVENTS = {
  audioStarted: "audio://started",
  audioStopped: "audio://stopped",
  speechStarted: "speech://started",
  speechStopped: "speech://stopped",
  speechLevel: "speech://level",
  speechError: "speech://error",
  speechTranscript: "speech://transcript",
  contentDetected: "content://detected",
  /** Songs or plans came in from another computer. */
  libraryChanged: "library://changed",
  /** A button on a MIDI device was pressed; the payload names it. */
  midiHeard: "midi://heard",
  presentationChanged: "presentation://changed",
  presentationSettings: "presentation://settings",
  /** Only for pages in a browser: the last things said. */
  captions: "speech://captions",
  presentationDisplayOpened: "presentation://display-opened",
  presentationDisplayClosed: "presentation://display-closed",
  mediaPlayback: "media://playback",
  mediaPlaybackState: "media://playback-state",
} as const;

export type EventMap = {
  [EVENTS.audioStarted]: AudioCaptureState;
  [EVENTS.audioStopped]: undefined;
  [EVENTS.speechStarted]: undefined;
  [EVENTS.speechStopped]: undefined;
  [EVENTS.speechLevel]: SpeechLevelEvent;
  [EVENTS.speechError]: string;
  [EVENTS.speechTranscript]: Transcript;
  [EVENTS.contentDetected]: DetectionEvent;
  [EVENTS.libraryChanged]: undefined;
  [EVENTS.midiHeard]: string;
  [EVENTS.presentationChanged]: PresentationChangedEvent;
  [EVENTS.presentationSettings]: AppSettings["presentation"];
  [EVENTS.captions]: string[];
  [EVENTS.presentationDisplayOpened]: PresentationDisplayEvent;
  [EVENTS.presentationDisplayClosed]: PresentationDisplayEvent;
  [EVENTS.mediaPlayback]: MediaPlaybackCommand;
  [EVENTS.mediaPlaybackState]: MediaPlaybackState;
};

export type EventName = (typeof EVENTS)[keyof typeof EVENTS];

/**
 * React hook: subscribe to a Tauri event for the lifetime of the component. In
 * a browser the same events come over the network.
 * The handler is kept in a ref so it always sees fresh state without
 * re-subscribing on every render.
 */
export function useTauriEvent<K extends EventName>(
  event: K,
  handler: (payload: EventMap[K]) => void,
): void {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    if (!inApp) {
      return onFeed(event, (payload) => handlerRef.current(payload));
    }
    let unlisten: UnlistenFn | undefined;
    let disposed = false;
    listen<unknown>(event, (e) => {
      handlerRef.current(e.payload as EventMap[K]);
    }).then((fn) => {
      if (disposed) {
        fn();
        return;
      }
      unlisten = fn;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [event]);
}
