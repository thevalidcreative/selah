import { useCallback, useEffect, useRef, useState } from "react";

import { presentationApi } from "@/lib/api";
import { EVENTS, useTauriEvent } from "@/lib/events";
import type { Plan, Presentation } from "@/types";

/** Remembers the open plan while the operator moves between screens. */
const LAST_PLAN = "selah.plan";

/** The saved plans and the one being worked on. */
export function usePlans(onError: (message: string | null) => void) {
  const [plans, setPlans] = useState<Presentation[]>([]);
  const [planId, setPlanId] = useState<string | undefined>(
    () => localStorage.getItem(LAST_PLAN) ?? undefined,
  );
  const [plan, setPlan] = useState<Plan | null>(null);
  const [loaded, setLoaded] = useState(false);
  const wanted = useRef(planId);

  const select = useCallback((id: string | undefined) => {
    wanted.current = id;
    setPlanId(id);
    if (id) {
      localStorage.setItem(LAST_PLAN, id);
    } else {
      localStorage.removeItem(LAST_PLAN);
    }
  }, []);

  /** Reads the list and the open plan again. */
  const refresh = useCallback(async () => {
    try {
      const list = await presentationApi.listPresentations();
      setPlans(list);
      if (!list.some((item) => item.id === wanted.current)) {
        select(list[0]?.id);
      }
      const id = wanted.current;
      const next = id ? await presentationApi.getPlan(id) : null;
      // The operator may have picked another plan while this one was loading.
      if (wanted.current === id) {
        setPlan(next);
      }
    } catch (e: unknown) {
      onError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoaded(true);
    }
  }, [onError, select]);

  useEffect(() => {
    void refresh();
  }, [refresh, planId]);

  useTauriEvent(EVENTS.libraryChanged, () => void refresh());

  /** Runs a change, then shows the result or says what went wrong. */
  const run = useCallback(
    async <T>(change: () => Promise<T>): Promise<T | undefined> => {
      try {
        const result = await change();
        onError(null);
        return result;
      } catch (e: unknown) {
        onError(e instanceof Error ? e.message : String(e));
        return undefined;
      } finally {
        await refresh();
      }
    },
    [onError, refresh],
  );

  const reorder = useCallback(
    (entries: Plan["entries"]) => {
      if (!plan) {
        return;
      }
      // Show the new order at once; the saved one follows.
      setPlan({ ...plan, entries });
      void run(() =>
        presentationApi.reorderPresentationItems(
          plan.id,
          entries.map((entry) => entry.itemId),
        ),
      );
    },
    [plan, run],
  );

  return { plans, plan, loaded, select, refresh, run, reorder };
}
