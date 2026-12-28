import { useEffect, useState } from "react";

import { Panel } from "@/components/PageHeader";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { settingsApi } from "@/lib/api";
import { EVENTS, useTauriEvent } from "@/lib/events";
import { LIVE_ACTIONS, type LiveAction } from "@/lib/live";
import type { AppSettings } from "@/types";

type Midi = AppSettings["midi"];

/** Teaches the buttons of a MIDI pedal or pad to change slides. */
export default function MidiPanel({
  midi,
  onChange,
}: {
  midi: Midi;
  onChange: (midi: Midi) => void;
}) {
  const [teaching, setTeaching] = useState<LiveAction | null>(null);

  // Heard before Save, so a button can be taught at once.
  useEffect(() => {
    if (midi.on) {
      void settingsApi.openMidi().catch(() => undefined);
    }
  }, [midi.on]);

  useTauriEvent(EVENTS.midiHeard, (signal) => {
    if (!teaching) {
      return;
    }
    // One button does one thing.
    const others = Object.entries(midi.buttons).filter(
      ([action, taught]) => action !== teaching && taught !== signal,
    );
    onChange({
      ...midi,
      buttons: { ...Object.fromEntries(others), [teaching]: signal },
    });
    setTeaching(null);
  });

  function forget(action: LiveAction) {
    const buttons = { ...midi.buttons };
    delete buttons[action];
    onChange({ ...midi, buttons });
  }

  return (
    <Panel title="MIDI pedals and pads">
      <div className="space-y-3">
        <div className="flex items-start justify-between gap-4">
          <div>
            <Label htmlFor="midi-on">Change slides with a MIDI device</Label>
            <p className="text-xs text-muted-foreground">
              Plug it in, then press Teach and the button you want.
            </p>
          </div>
          <Switch
            id="midi-on"
            checked={midi.on}
            onCheckedChange={(on) => onChange({ ...midi, on })}
          />
        </div>
        {midi.on ? (
          <ul className="divide-y divide-border/60 rounded-lg border border-border/60">
            {LIVE_ACTIONS.map(({ action, label }) => {
              const taught = midi.buttons[action];
              return (
                <li
                  key={action}
                  className="flex items-center gap-3 px-3 py-2 text-sm"
                >
                  <span className="w-20 font-medium">{label}</span>
                  <span
                    className="min-w-0 flex-1 truncate text-xs text-muted-foreground"
                    aria-live="polite"
                  >
                    {teaching === action
                      ? "Press the button on your device…"
                      : (taught ?? "Not taught yet")}
                  </span>
                  {taught && teaching !== action ? (
                    <Button
                      size="sm"
                      variant="ghost"
                      aria-label={`Forget the button for ${label}`}
                      onClick={() => forget(action)}
                    >
                      Forget
                    </Button>
                  ) : null}
                  <Button
                    size="sm"
                    variant="outline"
                    aria-label={
                      teaching === action
                        ? `Stop teaching ${label}`
                        : `Teach ${label}`
                    }
                    onClick={() =>
                      setTeaching(teaching === action ? null : action)
                    }
                  >
                    {teaching === action ? "Cancel" : "Teach"}
                  </Button>
                </li>
              );
            })}
          </ul>
        ) : null}
      </div>
    </Panel>
  );
}
