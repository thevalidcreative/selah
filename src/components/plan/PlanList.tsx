import { useRef, useState } from "react";
import {
  BookOpen,
  GripVertical,
  Image,
  Megaphone,
  Music,
  Pencil,
  Presentation,
  Repeat,
  Timer,
  TriangleAlert,
  Type,
  Video,
  X,
} from "lucide-react";

import { EmptyHint } from "@/components/PageHeader";
import { moveItem } from "@/lib/live";
import { cn } from "@/lib/utils";
import type { PlanEntry } from "@/types";

const ICONS: Record<string, typeof Music> = {
  song: Music,
  scripture: BookOpen,
  image: Image,
  video: Video,
  announcement: Megaphone,
  countdown: Timer,
  loop: Repeat,
  deck: Presentation,
};

/** True for items that were made in the plan itself. */
function editable(entry: PlanEntry): boolean {
  return (
    entry.typeName !== "deck" &&
    entry.slides.length === 1 &&
    ["text", "countdown", "loop"].includes(entry.slides[0].payload.kind)
  );
}

/**
 * The order of the service.
 *
 * Rows are moved by the grip: dragged with a pointer, or with the arrow keys
 * when the grip has the keyboard. Pointer events are used because the browser's
 * own drag and drop does not work inside a Tauri window on Windows.
 */
export default function PlanList({
  entries,
  activeId,
  onOpen,
  onReorder,
  onRemove,
  onEdit,
}: {
  entries: PlanEntry[];
  /** The item on the screen, or being edited. */
  activeId?: string;
  onOpen: (entry: PlanEntry) => void;
  /** Absent when the plan may not be changed here. */
  onReorder?: (entries: PlanEntry[]) => void;
  onRemove?: (entry: PlanEntry) => void;
  onEdit?: (entry: PlanEntry) => void;
}) {
  const list = useRef<HTMLUListElement | null>(null);
  const [drag, setDrag] = useState<{ from: number; to: number } | null>(null);

  if (entries.length === 0) {
    return (
      <EmptyHint className="px-2 py-3">
        Nothing here yet. Search for a song, a verse or a picture and add it.
      </EmptyHint>
    );
  }

  /** The row under the pointer. */
  function rowAt(y: number): number {
    const rows = [...(list.current?.children ?? [])];
    const index = rows.findIndex(
      (row) => y < row.getBoundingClientRect().bottom,
    );
    return index === -1 ? rows.length - 1 : index;
  }

  return (
    <ul ref={list} className="flex flex-col gap-0.5">
      {entries.map((entry, index) => {
        const Icon = entry.problem
          ? TriangleAlert
          : (ICONS[entry.typeName] ?? Type);
        const count = entry.slides.length;
        return (
          <li
            key={entry.itemId}
            className={cn(
              "group relative flex items-center rounded-md text-sm hover:bg-accent",
              activeId === entry.itemId && "bg-brand/12 text-brand",
              drag?.from === index && "opacity-40",
              drag &&
                drag.to === index &&
                drag.from !== index &&
                (drag.to > drag.from
                  ? "shadow-[0_2px_0_0_var(--brand)]"
                  : "shadow-[0_-2px_0_0_var(--brand)]"),
            )}
          >
            {onReorder ? (
              <button
                type="button"
                aria-label={`Move ${entry.title}`}
                title="Drag to move"
                className="cursor-grab touch-none rounded p-1.5 text-muted-foreground/60 outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring active:cursor-grabbing"
                onPointerDown={(event) => {
                  event.currentTarget.setPointerCapture(event.pointerId);
                  setDrag({ from: index, to: index });
                }}
                onPointerMove={(event) => {
                  if (drag) {
                    setDrag({ from: drag.from, to: rowAt(event.clientY) });
                  }
                }}
                onPointerUp={() => {
                  if (drag && drag.from !== drag.to) {
                    onReorder(moveItem(entries, drag.from, drag.to));
                  }
                  setDrag(null);
                }}
                onPointerCancel={() => setDrag(null)}
                onKeyDown={(event) => {
                  const step =
                    event.key === "ArrowUp"
                      ? -1
                      : event.key === "ArrowDown"
                        ? 1
                        : 0;
                  const to = index + step;
                  if (step === 0) {
                    return;
                  }
                  // Not a slide change: the arrows move this row.
                  event.preventDefault();
                  event.stopPropagation();
                  if (to >= 0 && to < entries.length) {
                    onReorder(moveItem(entries, index, to));
                  }
                }}
              >
                <GripVertical className="size-3.5" />
              </button>
            ) : null}
            <button
              type="button"
              className="flex min-w-0 flex-1 items-center gap-2 py-1.5 pl-1 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring"
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => onOpen(entry)}
            >
              <Icon
                className={cn(
                  "size-3.5 shrink-0",
                  entry.problem ? "text-warning" : "opacity-70",
                )}
              />
              <span className="min-w-0 flex-1">
                <span className="block truncate">{entry.title}</span>
                {entry.problem ? (
                  <span className="block text-xs text-warning">
                    {entry.problem}
                  </span>
                ) : null}
              </span>
              {count > 1 ? (
                <span className="text-xs text-muted-foreground">{count}</span>
              ) : null}
            </button>
            {onEdit && editable(entry) ? (
              <RowButton
                label={`Edit ${entry.title}`}
                onClick={() => onEdit(entry)}
              >
                <Pencil className="size-3.5" />
              </RowButton>
            ) : null}
            {onRemove ? (
              <RowButton
                label={`Remove ${entry.title}`}
                onClick={() => onRemove(entry)}
              >
                <X className="size-3.5" />
              </RowButton>
            ) : null}
          </li>
        );
      })}
    </ul>
  );
}

function RowButton({
  label,
  onClick,
  children,
}: {
  label: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onMouseDown={(event) => event.preventDefault()}
      onClick={onClick}
      className="rounded p-1.5 text-muted-foreground opacity-0 outline-none group-hover:opacity-100 hover:text-foreground focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring"
    >
      {children}
    </button>
  );
}
