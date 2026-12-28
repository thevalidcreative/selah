import { useState } from "react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import type { ContentPayload } from "@/types";

type Countdown = Extract<ContentPayload, { kind: "countdown" }>;

const NEW: Countdown = {
  kind: "countdown",
  heading: "We start in",
  seconds: 300,
  thenNext: false,
};

/** Adds or changes a countdown. */
export default function CountdownDialog({
  countdown,
  onSave,
  onClose,
}: {
  /** The one being changed; absent for a new one. */
  countdown?: Countdown;
  onSave: (countdown: Countdown) => void;
  onClose: () => void;
}) {
  const start = countdown ?? NEW;
  const [heading, setHeading] = useState(start.heading ?? "");
  const [toTime, setToTime] = useState(!!start.until);
  const [minutes, setMinutes] = useState(String((start.seconds ?? 300) / 60));
  const [until, setUntil] = useState(start.until ?? "09:00");
  const [thenNext, setThenNext] = useState(start.thenNext);
  const seconds = Math.round(Number(minutes) * 60);
  const ready = toTime ? until !== "" : seconds > 0 && seconds <= 24 * 3600;

  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {countdown ? "Edit countdown" : "Add a countdown"}
          </DialogTitle>
          <DialogDescription>
            It starts when you show it. Going back to it does not start it
            again; clicking it while it is on the screen does.
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-1.5">
          <Label htmlFor="countdown-heading">Words above it</Label>
          <Input
            id="countdown-heading"
            value={heading}
            onChange={(event) => setHeading(event.target.value)}
          />
        </div>
        <div className="grid grid-cols-2 gap-3">
          <Choice
            chosen={!toTime}
            label="For some minutes"
            onChoose={() => setToTime(false)}
          >
            <Input
              type="number"
              min={0.5}
              step={0.5}
              value={minutes}
              aria-label="Minutes"
              onFocus={() => setToTime(false)}
              onChange={(event) => setMinutes(event.target.value)}
            />
          </Choice>
          <Choice
            chosen={toTime}
            label="Until a time"
            onChoose={() => setToTime(true)}
          >
            <Input
              type="time"
              value={until}
              aria-label="Time"
              onFocus={() => setToTime(true)}
              onChange={(event) => setUntil(event.target.value)}
            />
          </Choice>
        </div>
        <div className="flex items-center gap-2">
          <Switch
            id="countdown-next"
            checked={thenNext}
            onCheckedChange={setThenNext}
          />
          <Label htmlFor="countdown-next">Go to the next slide at zero</Label>
        </div>
        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button
            disabled={!ready}
            onClick={() =>
              onSave({
                kind: "countdown",
                heading: heading.trim() || undefined,
                ...(toTime ? { until } : { seconds }),
                thenNext,
              })
            }
          >
            {countdown ? "Save" : "Add to plan"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function Choice({
  chosen,
  label,
  onChoose,
  children,
}: {
  chosen: boolean;
  label: string;
  onChoose: () => void;
  children: React.ReactNode;
}) {
  return (
    <div
      className={`space-y-2 rounded-lg border p-3 ${chosen ? "border-brand" : "border-border/60"}`}
    >
      <label className="flex items-center gap-2 text-sm font-medium">
        <input
          type="radio"
          name="countdown-kind"
          className="accent-[var(--brand)]"
          checked={chosen}
          onChange={onChoose}
        />
        {label}
      </label>
      {children}
    </div>
  );
}
