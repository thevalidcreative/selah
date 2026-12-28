import { deckApi } from "@/lib/api";
import type { ChosenDeck } from "@/lib/api/deck";
import { mediaUrl } from "@/lib/media";

/** The size pages are drawn at: sharp on a full HD screen. */
const WIDTH = 1920;
const HEIGHT = 1080;

/** More pages than this is a book chosen by mistake. */
const MAX_PAGES = 400;

/** An imported file as a plan item. */
export interface ImportedDeck {
  payload: string;
  /** True when only the words could be brought in. */
  wordsOnly: boolean;
}

/**
 * Brings in a PowerPoint or PDF chosen by the operator.
 *
 * Every page becomes a picture, so it looks the same on any screen whether or
 * not its fonts are installed. Resolves `null` when nothing was chosen.
 */
export async function importDeck(
  onProgress: (message: string) => void,
): Promise<ImportedDeck | null> {
  onProgress("Opening the file…");
  const deck = await deckApi.chooseDeck();
  if (!deck) {
    return null;
  }
  const { title, words, pdf } = deck;
  if (!pdf) {
    return {
      payload: JSON.stringify({ kind: "deck", title, words }),
      wordsOnly: true,
    };
  }
  try {
    const files = await drawPages(deck.id, pdf, onProgress);
    await deckApi.finishDeck(deck.id, true);
    return {
      payload: JSON.stringify({ kind: "deck", title, files }),
      wordsOnly: false,
    };
  } catch (e: unknown) {
    await deckApi.finishDeck(deck.id, false).catch(() => undefined);
    throw e;
  }
}

async function drawPages(
  id: ChosenDeck["id"],
  pdf: string,
  onProgress: (message: string) => void,
): Promise<string[]> {
  // Only loaded when needed: it is larger than the rest of Selah's interface.
  const [{ getDocument, GlobalWorkerOptions }, { default: workerSrc }] =
    await Promise.all([
      import("pdfjs-dist/legacy/build/pdf.mjs"),
      import("pdfjs-dist/legacy/build/pdf.worker.mjs?url"),
    ]);
  GlobalWorkerOptions.workerSrc = workerSrc;

  const data = await (await fetch(mediaUrl(pdf))).arrayBuffer();
  const extras = import.meta.env.DEV ? "/node_modules/pdfjs-dist" : "/pdfjs";
  const task = getDocument({
    data,
    cMapUrl: `${extras}/cmaps/`,
    standardFontDataUrl: `${extras}/standard_fonts/`,
    wasmUrl: `${extras}/wasm/`,
  });
  try {
    const document = await task.promise.catch((e: unknown) => {
      throw new Error(
        e instanceof Error && e.name === "PasswordException"
          ? "This PDF has a password. Save a copy without one and choose that."
          : "This PDF could not be read.",
      );
    });
    if (document.numPages > MAX_PAGES) {
      throw new Error(
        `This has ${document.numPages} pages; Selah can bring in up to ${MAX_PAGES}.`,
      );
    }

    const canvas = window.document.createElement("canvas");
    const files: string[] = [];
    for (let number = 1; number <= document.numPages; number += 1) {
      onProgress(`Bringing in page ${number} of ${document.numPages}…`);
      const page = await document.getPage(number);
      const size = page.getViewport({ scale: 1 });
      const viewport = page.getViewport({
        scale: Math.min(WIDTH / size.width, HEIGHT / size.height),
      });
      canvas.width = Math.round(viewport.width);
      canvas.height = Math.round(viewport.height);
      await page.render({ canvas, viewport }).promise;
      const image = canvas.toDataURL("image/jpeg", 0.92).split(",")[1];
      files.push(await deckApi.saveDeckPage(id, number, image));
      page.cleanup();
    }
    return files;
  } finally {
    await task.destroy();
  }
}
