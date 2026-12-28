import { useEffect, useState } from "react";
import { ChevronDown, ChevronUp, Type, X } from "lucide-react";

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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { mediaApi } from "@/lib/api";
import { moveItem } from "@/lib/live";
import { mediaUrl } from "@/lib/media";
import type { ContentPayload, MediaItem } from "@/types";

type Loop = Extract<ContentPayload, { kind: "loop" }>;

const NEW: Loop = {
  kind: "loop",
  title: "Announcements",
  seconds: 8,
  slides: [{ kind: "text", heading: "", text: "" }],
};

/** True for a notice nobody has written anything in. */
function isBlank(slide: ContentPayload): boolean {
  return (
    slide.kind === "text" && !slide.heading?.trim() && !slide.text.trim()
  );
}

/** Adds or changes a set of notices and pictures that take turns. */
export default function LoopDialog({
  loop,
  onSave,
  onClose,
}: {
  /** The one being changed; absent for a new one. */
  loop?: Loop;
  onSave: (loop: Loop) => void;
  onClose: () => void;
}) {
  const [draft, setDraft] = useState(loop ?? NEW);
  const [pictures, setPictures] = useState<MediaItem[]>([]);
  const { slides } = draft;
  const filled = slides.filter((slide) => !isBlank(slide));

  useEffect(() => {
    mediaApi
      .listMedia()
      .then((files) => setPictures(files.filter((f) => f.kind === "image")))
      .catch(() => undefined);
  }, []);

  const setSlides = (next: ContentPayload[]) =>
    setDraft({ ...draft, slides: next });
  const change = (index: number, patch: { heading?: string; text?: string }) =>
    setSlides(
      slides.map((slide, at) =>
        at === index && slide.kind === "text" ? { ...slide, ...patch } : slide,
      ),
    );

  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())}>
      <DialogContent className="max-h-[90vh] max-w-xl grid-rows-[auto_auto_minmax(0,1fr)_auto_auto]">
        <DialogHeader>
          <DialogTitle>
            {loop ? "Edit announcements" : "Add announcements"}
          </DialogTitle>
          <DialogDescription>
            These take turns on the screen, over and over, until you press Next.
          </DialogDescription>
        </DialogHeader>
        <div className="grid grid-cols-[1fr_11rem] gap-3">
          <div className="space-y-1.5">
            <Label htmlFor="loop-title">Name in the plan</Label>
            <Input
              id="loop-title"
              value={draft.title}
              onChange={(event) =>
                setDraft({ ...draft, title: event.target.value })
              }
            />
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="loop-seconds">Each one stays up for</Label>
            <Select
              value={String(draft.seconds)}
              onValueChange={(value) =>
                setDraft({ ...draft, seconds: Number(value) })
              }
            >
              <SelectTrigger id="loop-seconds">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {[5, 8, 10, 15, 20, 30].map((seconds) => (
                  <SelectItem key={seconds} value={String(seconds)}>
                    {seconds} seconds
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
        </div>

        <ul className="space-y-2 overflow-y-auto pr-1">
          {slides.map((slide, index) => (
            <li
              key={index}
              className="flex gap-2 rounded-lg border border-border/60 p-2"
            >
              <div className="min-w-0 flex-1 space-y-1.5">
                {slide.kind === "text" ? (
                  <>
                    <Input
                      value={slide.heading ?? ""}
                      aria-label={`Heading ${index + 1}`}
                      placeholder="Youth night"
                      onChange={(event) =>
                        change(index, { heading: event.target.value })
                      }
                    />
                    <Textarea
                      value={slide.text}
                      aria-label={`Words ${index + 1}`}
                      placeholder="Friday at 7, in the hall"
                      className="min-h-16"
                      onChange={(event) =>
                        change(index, { text: event.target.value })
                      }
                    />
                  </>
                ) : slide.kind === "media" ? (
                  <div className="flex items-center gap-2 text-sm">
                    <img
                      src={mediaUrl(slide.path)}
                      alt=""
                      className="h-12 w-20 rounded object-cover"
                    />
                    <span className="truncate">
                      {slide.path.split(/[\\/]/).pop()}
                    </span>
                  </div>
                ) : null}
              </div>
              <div className="flex flex-col">
                <Step
                  label={`Move ${index + 1} up`}
                  disabled={index === 0}
                  onClick={() => setSlides(moveItem(slides, index, index - 1))}
                >
                  <ChevronUp className="size-4" />
                </Step>
                <Step
                  label={`Move ${index + 1} down`}
                  disabled={index === slides.length - 1}
                  onClick={() => setSlides(moveItem(slides, index, index + 1))}
                >
                  <ChevronDown className="size-4" />
                </Step>
                <Step
                  label={`Remove ${index + 1}`}
                  onClick={() => setSlides(slides.filter((_, at) => at !== index))}
                >
                  <X className="size-4" />
                </Step>
              </div>
            </li>
          ))}
        </ul>

        <div className="flex gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() =>
              setSlides([...slides, { kind: "text", heading: "", text: "" }])
            }
          >
            <Type className="size-3.5" /> Add words
          </Button>
          {pictures.length > 0 ? (
            <Select
              // Always empty: choosing adds the picture to the list above.
              value=""
              onValueChange={(path) =>
                setSlides([
                  ...slides.filter((slide) => !isBlank(slide)),
                  { kind: "media", path, mediaKind: "image" },
                ])
              }
            >
              <SelectTrigger className="h-8 w-44" aria-label="Add a picture">
                <SelectValue placeholder="Add a picture" />
              </SelectTrigger>
              <SelectContent>
                {pictures.map((picture) => (
                  <SelectItem key={picture.id} value={picture.path}>
                    {picture.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          ) : null}
        </div>

        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button
            disabled={filled.length === 0}
            onClick={() => onSave({ ...draft, slides: filled })}
          >
            {loop ? "Save" : "Add to plan"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function Step({
  label,
  ...props
}: { label: string } & React.ComponentProps<"button">) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      className="rounded p-1 text-muted-foreground hover:text-foreground disabled:opacity-30"
      {...props}
    />
  );
}
