import { Music, Play } from "lucide-react";
import type { CSSProperties } from "react";

import type { SlideLook } from "@/hooks/useSlideLook";
import { isLightColor, resolveFontFamily } from "@/lib/fonts";
import { mediaKindFromPath, mediaUrl } from "@/lib/media";
import { cn } from "@/lib/utils";
import type { PresentationItem } from "@/types";

/**
 * A slide in miniature.
 *
 * Text is sized against the real width of the congregation's screen, so the
 * preview keeps the same proportions at any size.
 */
export default function SlidePreview({
  item,
  look,
  className,
}: {
  item?: PresentationItem | null;
  look: SlideLook;
  className?: string;
}) {
  const size = (pixels: number): CSSProperties => ({
    fontSize: `${(pixels * 100) / look.screenWidth}cqw`,
  });
  const payload = item?.payload;

  return (
    <div
      className={cn(
        "relative flex aspect-video w-full flex-col items-center justify-center overflow-hidden text-center",
        className,
      )}
      style={{
        background: look.background,
        color: isLightColor(look.background) ? "#141B2E" : "#FFFFFF",
        fontFamily: `"${resolveFontFamily(look.fontFamily)}"`,
        containerType: "inline-size",
      }}
    >
      {payload?.kind === "media" ? (
        <MediaPreview
          path={payload.path}
          kind={payload.mediaKind ?? mediaKindFromPath(payload.path)}
        />
      ) : payload ? (
        <div className="flex max-h-full flex-col gap-[2cqw] p-[5cqw]">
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
        </div>
      ) : null}
    </div>
  );
}

function MediaPreview({ path, kind }: { path: string; kind: string }) {
  if (kind === "audio") {
    return <Music className="size-[20cqw] opacity-60" />;
  }
  if (kind === "video") {
    return (
      <>
        <video
          className="size-full object-contain"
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
      className="size-full object-contain"
      src={mediaUrl(path)}
      alt=""
      loading="lazy"
    />
  );
}
