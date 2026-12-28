import { useEffect, useState } from "react";

import { useSettings } from "@/hooks/useSettings";
import { presentationApi } from "@/lib/api";
import type { AppSettings, DisplayInfo } from "@/types";

export type SlideLook = Pick<
  AppSettings["presentation"],
  "background" | "fontSize" | "fontFamily"
> & {
  /** Width of the congregation's screen, in the pixels text is sized in. */
  screenWidth: number;
};

const PLAIN = {
  background: "#000000",
  fontSize: 64,
  fontFamily: "Creato Display",
};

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
