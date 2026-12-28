import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { ScreenSettings } from "@/lib/look";
import type { DisplayInfo, ScreenKind } from "@/types";

const NONE = "none";

const KINDS: { value: ScreenKind; label: string }[] = [
  { value: "congregation", label: "The same as the congregation" },
  { value: "stage", label: "Stage view, for the speaker and band" },
  { value: "lowerThirds", label: "Words over green, for a video mixer" },
];

function name(display: DisplayInfo): string {
  const title = display.name ?? `Display ${display.index + 1}`;
  const note = display.isPrimary ? " (your main screen)" : "";
  return `${title} · ${display.size[0]}×${display.size[1]}${note}`;
}

/** Which connected screen shows what. */
export default function ScreenChoices({
  screens,
  displays,
  onChange,
}: {
  screens: ScreenSettings;
  displays: DisplayInfo[];
  onChange: (patch: Partial<ScreenSettings>) => void;
}) {
  const { displayIndex, ownScreen, extraScreens } = screens;
  // Selah itself is on the main screen, so it is only offered when it is
  // already in use for something.
  const others = displays.filter(
    (display) =>
      !(ownScreen && display.index === displayIndex) &&
      (!display.isPrimary ||
        extraScreens.some((extra) => extra.display === display.index)),
  );
  // With one projector there is nothing more to choose.
  const showOthers =
    extraScreens.length > 0 || !ownScreen || displays.length > 2;

  return (
    <div className="space-y-3 sm:col-span-2">
      <div className="space-y-1.5">
        <Label htmlFor="presentation-display">Which screen</Label>
        <Select
          value={
            ownScreen
              ? displayIndex === undefined || displayIndex === null
                ? ""
                : String(displayIndex)
              : NONE
          }
          onValueChange={(value) =>
            onChange(
              value === NONE
                ? { ownScreen: false }
                : {
                    ownScreen: true,
                    displayIndex: Number(value),
                    extraScreens: extraScreens.filter(
                      (extra) => extra.display !== Number(value),
                    ),
                  },
            )
          }
        >
          <SelectTrigger id="presentation-display">
            <SelectValue placeholder="Chosen by Selah: the one you are not using" />
          </SelectTrigger>
          <SelectContent>
            {displays.map((display) => (
              <SelectItem key={display.index} value={String(display.index)}>
                {name(display)}
              </SelectItem>
            ))}
            <SelectItem value={NONE}>
              None — I only use OBS, vMix or tablets
            </SelectItem>
          </SelectContent>
        </Select>
      </div>

      {showOthers
        ? others.map((display) => (
            <div key={display.index} className="space-y-1.5">
              <Label htmlFor={`screen-${display.index}`}>
                Also use {name(display)}
              </Label>
              <Select
                value={
                  extraScreens.find((extra) => extra.display === display.index)
                    ?.shows ?? NONE
                }
                onValueChange={(value) =>
                  onChange({
                    extraScreens: [
                      ...extraScreens.filter(
                        (extra) => extra.display !== display.index,
                      ),
                      ...(value === NONE
                        ? []
                        : [
                            {
                              display: display.index,
                              shows: value as ScreenKind,
                            },
                          ]),
                    ],
                  })
                }
              >
                <SelectTrigger id={`screen-${display.index}`}>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={NONE}>Not used</SelectItem>
                  {KINDS.map(({ value, label }) => (
                    <SelectItem key={value} value={value}>
                      {label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          ))
        : null}
      <p className="text-xs text-muted-foreground">
        Applied when you press Save settings.
      </p>
    </div>
  );
}
