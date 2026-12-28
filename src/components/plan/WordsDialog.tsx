import { useState } from "react";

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
import { Switch } from "@/components/ui/switch";
import { Textarea } from "@/components/ui/textarea";

/** Words typed straight into a plan. */
export interface TypedWords {
  /** The plan item being changed; absent for a new one. */
  itemId?: string;
  /** Notices are drawn with a border so they stand apart. */
  notice: boolean;
  heading: string;
  text: string;
}

/** Writes or changes a slide of words. */
export default function WordsDialog({
  words,
  onSave,
  onClose,
}: {
  words: TypedWords;
  onSave: (words: TypedWords) => void;
  onClose: () => void;
}) {
  const [draft, setDraft] = useState(words);
  const empty = !draft.heading.trim() && !draft.text.trim();

  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {words.itemId ? "Edit words" : "Add your own words"}
          </DialogTitle>
          <DialogDescription>
            For a welcome, a notice, or anything not in your library.
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-1.5">
          <Label htmlFor="words-heading">Heading</Label>
          <Input
            id="words-heading"
            value={draft.heading}
            onChange={(event) =>
              setDraft({ ...draft, heading: event.target.value })
            }
            placeholder="Welcome"
          />
        </div>
        <div className="space-y-1.5">
          <Label htmlFor="words-text">Words</Label>
          <Textarea
            id="words-text"
            value={draft.text}
            onChange={(event) =>
              setDraft({ ...draft, text: event.target.value })
            }
            placeholder="What people will read on the screen"
          />
        </div>
        <div className="flex items-center gap-2">
          <Switch
            id="words-notice"
            checked={draft.notice}
            onCheckedChange={(notice) => setDraft({ ...draft, notice })}
          />
          <Label htmlFor="words-notice">Draw it as a notice, with a border</Label>
        </div>
        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button disabled={empty} onClick={() => onSave(draft)}>
            {words.itemId ? "Save" : "Add to plan"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
