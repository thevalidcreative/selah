import { useState } from "react";
import { MessageSquare } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useMessage } from "@/hooks/useMessage";
import { presentationApi } from "@/lib/api";
import type { ScreenMessage } from "@/types";

/** Puts a line along the bottom of the screen without changing the slide. */
export default function MessagePanel({
  message,
  attempt,
}: {
  message?: ScreenMessage | null;
  attempt: (action: () => Promise<unknown>) => Promise<void>;
}) {
  const [text, setText] = useState("");
  const [seconds, setSeconds] = useState("30");
  const active = useMessage(message);

  const show = () =>
    void attempt(() =>
      presentationApi.setScreenMessage(text, Number(seconds) || undefined),
    );

  return (
    <section
      aria-label="Message"
      className="flex flex-col gap-2 rounded-lg border border-border/70 bg-card p-3"
    >
      <h2 className="flex items-center gap-1.5 text-xs font-semibold text-muted-foreground">
        <MessageSquare className="size-3.5" /> Message over the slide
      </h2>
      <Input
        value={text}
        maxLength={200}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter" && text.trim()) {
            show();
          }
        }}
        placeholder="Parent of child 42, please come…"
        aria-label="Message to show"
      />
      <div className="flex gap-1.5">
        <Select value={seconds} onValueChange={setSeconds}>
          <SelectTrigger className="h-8 flex-1" aria-label="How long">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="15">15 seconds</SelectItem>
            <SelectItem value="30">30 seconds</SelectItem>
            <SelectItem value="60">1 minute</SelectItem>
            <SelectItem value="0">Until removed</SelectItem>
          </SelectContent>
        </Select>
        <Button size="sm" disabled={!text.trim()} onClick={show}>
          Show
        </Button>
      </div>
      {active ? (
        <div className="flex items-center gap-2">
          <p
            className="min-w-0 flex-1 truncate text-xs text-success"
            title={active.text}
          >
            On screen: {active.text}
          </p>
          <Button
            size="sm"
            variant="outline"
            onClick={() =>
              void attempt(() => presentationApi.setScreenMessage(""))
            }
          >
            Remove
          </Button>
        </div>
      ) : null}
    </section>
  );
}
