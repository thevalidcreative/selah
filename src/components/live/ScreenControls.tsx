import { ChevronLeft, ChevronRight } from "lucide-react";

import SlidePreview from "@/components/plan/SlidePreview";
import { Button } from "@/components/ui/button";
import { SelahIcon } from "@/components/ui/selah-icon";
import type { SlideLook } from "@/hooks/useSlideLook";
import type { LiveAction } from "@/lib/live";
import { cn } from "@/lib/utils";
import type { PresentationState, ScreenMode } from "@/types";

const MODES: {
  mode: Exclude<ScreenMode, "normal">;
  label: string;
  key: string;
  hint: string;
}[] = [
  { mode: "black", label: "Black", key: "B", hint: "A completely black screen" },
  { mode: "logo", label: "Logo", key: "L", hint: "Your church's logo and name" },
  { mode: "clear", label: "Clear", key: "C", hint: "Only the background" },
];

/** Keeps the keyboard on the page, so a clicker still moves the slides. */
const keepFocus = (event: React.MouseEvent) => event.preventDefault();

/** What the congregation sees now, in miniature. */
export function OnScreen({
  live,
  look,
}: {
  live: PresentationState;
  look: SlideLook;
}) {
  return (
    <div className="relative overflow-hidden rounded-lg border border-border">
      <SlidePreview
        look={look}
        item={live.mode === "logo" ? null : live.current}
        cleared={live.mode !== "normal"}
        shownAt={live.shownAt}
      />
      {live.mode === "black" ? (
        <div className="absolute inset-0 grid place-items-center bg-black text-xs text-white/60">
          Black
        </div>
      ) : live.mode === "logo" || (live.mode === "normal" && !live.current) ? (
        <div className="absolute inset-0 grid place-items-center">
          <SelahIcon size={36} title="Logo" />
        </div>
      ) : null}
    </div>
  );
}

/** Black, Logo and Clear, then Back and Next. */
export function ScreenButtons({
  live,
  canGoOn,
  onAction,
  large = false,
}: {
  live: PresentationState;
  /** Whether there is anything after this slide. */
  canGoOn: boolean;
  onAction: (action: LiveAction) => void;
  /** Sized for thumbs. */
  large?: boolean;
}) {
  return (
    <>
      <div className="grid grid-cols-3 gap-1.5">
        {MODES.map(({ mode, label, key, hint }) => (
          <Button
            key={mode}
            variant={live.mode === mode ? "default" : "outline"}
            size={large ? "lg" : "sm"}
            aria-pressed={live.mode === mode}
            title={`${hint} (${key}). Press again to bring the slide back.`}
            onMouseDown={keepFocus}
            onClick={() => onAction(mode)}
          >
            {label}
          </Button>
        ))}
      </div>

      <div className="grid grid-cols-[auto_1fr] gap-1.5">
        <Button
          variant="outline"
          size="lg"
          className={cn(large && "h-16 px-8")}
          aria-label="Back"
          title="Back (left arrow or clicker)"
          disabled={live.history.length === 0}
          onMouseDown={keepFocus}
          onClick={() => onAction("previous")}
        >
          <ChevronLeft />
        </Button>
        <Button
          variant="success"
          size="lg"
          className={cn(large && "h-16 text-lg")}
          title="Next (right arrow, space or clicker)"
          disabled={!canGoOn}
          onMouseDown={keepFocus}
          onClick={() => onAction("next")}
        >
          Next <ChevronRight />
        </Button>
      </div>
    </>
  );
}
