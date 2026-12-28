import { useState } from "react";
import {
  Copy,
  Pencil,
  Plus,
  Presentation,
  Radio,
  Repeat,
  Timer,
  Trash2,
  Type,
} from "lucide-react";
import { Link } from "react-router-dom";

import PageHeader, { EmptyHint, Panel } from "@/components/PageHeader";
import CountdownDialog from "@/components/plan/CountdownDialog";
import LoopDialog from "@/components/plan/LoopDialog";
import PlanList from "@/components/plan/PlanList";
import QuickSearch from "@/components/plan/QuickSearch";
import SlidePreview from "@/components/plan/SlidePreview";
import WordsDialog, { type TypedWords } from "@/components/plan/WordsDialog";
import ThemeSelect from "@/components/settings/ThemeSelect";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { usePlans } from "@/hooks/usePlans";
import { useSlideLook } from "@/hooks/useSlideLook";
import { presentationApi } from "@/lib/api";
import { importDeck } from "@/lib/deck";
import { cn } from "@/lib/utils";
import type { ContentPayload, PlanEntry } from "@/types";

/** An item being written: a new one, or `itemId` when it is being changed. */
interface Draft<K extends ContentPayload["kind"]> {
  itemId?: string;
  payload?: Extract<ContentPayload, { kind: K }>;
}

