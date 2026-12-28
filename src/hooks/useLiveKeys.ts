import { useEffect } from "react";

import { actionForKey, type LiveAction } from "@/lib/live";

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
