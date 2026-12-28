import { useNow } from "@/hooks/useNow";
import type { ScreenMessage } from "@/types";

/** The message on the screen, or `undefined` once its time is up. */
export function useMessage(
  message: ScreenMessage | null | undefined,
): ScreenMessage | undefined {
  const now = useNow(!!message?.untilMs, 500);
  return message && (!message.untilMs || now < message.untilMs)
    ? message
    : undefined;
}
