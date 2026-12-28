import { useCallback, useEffect, useRef, useState } from "react";
import {
  ChevronLeft,
  ChevronRight,
  Monitor,
  MonitorOff,
} from "lucide-react";
import { Link } from "react-router-dom";

import { EmptyHint } from "@/components/PageHeader";
import ListeningPanel from "@/components/live/ListeningPanel";
import MessagePanel from "@/components/live/MessagePanel";
import PlanList from "@/components/plan/PlanList";
import QuickSearch from "@/components/plan/QuickSearch";
import SlidePreview from "@/components/plan/SlidePreview";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { SelahIcon } from "@/components/ui/selah-icon";
import { useLiveKeys } from "@/hooks/useLiveKeys";
import { usePlans } from "@/hooks/usePlans";
import { useProjector } from "@/hooks/useProjector";
import { useSlideLook } from "@/hooks/useSlideLook";
import { presentationApi } from "@/lib/api";
import { runLiveAction, type LiveAction } from "@/lib/live";
import { cn } from "@/lib/utils";
import type { ScreenMode } from "@/types";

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

/**
 * Running a service from one screen: the plan on the left, its slides in the
 * middle, and what the congregation sees on the right.
 */
export default function LivePage() {
  const [error, setError] = useState<string | null>(null);
  const { plans, plan, loaded, select, run, reorder } = usePlans(setError);
  const { live, open } = useProjector();
  const look = useSlideLook();
  const slides = useRef<HTMLDivElement | null>(null);

  const planId = plan?.id;
  const currentId = live.current?.id;
  const next =
    live.queue[0] ??
    (live.planId === planId ? undefined : plan?.entries.find((e) => !e.problem)?.slides[0]);

  /** Does something to the screen, reporting any failure. */
  const attempt = useCallback(async (action: () => Promise<unknown>) => {
    try {
      await action();
      setError(null);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : String(e));
    }
  }, []);

  const act = useCallback(
    (action: LiveAction) => void attempt(() => runLiveAction(action, planId)),
    [attempt, planId],
  );
  useLiveKeys(act);

  // Follow the service as it moves.
  useEffect(() => {
    slides.current
      ?.querySelector("[aria-current='true']")
      ?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }, [currentId]);

  const add = planId
    ? (type: string, payload: string) =>
        void run(() =>
          presentationApi.addPresentationItem(planId, type, payload),
        )
    : undefined;

  return (
    <div className="flex h-full flex-col">
      <header
        data-tauri-drag-region
        className="flex shrink-0 items-center gap-3 border-b border-border/60 px-4 py-2.5"
      >
        <h1 className="text-lg font-semibold">Live</h1>
        <div className="mx-auto w-full max-w-xl">
          <QuickSearch
            onShow={(result) =>
              void attempt(() =>
                presentationApi.showPayload(result.typeName, result.payload),
              )
            }
            onAdd={add && ((result) => add(result.typeName, result.payload))}
          />
        </div>
        <Button
          size="sm"
          variant="outline"
          onClick={() =>
            void attempt(() =>
              open
                ? presentationApi.closePresentationWindow()
                : presentationApi.openPresentationWindow(),
            )
          }
        >
          {open ? <MonitorOff /> : <Monitor />}
          {open ? "Turn screen off" : "Turn screen on"}
        </Button>
      </header>

      {error ? (
        <p
          role="alert"
          className="border-b border-destructive/30 bg-destructive/10 px-4 py-2 text-sm text-destructive"
        >
          {error}
        </p>
      ) : null}

      <div className="grid min-h-0 flex-1 grid-cols-[14rem_1fr_17rem]">
        <aside className="flex min-h-0 flex-col gap-2 border-r border-border/60 p-3">
          {plans.length > 0 ? (
            <Select value={planId} onValueChange={select}>
              <SelectTrigger aria-label="Service">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {plans.map((item) => (
                  <SelectItem key={item.id} value={item.id}>
                    {item.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          ) : null}
          <div className="min-h-0 flex-1 overflow-y-auto">
            {plan ? (
              <PlanList
                entries={plan.entries}
                activeId={
                  plan.entries.find((entry) =>
                    entry.slides.some((slide) => slide.id === currentId),
                  )?.itemId
                }
                onOpen={(entry) =>
                  document
                    .getElementById(`entry-${entry.itemId}`)
                    ?.scrollIntoView({ block: "start", behavior: "smooth" })
                }
                onReorder={reorder}
                onRemove={(entry) =>
                  void run(() =>
                    presentationApi.removePresentationItem(
                      plan.id,
                      entry.itemId,
                    ),
                  )
                }
              />
            ) : null}
          </div>
        </aside>

        <div ref={slides} className="min-h-0 space-y-5 overflow-y-auto p-4">
          {plan?.entries
            .filter((entry) => entry.slides.length > 0 && !entry.problem)
            .map((entry) => (
              <section
                key={entry.itemId}
                id={`entry-${entry.itemId}`}
                className="scroll-mt-3"
              >
                <h2 className="mb-1.5 text-sm font-semibold">{entry.title}</h2>
                <div className="grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-2.5">
                  {entry.slides.map((slide, index) => (
                    <button
                      key={slide.id}
                      type="button"
                      aria-current={slide.id === currentId}
                      aria-label={`Show ${entry.title}, slide ${index + 1}`}
                      onMouseDown={keepFocus}
                      onClick={() =>
                        void attempt(() =>
                          presentationApi.showPlanSlide(plan.id, slide.id),
                        )
                      }
                      className={cn(
                        "overflow-hidden rounded-lg border-2 border-border outline-none hover:border-muted-foreground/60 focus-visible:ring-2 focus-visible:ring-ring",
                        slide.id === currentId &&
                          "border-success hover:border-success",
                      )}
                    >
                      <SlidePreview item={slide} look={look} />
                    </button>
                  ))}
                </div>
              </section>
            ))}
          {loaded && !plan?.entries.length ? (
            <EmptyHint className="py-10 text-center">
              {plan
                ? "This service is empty. Use the search box above to add to it."
                : "No service planned yet. You can still show anything from the search box, or "}
              {plan ? null : (
                <Link to="/plan" className="text-primary underline">
                  make a plan
                </Link>
              )}
            </EmptyHint>
          ) : null}
        </div>

        <aside className="flex min-h-0 flex-col gap-3 overflow-y-auto border-l border-border/60 p-3">
          <div>
            <p className="mb-1 flex items-center justify-between text-xs font-semibold">
              On screen
              <span
                className={open ? "text-success" : "text-muted-foreground"}
              >
                {open ? "showing" : "screen is off"}
              </span>
            </p>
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
              ) : live.mode === "logo" ||
                (live.mode === "normal" && !live.current) ? (
                <div className="absolute inset-0 grid place-items-center">
                  <SelahIcon size={36} title="Logo" />
                </div>
              ) : null}
            </div>
          </div>

          <div className="grid grid-cols-3 gap-1.5">
            {MODES.map(({ mode, label, key, hint }) => (
              <Button
                key={mode}
                variant={live.mode === mode ? "default" : "outline"}
                size="sm"
                aria-pressed={live.mode === mode}
                title={`${hint} (${key}). Press again to bring the slide back.`}
                onMouseDown={keepFocus}
                onClick={() => act(mode)}
              >
                {label}
              </Button>
            ))}
          </div>

          <div className="grid grid-cols-[auto_1fr] gap-1.5">
            <Button
              variant="outline"
              size="lg"
              aria-label="Back"
              title="Back (left arrow or clicker)"
              disabled={live.history.length === 0}
              onMouseDown={keepFocus}
              onClick={() => act("previous")}
            >
              <ChevronLeft />
            </Button>
            <Button
              variant="success"
              size="lg"
              title="Next (right arrow, space or clicker)"
              disabled={!next}
              onMouseDown={keepFocus}
              onClick={() => act("next")}
            >
              Next <ChevronRight />
            </Button>
          </div>

          <div>
            <p className="mb-1 text-xs font-semibold text-muted-foreground">
              Coming next
            </p>
            {next ? (
              <SlidePreview
                item={next}
                look={look}
                className="rounded-lg border border-border opacity-80"
              />
            ) : (
              <EmptyHint className="text-xs">
                That is the end of the service.
              </EmptyHint>
            )}
          </div>

          <MessagePanel message={live.message} attempt={attempt} />
          <ListeningPanel onAdd={add} onError={setError} />
        </aside>
      </div>
    </div>
  );
}
