import { useState } from "react";
import { Plus, Trash2 } from "lucide-react";

import { EmptyHint, Panel } from "@/components/PageHeader";
import SlidePreview from "@/components/plan/SlidePreview";
import LookFields from "@/components/settings/LookFields";
import ThemeSelect from "@/components/settings/ThemeSelect";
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
import type { ScreenSettings } from "@/lib/look";
import type { ContentPayload, Look, MediaItem, Theme } from "@/types";

const SAMPLE: ContentPayload = {
  kind: "text",
  heading: "Psalm 23:1",
  text: "The Lord is my shepherd; I shall lack nothing.",
};

function LookPreview({ look, className }: { look: Look; className?: string }) {
  return (
    <SlidePreview
      item={{ payload: SAMPLE }}
      look={{ ...look, themes: [], screenWidth: 1920 }}
      className={className}
    />
  );
}

/** Extra looks, and which of them songs and Bible verses use. */
export default function ThemesPanel({
  presentation,
  files,
  onChange,
}: {
  presentation: ScreenSettings;
  files: MediaItem[];
  onChange: (patch: Partial<ScreenSettings>) => void;
}) {
  const [editing, setEditing] = useState<Theme | null>(null);
  const themes = presentation.themes ?? [];
  const isNew = !themes.some((theme) => theme.id === editing?.id);

  function keep(theme: Theme) {
    onChange({
      themes: isNew
        ? [...themes, theme]
        : themes.map((each) => (each.id === theme.id ? theme : each)),
    });
    setEditing(null);
  }

  function remove(id: string) {
    onChange({
      themes: themes.filter((theme) => theme.id !== id),
      songThemeId:
        presentation.songThemeId === id ? null : presentation.songThemeId,
      scriptureThemeId:
        presentation.scriptureThemeId === id
          ? null
          : presentation.scriptureThemeId,
    });
    setEditing(null);
  }

  return (
    <Panel
      title="Themes"
      actions={
        <Button
          size="sm"
          variant="outline"
          onClick={() =>
            // Starts from the standard look, so only the difference is chosen.
            setEditing({
              id: crypto.randomUUID(),
              name: "",
              background: presentation.background,
              backgroundFile: presentation.backgroundFile,
              dim: presentation.dim,
              fontSize: presentation.fontSize,
              fontFamily: presentation.fontFamily,
            })
          }
        >
          <Plus className="size-3.5" /> New theme
        </Button>
      }
    >
      {themes.length === 0 ? (
        <EmptyHint>
          Everything uses the look above. Make a theme to give songs, Bible
          verses or one part of a service a look of its own.
        </EmptyHint>
      ) : (
        <div className="space-y-4">
          <ul className="grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-3">
            {themes.map((theme) => (
              <li key={theme.id}>
                <button
                  type="button"
                  className="w-full overflow-hidden rounded-lg border border-border text-left outline-none hover:border-muted-foreground/60 focus-visible:ring-2 focus-visible:ring-ring"
                  aria-label={`Edit theme ${theme.name}`}
                  onClick={() => setEditing(theme)}
                >
                  <LookPreview look={theme} />
                  <span className="block truncate px-2.5 py-1.5 text-sm">
                    {theme.name}
                  </span>
                </button>
              </li>
            ))}
          </ul>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-1.5">
              <Label htmlFor="song-theme">Songs use</Label>
              <ThemeSelect
                id="song-theme"
                themes={themes}
                value={presentation.songThemeId}
                standard="The look above"
                onChange={(songThemeId) => onChange({ songThemeId })}
              />
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="scripture-theme">Bible verses use</Label>
              <ThemeSelect
                id="scripture-theme"
                themes={themes}
                value={presentation.scriptureThemeId}
                standard="The look above"
                onChange={(scriptureThemeId) => onChange({ scriptureThemeId })}
              />
            </div>
          </div>
          <p className="text-xs text-muted-foreground">
            On the Plan page you can also choose a theme for one item.
          </p>
        </div>
      )}

      {editing ? (
        <Dialog
          open
          onOpenChange={(open) => (open ? undefined : setEditing(null))}
        >
          <DialogContent className="max-h-[90vh] max-w-xl overflow-y-auto">
            <DialogHeader>
              <DialogTitle>{isNew ? "New theme" : "Edit theme"}</DialogTitle>
              <DialogDescription>
                Press Save settings afterwards to use it on the screen.
              </DialogDescription>
            </DialogHeader>
            <LookPreview look={editing} className="rounded-lg" />
            <div className="grid gap-4 sm:grid-cols-2">
              <div className="space-y-1.5 sm:col-span-2">
                <Label htmlFor="theme-name">Name</Label>
                <Input
                  id="theme-name"
                  autoFocus
                  value={editing.name}
                  placeholder="Worship"
                  onChange={(event) =>
                    setEditing({ ...editing, name: event.target.value })
                  }
                />
              </div>
              <LookFields
                look={editing}
                files={files}
                onChange={(patch) => setEditing({ ...editing, ...patch })}
              />
            </div>
            <DialogFooter>
              {isNew ? null : (
                <Button
                  variant="ghost"
                  className="sm:mr-auto"
                  onClick={() => remove(editing.id)}
                >
                  <Trash2 className="size-4" /> Delete
                </Button>
              )}
              <Button variant="ghost" onClick={() => setEditing(null)}>
                Cancel
              </Button>
              <Button
                disabled={!editing.name.trim()}
                onClick={() => keep(editing)}
              >
                Done
              </Button>
            </DialogFooter>
          </DialogContent>
        </Dialog>
      ) : null}
    </Panel>
  );
}
