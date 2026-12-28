import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { Theme } from "@/types";

/** Stands for "no theme": a select cannot hold an empty value. */
const NONE = "none";

/** Chooses a theme, or none of them. */
export default function ThemeSelect({
  id,
  themes,
  value,
  standard,
  onChange,
}: {
  id: string;
  themes: Theme[];
  value?: string | null;
  /** What it means to choose no theme. */
  standard: string;
  onChange: (id: string | null) => void;
}) {
  const known = themes.some((theme) => theme.id === value);
  return (
    <Select
      value={known && value ? value : NONE}
      onValueChange={(next) => onChange(next === NONE ? null : next)}
    >
      <SelectTrigger id={id}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value={NONE}>{standard}</SelectItem>
        {themes.map((theme) => (
          <SelectItem key={theme.id} value={theme.id}>
            {theme.name}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
