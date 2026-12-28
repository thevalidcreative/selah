import { useRef } from "react";

import { useFit } from "@/hooks/useFit";
import { useMessage } from "@/hooks/useMessage";
import { useNow } from "@/hooks/useNow";
import { useProjector } from "@/hooks/useProjector";
import { useSlideLook } from "@/hooks/useSlideLook";
import { resolveFontFamily } from "@/lib/fonts";
import { lookFor } from "@/lib/look";
import { changesByItself, lowerThirdLines, slideWords } from "@/lib/slide";

/**
 * Only the words, along the bottom, to lie over the picture from a camera.
 *
 * OBS and vMix open it as a web page with nothing behind it; for a video mixer
 * it goes on a screen of its own over green.
 */
export default function LowerThirds() {
  const { live } = useProjector();
  const look = useSlideLook();
  const message = useMessage(live.message);
  const now = useNow(changesByItself(live.current));
  const box = useRef<HTMLDivElement | null>(null);

  const { current, shownAt, mode } = live;
  const words =
    mode === "normal" && current
      ? slideWords(current, shownAt, now)
      : undefined;
  const text = message?.text ?? (words && lowerThirdLines(words.text));
  // A song is known by its words; a verse needs its reference.
  const heading =
    message || current?.payload.kind === "song" ? undefined : words?.heading;
  const second =
    message || !words?.second ? undefined : lowerThirdLines(words.second);
  useFit(box, [text, heading, second]);

  if (!text) {
    return null;
  }
  return (
    <main className="fixed inset-x-0 bottom-0 flex justify-center p-[5vh]">
      <div
        ref={box}
        key={message ? "message" : current?.id}
        className="max-h-[32vh] max-w-[88vw] overflow-hidden rounded-[1.5vh] px-[4vh] py-[2.2vh] text-center text-white"
        style={{
          background: new URLSearchParams(location.search).has("key")
            ? "#000000"
            : "rgb(0 0 0 / 72%)",
          fontFamily: `"${resolveFontFamily(lookFor(current, look).fontFamily)}"`,
          fontSize: "calc(5.4vh * var(--pres-fit, 1))",
          animation: "pres-fade-in 250ms ease-out",
        }}
      >
        <p className="leading-[1.3] font-medium whitespace-pre-line">{text}</p>
        {second ? (
          <p className="text-[0.8em] leading-[1.3] whitespace-pre-line text-white/80">
            {second}
          </p>
        ) : null}
        {heading ? (
          <p className="text-[0.62em] leading-[1.6] text-white/70">{heading}</p>
        ) : null}
      </div>
    </main>
  );
}