/** Getting a service ready: everything in it, in order. */
export default function PlanPage() {
  const [error, setError] = useState<string | null>(null);
  const { plans, plan, loaded, select, run, reorder } = usePlans(setError);
  const [newName, setNewName] = useState("");
  const [renaming, setRenaming] = useState<string | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [words, setWords] = useState<TypedWords | null>(null);
  const [countdown, setCountdown] = useState<Draft<"countdown"> | null>(null);
  const [loop, setLoop] = useState<Draft<"loop"> | null>(null);
  const [importing, setImporting] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [openId, setOpenId] = useState<string>();
  const look = useSlideLook();
  const opened = plan?.entries.find((entry) => entry.itemId === openId);

  async function create() {
    const name = newName.trim();
    if (!name) {
      return;
    }
    const created = await run(() => presentationApi.createPresentation(name));
    if (created) {
      setNewName("");
      select(created.id);
    }
  }

  /** Adds an item to the plan, or changes the one named. */
  function store(type: string, payload: ContentPayload, itemId?: string) {
    if (!plan) {
      return;
    }
    const json = JSON.stringify(payload);
    void run(() =>
      itemId
        ? presentationApi.updatePresentationItem({
            presentationId: plan.id,
            itemId,
            type,
            payload: json,
          })
        : presentationApi.addPresentationItem(plan.id, type, json),
    );
  }

  function saveWords(draft: TypedWords) {
    setWords(null);
    store(
      draft.notice ? "announcement" : "text",
      {
        kind: "text",
        heading: draft.heading.trim(),
        text: draft.text.trim(),
      },
      draft.itemId,
    );
  }

  async function bringInSlides() {
    if (!plan) {
      return;
    }
    setNotice(null);
    setError(null);
    try {
      const deck = await importDeck(setImporting);
      if (deck) {
        await run(() =>
          presentationApi.addPresentationItem(plan.id, "deck", deck.payload),
        );
        if (deck.wordsOnly) {
          setNotice(
            "Only the words came in, because this computer has neither PowerPoint nor LibreOffice. For the full design, save the file as a PDF and bring that in.",
          );
        }
      }
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setImporting(null);
    }
  }

  function edit(entry: PlanEntry) {
    const payload = entry.slides[0]?.payload;
    if (payload?.kind === "text") {
      setWords({
        itemId: entry.itemId,
        notice: entry.typeName === "announcement",
        heading: payload.heading ?? "",
        text: payload.text,
      });
    } else if (payload?.kind === "countdown") {
      setCountdown({ itemId: entry.itemId, payload });
    } else if (payload?.kind === "loop") {
      setLoop({ itemId: entry.itemId, payload });
    }
  }

  function rename() {
    if (plan && renaming?.trim() && renaming.trim() !== plan.name) {
      void run(() => presentationApi.renamePresentation(plan.id, renaming));
    }
    setRenaming(null);
  }

  return (
    <>
      <PageHeader
        title="Plan"
        subtitle="Put the service in order before it starts"
        actions={
          <Button asChild size="sm" variant="success">
            <Link to="/live">
              <Radio className="size-3.5" /> Go live
            </Link>
          </Button>
        }
      />

      {error ? (
        <p
          role="alert"
          className="rounded-md border border-destructive/30 bg-destructive/10 px-3 py-2 text-sm text-destructive"
        >
          {error}
        </p>
      ) : null}

      {importing ?? notice ? (
        <p
          role="status"
          className="rounded-md border border-border bg-muted px-3 py-2 text-sm"
        >
          {importing ?? notice}
        </p>
      ) : null}

      <div className="grid gap-4 md:grid-cols-[15rem_1fr]">
        <Panel title="Services">
          <div className="flex gap-2">
            <Input
              value={newName}
              onChange={(event) => setNewName(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") {
                  void create();
                }
              }}
              placeholder="Sunday morning"
              aria-label="Name of the new service"
            />
            <Button
              size="icon"
              aria-label="Create service"
              disabled={!newName.trim()}
              onClick={() => void create()}
            >
              <Plus className="size-4" />
            </Button>
          </div>
          <ul className="mt-3 space-y-0.5">
            {plans.map((item) => (
              <li key={item.id}>
                <button
                  type="button"
                  onClick={() => select(item.id)}
                  className={cn(
                    "w-full truncate rounded-md px-2.5 py-2 text-left text-sm hover:bg-accent",
                    plan?.id === item.id && "bg-accent font-medium",
                  )}
                >
                  {item.name}
                </button>
              </li>
            ))}
          </ul>
        </Panel>

        {plan ? (
          <Panel
            title={plan.name}
            actions={
              <div className="flex gap-1">
                <IconButton label="Rename" onClick={() => setRenaming(plan.name)}>
                  <Pencil className="size-4" />
                </IconButton>
                <IconButton
                  label="Make a copy"
                  onClick={() =>
                    void run(() =>
                      presentationApi.duplicatePresentation(plan.id),
                    ).then((copy) => copy && select(copy.id))
                  }
                >
                  <Copy className="size-4" />
                </IconButton>
                <IconButton label="Delete" onClick={() => setDeleting(true)}>
                  <Trash2 className="size-4" />
                </IconButton>
              </div>
            }
          >
            <div className="space-y-3">
              {renaming !== null ? (
                <Input
                  autoFocus
                  aria-label="Service name"
                  value={renaming}
                  onChange={(event) => setRenaming(event.target.value)}
                  onBlur={rename}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") {
                      rename();
                    } else if (event.key === "Escape") {
                      setRenaming(null);
                    }
                  }}
                />
              ) : null}
              <QuickSearch
                onAdd={(result) =>
                  void run(() =>
                    presentationApi.addPresentationItem(
                      plan.id,
                      result.typeName,
                      result.payload,
                    ),
                  )
                }
              />
              <div className="flex flex-wrap items-center gap-1.5">
                <span className="mr-1 text-xs text-muted-foreground">
                  Or add
                </span>
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() =>
                    setWords({ notice: false, heading: "", text: "" })
                  }
                >
                  <Type className="size-3.5" /> Own words
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() => setCountdown({})}
                >
                  <Timer className="size-3.5" /> Countdown
                </Button>
                <Button size="sm" variant="outline" onClick={() => setLoop({})}>
                  <Repeat className="size-3.5" /> Announcements
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={importing !== null}
                  onClick={() => void bringInSlides()}
                >
                  <Presentation className="size-3.5" /> PowerPoint or PDF
                </Button>
              </div>
              <PlanList
                entries={plan.entries}
                activeId={openId}
                onOpen={(entry) =>
                  setOpenId(entry.itemId === openId ? undefined : entry.itemId)
                }
                onReorder={reorder}
                onEdit={edit}
                onRemove={(entry) =>
                  void run(() =>
                    presentationApi.removePresentationItem(
                      plan.id,
                      entry.itemId,
                    ),
                  )
                }
              />
              {opened?.slides.length ? (
                <div className="space-y-3 border-t border-border/60 pt-3">
                  {look.themes.length > 0 ? (
                    <div className="flex items-center gap-2">
                      <Label htmlFor="item-theme">Theme</Label>
                      <div className="w-52">
                        <ThemeSelect
                          id="item-theme"
                          themes={look.themes}
                          value={opened.themeId}
                          standard="As set in Settings"
                          onChange={(theme) =>
                            void run(() =>
                              presentationApi.setPresentationItemTheme(
                                plan.id,
                                opened.itemId,
                                theme ?? undefined,
                              ),
                            )
                          }
                        />
                      </div>
                    </div>
                  ) : null}
                  <div className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-2">
                    {opened.slides.map((slide) => (
                      <SlidePreview
                        key={slide.id}
                        item={slide}
                        look={look}
                        className="rounded-md"
                      />
                    ))}
                  </div>
                </div>
              ) : null}
            </div>
          </Panel>
        ) : loaded ? (
          <Panel title="Start here">
            <EmptyHint>
              Name your first service on the left, then add songs, verses and
              pictures to it.
            </EmptyHint>
          </Panel>
        ) : null}
      </div>

      {words ? (
        <WordsDialog
          words={words}
          onSave={saveWords}
          onClose={() => setWords(null)}
        />
      ) : null}
      {countdown ? (
        <CountdownDialog
          countdown={countdown.payload}
          onSave={(payload) => {
            store("countdown", payload, countdown.itemId);
            setCountdown(null);
          }}
          onClose={() => setCountdown(null)}
        />
      ) : null}
      {loop ? (
        <LoopDialog
          loop={loop.payload}
          onSave={(payload) => {
            store("loop", payload, loop.itemId);
            setLoop(null);
          }}
          onClose={() => setLoop(null)}
        />
      ) : null}
      {deleting && plan ? (
        <ConfirmDialog
          title={`Delete “${plan.name}”?`}
          description="The songs, verses and pictures in it stay in your library."
          action="Delete"
          onConfirm={() =>
            void run(() => presentationApi.deletePresentation(plan.id))
          }
          onClose={() => setDeleting(false)}
        />
      ) : null}
    </>
  );
}

function IconButton({
  label,
  onClick,
  children,
}: {
  label: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <Button
      variant="ghost"
      size="icon"
      className="size-8"
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      {children}
    </Button>
  );
}
