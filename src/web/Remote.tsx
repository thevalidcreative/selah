import { useEffect, useState } from "react";

import { OnScreen, ScreenButtons } from "@/components/live/ScreenControls";
import QuickSearch from "@/components/plan/QuickSearch";
import SlideGrid from "@/components/plan/SlideGrid";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useLiveControl } from "@/hooks/useLiveControl";
import { usePlans } from "@/hooks/usePlans";
import { useSlideLook } from "@/hooks/useSlideLook";
import { presentationApi } from "@/lib/api";
import { payloadSummary } from "@/lib/payload";

/** The Live page, made for a phone held in one hand. */
export default function Remote({ lost }: { lost: boolean }) {
  const [error, setError] = useState<string | null>(null);
  const { plans, plan, select, refresh } = usePlans(setError);
  const { live, next, act, attempt } = useLiveControl(plan, setError);
  const look = useSlideLook();

  // Keep to the service being run, and see changes made to it.
  useEffect(() => {
    if (live.planId) {
      select(live.planId);
    }
    void refresh();
  }, [live, select, refresh]);

  const problem = lost ? "Connection lost — trying again…" : error;

  return (
    <main className="flex h-dvh flex-col bg-background">
      <div className="min-h-0 flex-1 space-y-4 overflow-y-auto p-3">
        <QuickSearch
          onShow={(result) =>
            void attempt(() =>
              presentationApi.showPayload(result.typeName, result.payload),
            )
          }
        />
        <div className="mx-auto max-w-md">
          <OnScreen live={live} look={look} />
        </div>
        {plans.length > 0 ? (
          <Select value={plan?.id ?? ""} onValueChange={select}>
            <SelectTrigger aria-label="Service">
              <SelectValue placeholder="Service" />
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
        {plan ? (
          <SlideGrid
            plan={plan}
            currentId={live.current?.id}
            look={look}
            onShow={(slideId) =>
              void attempt(() => presentationApi.showPlanSlide(plan.id, slideId))
            }
          />
        ) : null}
      </div>

      <footer className="shrink-0 space-y-2 border-t border-border/60 bg-card p-3 pb-[max(0.75rem,env(safe-area-inset-bottom))]">
        {problem ? (
          <p role="alert" className="text-sm text-destructive">
            {problem}
          </p>
        ) : (
          <p className="truncate text-xs text-muted-foreground">
            {next
              ? `Next: ${next.title} — ${payloadSummary(next.payload)}`
              : "That is the end of the service."}
          </p>
        )}
        <ScreenButtons live={live} canGoOn={!!next} onAction={act} large />
      </footer>
    </main>
  );
}
