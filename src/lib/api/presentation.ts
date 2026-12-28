import { command } from "./client";
import type {
  DisplayInfo,
  Plan,
  Presentation,
  PresentationState,
  QuickResult,
  ScreenMode,
} from "../../types";
import type { Passage } from "../../types";

// --------------------------------------------------------- live projection

export function getPresentationState(): Promise<PresentationState> {
  return command<PresentationState>("get_presentation_state");
}

/**
 * Projects an already-resolved passage from the Bible repository.
 *
 * `headingSize` and `textSize` are optional per-passage overrides in CSS
 * pixels, set from the Bible screen. Omitting them keeps whatever the operator
 * saved in Settings.
 */
export function projectPassage(
  passage: Passage,
  sizes?: { headingSize?: number; textSize?: number },
): Promise<PresentationState> {
  return command<PresentationState>("project_passage", {
    request: {
      passage,
      headingSize: sizes?.headingSize ?? null,
      textSize: sizes?.textSize ?? null,
    },
  });
}

export function clearPresentation(): Promise<PresentationState> {
  return command<PresentationState>("clear_presentation");
}

// ------------------------------------------------------------- presentation window

/** Turns on every screen chosen in Settings. */
export function openPresentationWindow(): Promise<void> {
  return command<void>("open_presentation_window");
}

export function isPresentationOpen(): Promise<boolean> {
  return command<boolean>("is_presentation_open");
}

export function closePresentationWindow(): Promise<void> {
  return command<void>("close_presentation_window");
}

// ------------------------------------------------------------------ displays

export function listDisplays(): Promise<DisplayInfo[]> {
  return command<DisplayInfo[]>("list_displays");
}

// -------------------------------------------------------- saved presentations

export function listPresentations(): Promise<Presentation[]> {
  return command<Presentation[]>("list_presentations");
}

export function getPresentation(id: string): Promise<Presentation | null> {
  return command<Presentation | null>("get_presentation", { id });
}

export function createPresentation(name: string): Promise<Presentation> {
  return command<Presentation>("create_presentation", { name });
}

export function deletePresentation(id: string): Promise<void> {
  return command<void>("delete_presentation", { id });
}

export function renamePresentation(id: string, name: string): Promise<void> {
  return command<void>("rename_presentation", { id, name });
}

export function duplicatePresentation(id: string): Promise<Presentation> {
  return command<Presentation>("duplicate_presentation", { id });
}

export function reorderPresentationItems(
  presentationId: string,
  itemIds: string[],
): Promise<void> {
  return command<void>("reorder_presentation_items", {
    presentationId,
    itemIds,
  });
}

export function addPresentationItem(
  presentationId: string,
  type: string,
  payload: string,
): Promise<void> {
  return command<void>("add_presentation_item", {
    request: { presentationId, type, payload },
  });
}

/**
 * Replaces the content of an item inside a saved presentation.
 *
 * The row keeps its place in the list; only its content changes, which is what
 * makes the Edit button in the items table possible.
 */
export function updatePresentationItem(
  request: {
    presentationId: string;
    itemId: string;
    /** `text`, `scripture` or `announcement` — the projector styles by kind. */
    type: string;
    payload: string;
  },
): Promise<void> {
  return command<void>("update_presentation_item", { request });
}

export function removePresentationItem(
  presentationId: string,
  itemId: string,
): Promise<void> {
  return command<void>("remove_presentation_item", {
    presentationId,
    itemId,
  });
}

// ------------------------------------------------- showing saved content

/** A plan opened out into slides. */
export function getPlan(id: string): Promise<Plan> {
  return command<Plan>("get_plan", { id });
}

/** Shows one slide of a plan (the first when none is named). */
export function showPlanSlide(
  planId: string,
  slideId?: string,
): Promise<PresentationState> {
  return command<PresentationState>("show_plan_slide", {
    planId,
    slideId: slideId ?? null,
  });
}

/** Shows something straight away without adding it to a plan. */
export function showPayload(
  type: string,
  payload: string,
): Promise<PresentationState> {
  return command<PresentationState>("show_payload", { type, payload });
}

export function setScreenMode(mode: ScreenMode): Promise<PresentationState> {
  return command<PresentationState>("set_screen_mode", { mode });
}

/** Finds songs, Bible passages and media from one box. */
export function quickSearch(query: string): Promise<QuickResult[]> {
  return command<QuickResult[]>("quick_search", { query });
}

/** Moves to the next item in the presentation being shown. */
export function showNextItem(): Promise<PresentationState> {
  return command<PresentationState>("show_next_item");
}

/** Returns to the previous item in the presentation being shown. */
export function showPreviousItem(): Promise<PresentationState> {
  return command<PresentationState>("show_previous_item");
}

/** Lays a line over the screen; empty words take it away. */
export function setScreenMessage(
  text: string,
  seconds?: number,
): Promise<PresentationState> {
  return command<PresentationState>("set_screen_message", {
    text,
    seconds: seconds ?? null,
  });
}

/** Shows a line to whoever is on the stage; empty words take it away. */
export function setStageMessage(text: string): Promise<void> {
  return command<void>("set_stage_message", { text });
}

/** Gives the speaker this long; without a time the clock goes away. */
export function setStageTimer(seconds?: number): Promise<void> {
  return command<void>("set_stage_timer", { seconds: seconds ?? null });
}

/** Chooses how one plan item looks; no theme follows Settings. */
export function setPresentationItemTheme(
  presentationId: string,
  itemId: string,
  themeId?: string,
): Promise<void> {
  return command<void>("set_presentation_item_theme", {
    presentationId,
    itemId,
    themeId: themeId ?? null,
  });
}
