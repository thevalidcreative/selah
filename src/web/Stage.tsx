import { useRef } from "react";

import { useFit } from "@/hooks/useFit";
import { useNow } from "@/hooks/useNow";
import { useProjector } from "@/hooks/useProjector";
import { mediaKindFromPath } from "@/lib/media";
import { changesByItself, slideWords, type SlideWords } from "@/lib/slide";
import { formatLeft } from "@/lib/timing";
import type { PresentationItem, ScreenMode } from "@/types";

const COVERED: Record<Exclude<ScreenMode, "normal">, string> = {
  black: "The screen is black",
  logo: "The screen shows the logo",
  clear: "The screen is cleared",
};

/** How long before the end the speaker's clock turns yellow. */
const SOON = 2 * 60_000;

/**
 * For whoever is on the stage: the words large, what comes next, the time, and
 * a line from the operator. Always white on black, whatever the look is.
 */
export default function Stage({ lost }: { lost: boolean }) {
  const { live } = useProjector();
  const { current, queue, mode, shownAt, stage } = live;
  const now = useNow(true, changesByItself(current) ? 200 : 500);
  const next = queue[0];

  return (
    <main className="flex h-screen w-screen flex-col gap-[2vh] overflow-hidden bg-black p-[2.5vmin] text-white">
      <header className="flex shrink-0 items-start justify-between gap-[3vw] text-[7vmin] leading-none font-semibold tabular-nums">
        <time className="text-white/80">
          {new Date(now).toLocaleTimeString([], {
            hour: "numeric",
            minute: "2-digit",
          })}
        </time>
        {lost ? (
          <span className="text-[3vmin] text-red-400">Connection lost…</span>
        ) : mode !== "normal" ? (
          <span className="text-[3vmin] text-amber-300">{COVERED[mode]}</span>
        ) : null}
        {stage.timerEnds ? (
          <SpeakerClock left={stage.timerEnds - now} />
        ) : null}
      </header>

      {stage.message ? (
        <p
          role="status"
          className="shrink-0 rounded-[1.5vmin] bg-amber-300 px-[3vw] py-[1.5vh] text-center text-[7vmin] leading-tight font-bold text-black"
        >
          {stage.message}
        </p>
      ) : null}

      <Words
        words={current && (slideWords(current, shownAt, now) ?? nameOf(current))}
        className="min-h-0 flex-1"
        size="11vmin"
      />

      {next ? (
        <section className="flex h-[26vh] shrink-0 gap-[2vw] border-t border-white/25 pt-[2vh] text-white/65">
          <span className="text-[3vmin] font-semibold text-emerald-400 uppercase">
            Next
          </span>
          <Words
            // A countdown that is not up yet has nothing to count.
            words={
              (next.payload.kind === "countdown"
                ? undefined
                : slideWords(next, now, now)) ?? nameOf(next)
            }
            className="min-w-0 flex-1"
            size="6vmin"
          />
        </section>
      ) : null}
    </main>
  );
}

/** Pictures and videos have no words, so the stage is told what they are. */
function nameOf({ payload, title }: PresentationItem): SlideWords {
  const kinds = { image: "Picture", video: "Video", audio: "Music" };
  return {
    heading:
      payload.kind === "media"
        ? kinds[payload.mediaKind ?? mediaKindFromPath(payload.path)]
        : undefined,
    text: title,
  };
}

function SpeakerClock({ left }: { left: number }) {
  return (
    <span
      role="timer"
      aria-label="Time left"
      className={
        left < 0
          ? "rounded-[1vmin] bg-red-600 px-[1.5vmin] py-[0.5vmin]"
          : left < SOON
            ? "text-amber-300"
            : "text-emerald-400"
      }
    >
      {left < 0 ? `+${formatLeft(-left)}` : formatLeft(left)}
    </span>
  );
}

/** Words as large as fit in the space there is. */
function Words({
  words,
  size,
  className,
}: {
  words?: SlideWords;
  size: string;
  className: string;
}) {
  const box = useRef<HTMLDivElement | null>(null);
  useFit(box, [words?.heading, words?.part, words?.text, words?.second, size]);

  return (
    <div
      ref={box}
      className={`overflow-hidden ${className}`}
      style={{ fontSize: `calc(${size} * var(--pres-fit, 1))` }}
    >
      {words ? (
        <>
          <p className="truncate text-[0.45em] leading-[1.5] text-white/55">
            {[words.part, words.heading].filter(Boolean).join(" · ")}
          </p>
          <p className="leading-[1.2] font-semibold whitespace-pre-line">
            {words.text}
          </p>
          {words.second ? (
            <p className="mt-[0.3em] text-[0.7em] leading-[1.2] whitespace-pre-line text-sky-200">
              {words.second}
            </p>
          ) : null}
        </>
      ) : null}
    </div>
  );
}
