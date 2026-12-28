import { useEffect, useState } from "react";

import { clockNow } from "@/lib/clock";

/** The current time, kept fresh while `running`. */
export function useNow(running: boolean, everyMs = 200): number {
  const [now, setNow] = useState(clockNow);

  useEffect(() => {
    if (!running) {
      return undefined;
    }
    setNow(clockNow());
    const timer = window.setInterval(() => setNow(clockNow()), everyMs);
    return () => window.clearInterval(timer);
  }, [running, everyMs]);

  return now;
}
