import { useState } from "react";
import { Copy, Pencil, Plus, Radio, Trash2, Type } from "lucide-react";
import { Link } from "react-router-dom";

import PageHeader, { EmptyHint, Panel } from "@/components/PageHeader";
import PlanList from "@/components/plan/PlanList";
import QuickSearch from "@/components/plan/QuickSearch";
import SlidePreview from "@/components/plan/SlidePreview";
import WordsDialog, { type TypedWords } from "@/components/plan/WordsDialog";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/ui/confirm-dialog";
import { Input } from "@/components/ui/input";
import { usePlans } from "@/hooks/usePlans";
import { useSlideLook } from "@/hooks/useSlideLook";
import { presentationApi } from "@/lib/api";
import { cn } from "@/lib/utils";
import type { PlanEntry } from "@/types";

/** Getting a service ready: everything in it, in order. */
export default function PlanPage() {
  const [error, setError] = useState<string | null>(null);
  const { plans, plan, loaded, select, run, reorder } = usePlans(setError);
  const [newName, setNewName] = useState("");
  const [renaming, setRenaming] = useState<string | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [words, setWords] = useState<TypedWords | null>(null);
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

  function saveWords(draft: TypedWords) {
    if (!plan) {
      return;
    }
    const type = draft.notice ? "announcement" : "text";
    const payload = JSON.stringify({
      kind: "text",
      heading: draft.heading.trim(),
      text: draft.text.trim(),
    });
    setWords(null);
    void run(() =>
      draft.itemId
        ? presentationApi.updatePresentationItem({
            presentationId: plan.id,
            itemId: draft.itemId,
            type,
            payload,
          })
        : presentationApi.addPresentationItem(plan.id, type, payload),
    );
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
              <div className="flex gap-2">
                <div className="flex-1">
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
                </div>
                <Button
                  variant="outline"
                  onClick={() =>
                    setWords({ notice: false, heading: "", text: "" })
                  }
                >
                  <Type className="size-4" /> Own words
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
                <div className="grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-2 border-t border-border/60 pt-3">
                  {opened.slides.map((slide) => (
                    <SlidePreview
                      key={slide.id}
                      item={slide}
                      look={look}
                      className="rounded-md"
                    />
                  ))}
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
