import { useEffect, useState } from "react";

import { useSettings } from "@/hooks/useSettings";
import { presentationApi } from "@/lib/api";
import { STANDARD_LOOK, type ScreenSettings } from "@/lib/look";
import type { DisplayInfo, Look } from "@/types";

export type SlideLook = Look &
  Pick<ScreenSettings, "themes" | "songThemeId" | "scriptureThemeId"> & {
    /** Width of the congregation's screen, in the pixels text is sized in. */
    screenWidth: number;
  };

const PLAIN = { ...STANDARD_LOOK, themes: [] };

/** The saved look of the projector, for drawing slides in miniature. */
export function useSlideLook(): SlideLook {
  const presentation = useSettings().settings?.presentation;
  const [displays, setDisplays] = useState<DisplayInfo[]>([]);

  useEffect(() => {
    presentationApi
      .listDisplays()
      .then(setDisplays)
      .catch(() => setDisplays([]));
  }, []);

  // The same choice the projector window makes when it opens.
  const screen =
    displays.find((display) => display.index === presentation?.displayIndex) ??
    displays.find((display) => !display.isPrimary) ??
    displays[0];

  return {
    ...(presentation ?? PLAIN),
    screenWidth: screen ? screen.size[0] / screen.scaleFactor : 1920,
  };
}
