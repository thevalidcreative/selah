import { useEffect, useState } from "react";
import { BookOpen, Download, Ear, ListPlus, MonitorPlay, Pencil, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { useBooks } from "@/hooks/useBooks";
import { useLiveSession } from "@/hooks/useLiveSession";
import { useSettings } from "@/hooks/useSettings";
import { bibleApi, presentationApi, speechApi } from "@/lib/api";
import { formatReference } from "@/lib/reference";
import { cn } from "@/lib/utils";
import type { Passage, SpeechLevelEvent } from "@/types";

/**
 * Listens to the room and suggests the verses it hears.
 *
 * A verse is only ever a *suggestion*: nothing reaches the screen until the
 * operator presses Show.
 */
export default function ListeningPanel({
  onAdd,
  onError,
}: {
  /** Adds a stored item to the plan. Absent when no plan is open. */
  onAdd?: (type: string, payload: string) => void;
  onError: (message: string | null) => void;
}) {
  const { settings } = useSettings();
  const { bookNames } = useBooks();
  const session = useLiveSession();
  const { feed, listening, pending, sound, speechState, dismissPending } =
    session;
  const [fallbackId, setFallbackId] = useState<string>();
  const [editing, setEditing] = useState<Passage | null>(null);
  const [showFeed, setShowFeed] = useState(false);
  const [saved, setSaved] = useState<string>();

  useEffect(() => {
    bibleApi
      .listBibleTranslations()
      .then((list) => setFallbackId(list[0]?.translation.id))
      .catch(() => undefined);
  }, []);

  // Edited words belong to one suggestion; a new one starts fresh.
  useEffect(() => setEditing(null), [pending?.id]);

  const translationId = settings?.general.defaultTranslationId ?? fallbackId;
  const found = pending?.results.find(
    (result) => result.content.type === "scripture",
  );
  const reference = found?.content.reference;
  const last = [...feed].reverse().find((entry) => !entry.empty);

  /** The suggestion as a plan item. */
  function payload(): string {
    return JSON.stringify({
      kind: "passageRef",
      translationId,
      bookId: reference?.bookId,
      chapter: reference?.chapter,
      startVerse: reference?.startVerse ?? null,
      endVerse: reference?.endVerse ?? null,
      reference: reference ? formatReference(reference, bookNames) : "",
    });
  }

  async function attempt(action: () => Promise<unknown>, done = true) {
    if (!translationId) {
      onError("Add a Bible before showing verses.");
      return;
    }
    try {
      await action();
      onError(null);
      if (done) {
        dismissPending();
      }
    } catch (e: unknown) {
      onError(e instanceof Error ? e.message : String(e));
    }
  }

  return (
    <section
      aria-label="Listening"
      className="flex flex-col gap-2 rounded-lg border border-border/70 bg-card p-3"
    >
      <div className="flex items-center justify-between gap-2">
        <h2 className="flex items-center gap-1.5 text-xs font-semibold text-muted-foreground">
          <Ear className="size-3.5" />
          {listening ? "Listening for verses" : "Not listening"}
        </h2>
        <Button
          size="sm"
          variant="outline"
          disabled={session.busy}
          onClick={() => void (listening ? session.stop() : session.start())}
        >
          {listening ? "Stop" : session.busy ? "Starting…" : "Listen"}
        </Button>
      </div>

      {reference ? (
        <div className="space-y-2 rounded-md border border-brand/40 bg-brand/8 p-2.5">
          <p className="flex items-center gap-1.5 font-semibold">
            <BookOpen className="size-4 text-brand" />
            {formatReference(reference, bookNames)}
          </p>
          {found?.quoted ? (
            <p className="text-xs text-muted-foreground">
              These words were quoted.
            </p>
          ) : null}
          {editing ? (
            <Textarea
              aria-label="Words to show"
              value={editing.text}
              onChange={(event) =>
                setEditing({ ...editing, text: event.target.value })
              }
            />
          ) : null}
          <div className="flex flex-wrap gap-1.5">
            <Button
              size="sm"
              variant="success"
              onClick={() =>
                void attempt(() =>
                  editing
                    ? presentationApi.projectPassage(editing)
                    : presentationApi.showPayload("scripture", payload()),
                )
              }
            >
              <MonitorPlay className="size-3.5" /> Show
            </Button>
            {onAdd ? (
              <Button
                size="sm"
                variant="outline"
                onClick={() => {
                  onAdd("scripture", payload());
                  dismissPending();
                }}
              >
                <ListPlus className="size-3.5" /> Add
              </Button>
            ) : null}
            {!editing ? (
              <Button
                size="sm"
                variant="ghost"
                aria-label="Edit words"
                title="Edit words"
                onClick={() =>
                  void attempt(async () => {
                    setEditing(
                      await bibleApi.getPassage({
                        translationId: translationId ?? "",
                        ...reference,
                      }),
                    );
                  }, false)
                }
              >
                <Pencil className="size-3.5" />
              </Button>
            ) : null}
            <Button
              size="sm"
              variant="ghost"
              aria-label="Not now"
              title="Not now"
              onClick={dismissPending}
            >
              <X className="size-3.5" />
            </Button>
          </div>
        </div>
      ) : null}

      {listening ? <SoundMeter sound={sound} heard={Boolean(last)} /> : null}
      {session.error ?? speechState?.lastError ? (
        <p className="text-xs text-destructive">
          {session.error ?? speechState?.lastError}
        </p>
      ) : null}
      {last ? (
        <button
          type="button"
          className="text-left text-xs text-muted-foreground hover:text-foreground"
          title={showFeed ? "Show less" : "Show everything heard"}
          onClick={() => setShowFeed(!showFeed)}
        >
          {showFeed ? (
            <span className="block max-h-40 space-y-1 overflow-y-auto">
              {[...feed]
                .reverse()
                .filter((entry) => !entry.empty)
                .map((entry) => (
                  <span key={entry.id} className="block">
                    {entry.text}
                  </span>
                ))}
            </span>
          ) : (
            <span className="line-clamp-2">“{last.text}”</span>
          )}
        </button>
      ) : null}
      {showFeed ? (
        <Button
          size="sm"
          variant="ghost"
          className="self-start"
          onClick={() =>
            void speechApi
              .saveSermonNotes()
              .then((path) => path && setSaved(path))
              .catch((e: unknown) =>
                onError(e instanceof Error ? e.message : String(e)),
              )
          }
        >
          <Download className="size-3.5" /> Save what was said
        </Button>
      ) : null}
      {showFeed && saved ? (
        <p className="text-xs break-all text-success">Saved to {saved}</p>
      ) : null}
    </section>
  );
}

/** Shows that the microphone works, before any words have come through. */
function SoundMeter({
  sound,
  heard,
}: {
  sound: SpeechLevelEvent | null;
  heard: boolean;
}) {
  if (sound?.silent) {
    return (
      <p role="alert" className="text-xs text-warning">
        No sound is coming from the microphone. Check that it is on, that the
        right one is chosen in Settings → Microphone, and that this computer
        lets Selah use it.
      </p>
    );
  }
  // Loudness is heard in ratios, so 60 dB of it is spread over the bar.
  const level = sound?.level
    ? Math.max(0, 1 + Math.log10(sound.level) / 3) * 100
    : 0;
  return (
    <div className="space-y-1">
      <div
        role="meter"
        aria-label="Sound from the microphone"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(level)}
        className="h-1.5 overflow-hidden rounded-full bg-muted"
      >
        <div
          className={cn(
            "h-full rounded-full transition-[width] duration-150",
            sound?.speaking ? "bg-success" : "bg-muted-foreground/50",
          )}
          style={{ width: `${level}%` }}
        />
      </div>
      {!heard ? (
        <p className="text-xs text-muted-foreground">
          {sound?.speaking
            ? "Hearing someone speak…"
            : "Say something. The words appear here after a short pause."}
        </p>
      ) : null}
    </div>
  );
}
