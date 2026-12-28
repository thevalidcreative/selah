import { useEffect, useState } from "react";

import { useTauriEvent, EVENTS } from "@/lib/events";

/** Old words go away, so a pause does not leave half a sentence standing. */
const STAY_MS = 12_000;

/** What is being said, for those who hear badly, or under a stream. */
export default function Captions() {
  const [lines, setLines] = useState<string[]>([]);
  useTauriEvent(EVENTS.captions, setLines);

  useEffect(() => {
    const timer = window.setTimeout(() => setLines([]), STAY_MS);
    return () => window.clearTimeout(timer);
  }, [lines]);

  return (
    // OBS takes the black of the page away and lays the words over the video.
    <main
      aria-live="polite"
      className="fixed inset-0 flex flex-col justify-end overflow-hidden p-[4vmin] text-center text-[clamp(1.5rem,5.5vmin,5rem)] leading-[1.3] font-medium text-white"
      style={{ textShadow: "0 0 0.15em #000, 0 0 0.3em #000" }}
    >
      {lines.map((line, index) => (
        <p
          key={`${index}-${line}`}
          className={index === lines.length - 1 ? "" : "text-white/65"}
        >
          {line}
        </p>
      ))}
    </main>
  );
}
