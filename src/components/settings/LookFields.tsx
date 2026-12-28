import { useId } from "react";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { FONT_OPTIONS, resolveFontFamily } from "@/lib/fonts";
import type { Look, MediaItem } from "@/types";

/** Same bounds the Rust side keeps a size within. */
const MIN_FONT_SIZE = 16;
const MAX_FONT_SIZE = 200;

/** Stands for "no picture": a select cannot hold an empty value. */
const PLAIN = "plain";

/** Everything that makes up a look, used for the standard one and for themes. */
export default function LookFields({
  look,
  files,
  onChange,
}: {
  look: Look;
  /** The media library, for choosing a background from. */
  files: MediaItem[];
  onChange: (patch: Partial<Look>) => void;
}) {
  const id = useId();
  const backgrounds = files.filter(
    (file) => file.kind === "image" || file.kind === "video",
  );
  const chosen = look.backgroundFile ?? undefined;
  const missing = chosen && !backgrounds.some((file) => file.path === chosen);

  return (
    <>
      <div className="space-y-1.5">
        <Label htmlFor={`${id}-file`}>Behind the words</Label>
        <Select
          value={chosen ?? PLAIN}
          onValueChange={(path) =>
            onChange({ backgroundFile: path === PLAIN ? null : path })
          }
        >
          <SelectTrigger id={`${id}-file`}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={PLAIN}>A plain colour</SelectItem>
            {missing ? (
              <SelectItem value={chosen}>
                {chosen.split(/[\\/]/).pop()}
              </SelectItem>
            ) : null}
            {backgrounds.map((file) => (
              <SelectItem key={file.path} value={file.path}>
                {file.name}
                {file.kind === "video" ? " (video)" : ""}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <p className="text-xs text-muted-foreground">
          Pictures and videos come from your Media page.
        </p>
      </div>

      {chosen ? (
        <div className="space-y-1.5">
          <Label htmlFor={`${id}-dim`}>Darken it — {look.dim}%</Label>
          <input
            id={`${id}-dim`}
            type="range"
            min={0}
            max={90}
            step={5}
            value={look.dim}
            onChange={(event) => onChange({ dim: Number(event.target.value) })}
            className="h-9 w-full cursor-pointer accent-[var(--brand)]"
          />
          <p className="text-xs text-muted-foreground">
            Darker makes the words easier to read.
          </p>
        </div>
      ) : (
        <div className="space-y-1.5">
          <Label htmlFor={`${id}-colour`}>Background colour</Label>
          <div className="flex items-center gap-2">
            <input
              id={`${id}-colour`}
              type="color"
              value={
                /^#[0-9a-f]{6}$/i.test(look.background)
                  ? look.background
                  : "#000000"
              }
              onChange={(event) => onChange({ background: event.target.value })}
              className="h-9 w-12 shrink-0 cursor-pointer rounded-md border border-border/60 bg-transparent p-1"
            />
            <Input
              aria-label="Background colour code"
              value={look.background}
              onChange={(event) => onChange({ background: event.target.value })}
              placeholder="#000000"
            />
          </div>
          <p className="text-xs text-muted-foreground">
            Letters turn dark by themselves on a pale colour.
          </p>
        </div>
      )}

      <div className="space-y-1.5">
        <Label htmlFor={`${id}-size`}>Text size — {look.fontSize}px</Label>
        <div className="flex items-center gap-2">
          <input
            id={`${id}-size`}
            type="range"
            min={MIN_FONT_SIZE}
            max={MAX_FONT_SIZE}
            step={2}
            value={look.fontSize}
            onChange={(event) =>
              onChange({ fontSize: Number(event.target.value) })
            }
            className="h-9 min-w-0 flex-1 cursor-pointer accent-[var(--brand)]"
          />
          <Input
            type="number"
            min={MIN_FONT_SIZE}
            max={MAX_FONT_SIZE}
            value={look.fontSize}
            aria-label="Text size in pixels"
            className="w-20"
            onChange={(event) =>
              onChange({
                fontSize: Math.min(
                  Math.max(
                    Number(event.target.value) || MIN_FONT_SIZE,
                    MIN_FONT_SIZE,
                  ),
                  MAX_FONT_SIZE,
                ),
              })
            }
          />
        </div>
      </div>

      <div className="space-y-1.5 sm:col-span-2">
        <Label htmlFor={`${id}-font`}>Typeface</Label>
        {/* Each option is drawn in its own typeface, to be judged by eye. */}
        <Select
          value={resolveFontFamily(look.fontFamily)}
          onValueChange={(fontFamily) => onChange({ fontFamily })}
        >
          <SelectTrigger id={`${id}-font`}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {FONT_OPTIONS.map((font) => (
              <SelectItem
                key={font.family}
                value={font.family}
                style={{ fontFamily: `"${font.family}"` }}
              >
                {font.label} · {font.description}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
    </>
  );
}
