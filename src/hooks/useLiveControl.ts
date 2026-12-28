import { useCallback } from "react";

import { useProjector } from "@/hooks/useProjector";
import { runLiveAction, type LiveAction } from "@/lib/live";
import type { Plan, PresentationItem } from "@/types";

/** The screen and the ways to change it, for the Live page and the remote. */
export function useLiveControl(
  plan: Plan | null,
  onError: (message: string | null) => void,
) {
  const { live, open } = useProjector();
  const planId = plan?.id;

  /** Does something to the screen, reporting any failure. */
  const attempt = useCallback(async (action: () => Promise<unknown>) => {
    try {
      await action();
      onError(null);
    } catch (e: unknown) {
      onError(e instanceof Error ? e.message : String(e));
    }
  }, [onError]);

  const act = useCallback(
    (action: LiveAction) => void attempt(() => runLiveAction(action, planId)),
    [attempt, planId],
  );

  const next: PresentationItem | undefined =
    live.queue[0] ??
    (live.planId === planId
      ? undefined
      : plan?.entries.find((entry) => !entry.problem)?.slides[0]);

  return { live, open, next, act, attempt };
}
