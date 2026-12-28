import { useEffect, useState } from "react";

import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { bibleApi } from "@/lib/api";
import type { TranslationStatus } from "@/types";

const NONE = "none";

/** Shows every verse in a second Bible as well, for a church of two languages. */
export default function SecondBible({
  value,
  onChange,
}: {
  value?: string | null;
  onChange: (translationId: string | null) => void;
}) {
  const [bibles, setBibles] = useState<TranslationStatus[]>([]);

  useEffect(() => {
    bibleApi
      .listBibleTranslations()
      .then(setBibles)
      .catch(() => setBibles([]));
  }, []);

  return (
    <div className="space-y-1.5">
      <Label htmlFor="second-bible">A second Bible under each verse</Label>
      <Select
        value={value ?? NONE}
        onValueChange={(id) => onChange(id === NONE ? null : id)}
      >
        <SelectTrigger id="second-bible">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={NONE}>No, one language</SelectItem>
          {bibles
            .filter((bible) => bible.verseCount > 0)
            .map(({ translation }) => (
              <SelectItem key={translation.id} value={translation.id}>
                {translation.name}
              </SelectItem>
            ))}
        </SelectContent>
      </Select>
      <p className="text-xs text-muted-foreground">
        Songs get their second language on the Songs page.
      </p>
    </div>
  );
}
