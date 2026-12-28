import { useEffect, useRef, useState } from "react";
import { LogOut, Monitor, MonitorOff } from "lucide-react";
import { Link } from "react-router-dom";

import { EmptyHint } from "@/components/PageHeader";
import ListeningPanel from "@/components/live/ListeningPanel";
import MessagePanel from "@/components/live/MessagePanel";
import { OnScreen, ScreenButtons } from "@/components/live/ScreenControls";
import PlanList from "@/components/plan/PlanList";
import QuickSearch from "@/components/plan/QuickSearch";
import SlideGrid from "@/components/plan/SlideGrid";
import SlidePreview from "@/components/plan/SlidePreview";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useLiveControl } from "@/hooks/useLiveControl";
import { useLiveKeys } from "@/hooks/useLiveKeys";
import { usePlans } from "@/hooks/usePlans";
import { useSlideLook } from "@/hooks/useSlideLook";
import { presentationApi } from "@/lib/api";

/**
 * Running a service from one screen: the plan on the left, its slides in the
 * middle, and what the congregation sees on the right.
 */
export default function LivePage({
  onLeaveVolunteerMode,
}: {
  /** Present in volunteer mode: the service can be run but not changed. */
  onLeaveVolunteerMode?: () => void;
}) {
  const [error, setError] = useState<string | null>(null);
  const { plans, plan, loaded, select, run, reorder } = usePlans(setError);
  const { live, open, next, act, attempt } = useLiveControl(plan, setError);
  const look = useSlideLook();
  const slides = useRef<HTMLDivElement | null>(null);

  const planId = plan?.id;
  const currentId = live.current?.id;
  useLiveKeys(act);

  // Follow the service as it moves.
  useEffect(() => {
    slides.current
      ?.querySelector("[aria-current='true']")
      ?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }, [currentId]);

  const [leaving, setLeaving] = useState(false);
  const volunteer = !!onLeaveVolunteerMode;
  const add =
    planId && !volunteer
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
        {volunteer ? (
          <Button size="sm" variant="ghost" onClick={() => setLeaving(true)}>
            <LogOut /> Leave volunteer mode
          </Button>
        ) : null}
        {leaving ? (
          <ConfirmDialog
            title="Leave volunteer mode?"
            description="Plans, songs and settings can be changed again."
            action="Leave"
            onConfirm={() => onLeaveVolunteerMode?.()}
            onClose={() => setLeaving(false)}
          />
        ) : null}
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
                onReorder={volunteer ? undefined : reorder}
                onRemove={
                  volunteer
                    ? undefined
                    : (entry) =>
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
          {plan ? (
            <SlideGrid
              plan={plan}
              currentId={currentId}
              look={look}
              onShow={(slideId) =>
                void attempt(() =>
                  presentationApi.showPlanSlide(plan.id, slideId),
                )
              }
            />
          ) : null}
          {loaded && !plan?.entries.length ? (
            <EmptyHint className="py-10 text-center">
              {plan
                ? "This service is empty. Use the search box above to find something to show."
                : volunteer
                  ? "No service planned yet. You can still show anything from the search box."
                  : "No service planned yet. You can still show anything from the search box, or "}
              {plan || volunteer ? null : (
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
              <span className={open ? "text-success" : "text-muted-foreground"}>
                {open ? "showing" : "screen is off"}
              </span>
            </p>
            <OnScreen live={live} look={look} />
          </div>

          <ScreenButtons live={live} canGoOn={!!next} onAction={act} />

          {/* High up, so a suggested verse is in sight on a small screen. */}
          <ListeningPanel onAdd={add} onError={setError} />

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

          <MessagePanel live={live} attempt={attempt} />
        </aside>
      </div>
    </div>
  );
}
