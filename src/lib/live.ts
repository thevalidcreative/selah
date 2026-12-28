import { presentationApi } from "@/lib/api";
import type { PresentationState, ScreenMode } from "@/types";

/** What a key or clicker button can ask for during a service. */
export type LiveAction = "next" | "previous" | "black" | "logo" | "clear";

/** The actions a button box or a pedal can have, in the order they are used. */
export const LIVE_ACTIONS: readonly { action: LiveAction; label: string }[] = [
  { action: "next", label: "Next" },
  { action: "previous", label: "Back" },
  { action: "black", label: "Black" },
  { action: "logo", label: "Logo" },
  { action: "clear", label: "Clear" },
];

/**
 * Keys during a service.
 *
 * Presentation clickers are keyboards: they send Page Down and Page Up to move,
 * and `b` or `.` for a black screen.
 */
const KEYS: Record<string, LiveAction> = {
  ArrowRight: "next",
  ArrowDown: "next",
  PageDown: "next",
  " ": "next",
  ArrowLeft: "previous",
  ArrowUp: "previous",
  PageUp: "previous",
  b: "black",
  ".": "black",
  l: "logo",
  c: "clear",
};

type KeyPress = Pick<
  KeyboardEvent,
  "key" | "repeat" | "ctrlKey" | "metaKey" | "altKey" | "target"
>;

/** Things that use the keyboard themselves, so a key there is not a command. */
const TYPING =
  "input, textarea, select, [contenteditable='true'], [role='dialog'], [role='listbox'], [role='combobox']";

/** The action for a key press, or `null` when it is not meant for the service. */
export function actionForKey(event: KeyPress): LiveAction | null {
  if (event.repeat || event.ctrlKey || event.metaKey || event.altKey) {
    return null;
  }
  const target = event.target as Partial<Element> | null;
  if (target?.closest?.(TYPING)) {
    return null;
  }
  // Space on a button someone tabbed to presses that button.
  if (event.key === " " && target?.closest?.("button, a")) {
    return null;
  }
  const key = event.key.length === 1 ? event.key.toLowerCase() : event.key;
  return KEYS[key] ?? null;
}

/** Pressing Black while the screen is black brings the slide back. */
export function toggledMode(
  current: ScreenMode,
  wanted: Exclude<ScreenMode, "normal">,
): ScreenMode {
  return current === wanted ? "normal" : wanted;
}

/**
 * Carries out an action.
 *
 * `planId` is the plan on the operator's screen: Next starts it when it is not
 * the one already running.
 */
export async function runLiveAction(
  action: LiveAction,
  planId?: string,
): Promise<PresentationState> {
  if (action === "previous") {
    return presentationApi.showPreviousItem();
  }
  const state = await presentationApi.getPresentationState();
  if (action !== "next") {
    return presentationApi.setScreenMode(toggledMode(state.mode, action));
  }
  if (planId && state.planId !== planId && state.queue.length === 0) {
    return presentationApi.showPlanSlide(planId);
  }
  return presentationApi.showNextItem();
}

/** The list with one entry moved to another place. */
export function moveItem<T>(list: readonly T[], from: number, to: number): T[] {
  const next = [...list];
  const [moved] = next.splice(from, 1);
  next.splice(to, 0, moved);
  return next;
}
