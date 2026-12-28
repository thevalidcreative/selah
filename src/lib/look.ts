import type { CSSProperties } from "react";

import { isLightColor, resolveFontFamily } from "@/lib/fonts";
import { mediaKindFromPath } from "@/lib/media";
import type { AppSettings, Look, PresentationItem } from "@/types";

export type ScreenSettings = AppSettings["presentation"];

/** The look before anything is saved, mirroring the Rust defaults. */
export const STANDARD_LOOK: Look = {
  background: "#000000",
  dim: 40,
  fontSize: 64,
  fontFamily: "Creato Display",
};

/**
 * The look of an item: the theme chosen for it, then the one for its kind,
 * then the standard look. A theme that has been deleted is passed over.
 */
export function lookFor(
  item: Pick<PresentationItem, "payload" | "themeId"> | null | undefined,
  settings: Pick<ScreenSettings, "themes" | "songThemeId" | "scriptureThemeId"> &
    Look,
): Look {
  const byKind =
    item?.payload.kind === "song"
      ? settings.songThemeId
      : item?.payload.kind === "scripture"
        ? settings.scriptureThemeId
        : null;
  for (const id of [item?.themeId, byKind]) {
    const theme = id && settings.themes?.find((each) => each.id === id);
    if (theme) {
      return theme;
    }
  }
  return settings;
}

/** True when words on this look have to be dark. A picture is always dimmed. */
export function hasDarkWords(look: Look): boolean {
  return !look.backgroundFile && isLightColor(look.background);
}

/** Whether the picture behind the words moves. */
export function hasVideo(look: Look): boolean {
  return (
    !!look.backgroundFile && mediaKindFromPath(look.backgroundFile) === "video"
  );
}

/** The look as the CSS variables the projector styles read. */
export function lookVariables(look: Look): CSSProperties {
  const dark = hasDarkWords(look);
  return {
    "--pres-bg": look.background,
    "--pres-fg": dark ? "#141B2E" : "#FFFFFF",
    "--pres-fg-muted": dark
      ? "rgba(20, 27, 46, 0.55)"
      : look.backgroundFile
        ? "rgba(255, 255, 255, 0.75)"
        : "rgba(255, 255, 255, 0.5)",
    // Notices use an accent that has to be legible on dark and pale alike.
    "--pres-accent": dark ? "#8A6A16" : "#E0B64A",
    "--pres-font": `"${resolveFontFamily(look.fontFamily)}"`,
    "--pres-size": `${look.fontSize}px`,
    "--pres-shadow": look.backgroundFile
      ? "0 0.03em 0.12em rgb(0 0 0 / 70%)"
      : "none",
  } as CSSProperties;
}
