import { useEffect, useState } from "react";

import { useSlideLook } from "@/hooks/useSlideLook";

/** Width of this window compared to the congregation's screen. */
export function useScreenScale(): number {
  const { screenWidth } = useSlideLook();
  const [width, setWidth] = useState(window.innerWidth);

  useEffect(() => {
    const measure = () => setWidth(window.innerWidth);
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, []);

  return width / screenWidth;
}
