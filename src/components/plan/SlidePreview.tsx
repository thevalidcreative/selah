import { Film, Music, Play, Repeat } from "lucide-react";
import type { CSSProperties } from "react";

import { useNow } from "@/hooks/useNow";
import type { SlideLook } from "@/hooks/useSlideLook";
import { resolveFontFamily } from "@/lib/fonts";
import { hasDarkWords, hasVideo, lookFor } from "@/lib/look";
import { mediaKindFromPath, mediaUrl } from "@/lib/media";
import { countdownEnd, formatLeft, loopIndex } from "@/lib/timing";
import { cn } from "@/lib/utils";
import type { ContentPayload, Look, PresentationItem } from "@/types";

/**
 * A slide in miniature.
 *
 * Text is sized against the real width of the congregation's screen, so the
 * preview keeps the same proportions at any size. With `shownAt`, countdowns
 * and loops run along with the screen.
 */
export default function SlidePreview({
  item,
  look: settings,
  shownAt,
  cleared = false,
  className,
}: {
  item?: Pick<PresentationItem, "payload" | "themeId"> | null;
  look: SlideLook;
  shownAt?: number;
  /** Only what is behind the item, as the Clear button leaves it. */
  cleared?: boolean;
  className?: string;
}) {
  const look = lookFor(item, settings);
  const kind = item?.payload.kind;
  const now = useNow(
    shownAt !== undefined && (kind === "countdown" || kind === "loop"),
    500,
  );

  return (
    <div
      className={cn(
        "relative flex aspect-video w-full flex-col items-center justify-center overflow-hidden text-center",
        className,
      )}
      style={{
        background: look.background,
        color: hasDarkWords(look) ? "#141B2E" : "#FFFFFF",
        fontFamily: `"${resolveFontFamily(look.fontFamily)}"`,
        containerType: "inline-size",
      }}
    >
      {look.backgroundFile ? (
        <>
          {hasVideo(look) ? (
            // A still sign: a grid of playing videos would slow the service.
            <Film className="absolute top-[4cqw] right-[4cqw] size-[8cqw] opacity-50" />
          ) : (
            <img
              className="absolute inset-0 size-full object-cover"
              src={mediaUrl(look.backgroundFile)}
              alt=""
              loading="lazy"
            />
          )}
          <div
            className="absolute inset-0 bg-black"
            style={{ opacity: look.dim / 100 }}
          />
        </>
      ) : null}
      {item && !cleared ? (
        <Content
          payload={item.payload}
          look={look}
          screenWidth={settings.screenWidth}
          shownAt={shownAt}
          now={now}
        />
      ) : null}
    </div>
  );
}

function Content({
  payload,
  look,
  screenWidth,
  shownAt,
  now,
}: {
  payload: ContentPayload;
  look: Look;
  screenWidth: number;
  shownAt?: number;
  now: number;
}) {
  const size = (pixels: number): CSSProperties => ({
    fontSize: `${(pixels * 100) / screenWidth}cqw`,
  });

  switch (payload.kind) {
    case "media":
      return (
        <MediaPreview
          path={payload.path}
          kind={payload.mediaKind ?? mediaKindFromPath(payload.path)}
        />
      );
    case "loop": {
      const index =
        shownAt === undefined ? 0 : loopIndex(payload, now - shownAt);
      const slide = payload.slides[index];
      return (
        <>
          {slide ? (
            <Content
              payload={slide}
              look={look}
              screenWidth={screenWidth}
              now={now}
            />
          ) : null}
          <span className="absolute right-[3cqw] bottom-[3cqw] flex items-center gap-[1.5cqw] rounded-full bg-black/60 px-[3cqw] py-[1cqw] font-sans text-[6cqw] text-white">
            <Repeat className="size-[6cqw]" />
            {index + 1}/{payload.slides.length}
          </span>
        </>
      );
    }
    case "countdown":
      return (
        <div className="relative flex flex-col items-center gap-[2cqw]">
          <p
            className="font-semibold tracking-[0.08em] uppercase opacity-70"
            style={size(look.fontSize)}
          >
            {payload.heading}
          </p>
          <p
            className="leading-none font-semibold tabular-nums"
            style={{ fontSize: `min(${size(look.fontSize * 4).fontSize}, 24cqw)` }}
          >
            {shownAt !== undefined
              ? formatLeft(countdownEnd(payload, shownAt) - now)
              : (payload.until ?? formatLeft((payload.seconds ?? 0) * 1000))}
          </p>
        </div>
      );
    default:
      return (
        <div className="relative flex max-h-full flex-col gap-[2cqw] p-[5cqw]">
          <p
            className="truncate font-semibold tracking-[0.08em] uppercase opacity-70"
            style={size(look.fontSize * 0.8)}
          >
            {payload.kind === "scripture"
              ? payload.heading || payload.reference
              : payload.kind === "song"
                ? (payload.label ?? payload.title)
                : payload.heading}
          </p>
          <p
            className="line-clamp-6 leading-[1.3] whitespace-pre-line"
            style={size(look.fontSize)}
          >
            {payload.text}
          </p>
          {payload.kind !== "text" && payload.second ? (
            <p
              className="line-clamp-4 leading-[1.3] whitespace-pre-line opacity-75"
              style={size(look.fontSize * 0.75)}
            >
              {payload.second}
            </p>
          ) : null}
        </div>
      );
  }
}

function MediaPreview({ path, kind }: { path: string; kind: string }) {
  if (kind === "audio") {
    return <Music className="relative size-[20cqw] opacity-60" />;
  }
  if (kind === "video") {
    return (
      <>
        <video
          className="relative size-full object-contain"
          src={mediaUrl(path)}
          preload="metadata"
          muted
        />
        <Play className="absolute size-[14cqw] fill-current opacity-80 drop-shadow" />
      </>
    );
  }
  return (
    <img
      className="relative size-full object-contain"
      src={mediaUrl(path)}
      alt=""
      loading="lazy"
    />
  );
}
