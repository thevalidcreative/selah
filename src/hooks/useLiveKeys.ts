import { useCallback, useEffect } from "react";

import { actionForKey, runLiveAction, type LiveAction } from "@/lib/live";

/** Listens for service keys and clickers while the component is on screen. */
export function useLiveKeys(onAction: (action: LiveAction) => void): void {
  useEffect(() => {
    const listener = (event: KeyboardEvent) => {
      const action = actionForKey(event);
      if (action) {
        event.preventDefault();
        onAction(action);
      }
    };
    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, [onAction]);
}

/**
 * Service keys for a window on one of the screens. It can hold the keyboard
 * after someone clicks on it, so a clicker has to work there as well.
 */
export function useServiceKeys(): void {
  useLiveKeys(
    useCallback((action) => {
      void runLiveAction(action).catch(() => undefined);
    }, []),
  );
}
