import { useCallback, useEffect, useState } from "react";

import { presentationApi } from "@/lib/api";
import { EVENTS, useTauriEvent } from "@/lib/events";
import type { PresentationState } from "@/types";

const EMPTY: PresentationState = {
  queue: [],
  history: [],
  mode: "normal",
  shownAt: 0,
  stage: {},
};

/** What is on the congregation's screen, kept up to date. */
export function useProjector(): { live: PresentationState; open: boolean } {
  const [live, setLive] = useState<PresentationState>(EMPTY);
  const [open, setOpen] = useState(false);

  const refresh = useCallback(() => {
    presentationApi
      .getPresentationState()
      .then(setLive)
      .catch(() => undefined);
    presentationApi
      .isPresentationOpen()
      .then(setOpen)
      .catch(() => undefined);
  }, []);

  useEffect(refresh, [refresh]);
  useTauriEvent(EVENTS.presentationChanged, refresh);
  useTauriEvent(EVENTS.presentationDisplayOpened, () => setOpen(true));
  useTauriEvent(EVENTS.presentationDisplayClosed, () => setOpen(false));

  return { live, open };
}
