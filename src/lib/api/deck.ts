import { command } from "./client";

/** The words of one slide, when its picture could not be drawn. */
export interface SlideWords {
  heading?: string | null;
  text: string;
}

/** A PowerPoint or PDF the operator chose. */
export interface ChosenDeck {
  id: string;
  title: string;
  /** The PDF to draw, or absent when only the words could be read. */
  pdf?: string | null;
  words: SlideWords[];
}

/** Asks for a file; `null` when the operator cancelled. */
export function chooseDeck(): Promise<ChosenDeck | null> {
  return command<ChosenDeck | null>("choose_deck");
}

/** Keeps the picture of one page (base64 JPEG) and returns its path. */
export function saveDeckPage(
  id: string,
  page: number,
  image: string,
): Promise<string> {
  return command<string>("save_deck_page", { id, page, image });
}

/** Tidies up after an import; `keep` is false when it did not work out. */
export function finishDeck(id: string, keep: boolean): Promise<void> {
  return command<void>("finish_deck", { id, keep });
}
