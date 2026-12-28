import { useEffect, useRef, useState } from "react";
import {
  BookOpen,
  Image,
  ListPlus,
  MonitorPlay,
  Music,
  Search,
  Video,
  Volume2,
} from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { presentationApi } from "@/lib/api";
import { cn } from "@/lib/utils";
import type { QuickResult } from "@/types";

const ICONS = {
  song: Music,
  scripture: BookOpen,
  image: Image,
  video: Video,
  audio: Volume2,
};

/**
 * One box that finds songs, Bible passages and media.
 *
 * Enter does the obvious thing for the screen it is on: show it during a
 * service (`onShow` given), add it while planning.
 */
export default function QuickSearch({
  onShow,
  onAdd,
}: {
  onShow?: (result: QuickResult) => void;
  /** Absent when there is no plan to add to. */
  onAdd?: (result: QuickResult) => void;
}) {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<QuickResult[] | null>(null);
  const [index, setIndex] = useState(0);
  const input = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (query.trim().length < 2) {
      setResults(null);
      return undefined;
    }
    let stale = false;
    const timer = window.setTimeout(() => {
      presentationApi
        .quickSearch(query)
        .catch(() => [])
        .then((found) => {
          if (!stale) {
            setResults(found);
            setIndex(0);
          }
        });
    }, 120);
    return () => {
      stale = true;
      window.clearTimeout(timer);
    };
  }, [query]);

  // "/" or Ctrl/Cmd+K jumps here from anywhere on the page.
  useEffect(() => {
    const focus = (event: KeyboardEvent) => {
      const typing = (event.target as Element | null)?.closest?.(
        "input, textarea, [role='dialog']",
      );
      const shortcut =
        ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") ||
        (event.key === "/" && !typing);
      if (shortcut) {
        event.preventDefault();
        input.current?.focus();
        input.current?.select();
      }
    };
    window.addEventListener("keydown", focus);
    return () => window.removeEventListener("keydown", focus);
  }, []);

  function finish(action: ((result: QuickResult) => void) | undefined, result: QuickResult) {
    if (!action) {
      return;
    }
    action(result);
    setQuery("");
    input.current?.blur();
  }

  return (
    <div className="relative">
      <Search className="absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
      <Input
        ref={input}
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            setQuery("");
            input.current?.blur();
          }
          if (!results?.length) {
            return;
          }
          if (event.key === "ArrowDown" || event.key === "ArrowUp") {
            event.preventDefault();
            const step = event.key === "ArrowDown" ? 1 : results.length - 1;
            setIndex((index + step) % results.length);
          }
          if (event.key === "Enter") {
            finish(onShow ?? onAdd, results[index]);
          }
        }}
        placeholder="Find a song, a verse or a picture"
        aria-label="Find a song, a verse or a picture"
        className="pl-8"
      />
      {results ? (
        <div className="absolute inset-x-0 top-full z-30 mt-1 max-h-[60vh] overflow-y-auto rounded-lg border border-border bg-popover p-1 shadow-xl">
          {results.length === 0 ? (
            <p className="px-3 py-2 text-sm text-muted-foreground">
              Nothing found. Try a title, a few words, or a verse like John 3:16.
            </p>
          ) : (
            results.map((result, position) => {
              const Icon = ICONS[result.kind];
              return (
                <div
                  key={`${result.title}-${position}`}
                  className={cn(
                    "flex items-center gap-2 rounded-md px-2 py-1.5",
                    position === index && "bg-accent",
                  )}
                  onMouseMove={() => setIndex(position)}
                >
                  <Icon className="size-4 shrink-0 text-muted-foreground" />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm font-medium">
                      {result.title}
                    </span>
                    <span className="block truncate text-xs text-muted-foreground">
                      {result.detail}
                    </span>
                  </span>
                  {onShow ? (
                    <Button
                      size="sm"
                      variant="success"
                      onClick={() => finish(onShow, result)}
                    >
                      <MonitorPlay className="size-3.5" /> Show
                    </Button>
                  ) : null}
                  {onAdd ? (
                    <Button
                      size="sm"
                      variant="outline"
                      onClick={() => finish(onAdd, result)}
                    >
                      <ListPlus className="size-3.5" /> Add
                    </Button>
                  ) : null}
                </div>
              );
            })
          )}
        </div>
      ) : null}
    </div>
  );
}
