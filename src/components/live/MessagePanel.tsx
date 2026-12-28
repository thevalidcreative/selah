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
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useMessage } from "@/hooks/useMessage";
import { useNow } from "@/hooks/useNow";
import { presentationApi } from "@/lib/api";
import { formatLeft } from "@/lib/timing";
import type { PresentationState } from "@/types";

type Attempt = (action: () => Promise<unknown>) => Promise<void>;

/** Tells everyone something, or only the person on the stage. */
export default function MessagePanel({
  live,
  attempt,
}: {
  live: PresentationState;
  attempt: Attempt;
}) {
  return (
    <section
      aria-label="Message"
      className="rounded-lg border border-border/70 bg-card p-3"
    >
      <Tabs defaultValue="everyone" className="gap-2">
        <div className="flex items-center justify-between gap-2">
          <h2 className="flex items-center gap-1.5 text-xs font-semibold text-muted-foreground">
            <MessageSquare className="size-3.5" /> Message
          </h2>
          <TabsList className="h-7">
            <TabsTrigger value="everyone" className="px-2">
              Everyone
            </TabsTrigger>
            <TabsTrigger value="stage" className="px-2">
              Stage
            </TabsTrigger>
          </TabsList>
        </div>
        <TabsContent value="everyone">
          <ToEveryone live={live} attempt={attempt} />
        </TabsContent>
        <TabsContent value="stage">
          <ToTheStage live={live} attempt={attempt} />
        </TabsContent>
      </Tabs>
    </section>
  );
}

/** A line along the bottom of the screen that leaves the slide alone. */
function ToEveryone({
  live,
  attempt,
}: {
  live: PresentationState;
  attempt: Attempt;
}) {
  const [text, setText] = useState("");
  const [seconds, setSeconds] = useState("30");
  const active = useMessage(live.message);

  const show = () =>
    void attempt(() =>
      presentationApi.setScreenMessage(text, Number(seconds) || undefined),
    );

  return (
    <div className="flex flex-col gap-2">
      <MessageInput
        value={text}
        onChange={setText}
        onEnter={show}
        label="Message to show"
        placeholder="Parent of child 42, please come…"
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
        <OnNow
          text={`On screen: ${active.text}`}
          action="Remove"
          onAction={() =>
            void attempt(() => presentationApi.setScreenMessage(""))
          }
        />
      ) : null}
    </div>
  );
}

/** A line and a clock that only the stage view shows. */
function ToTheStage({
  live,
  attempt,
}: {
  live: PresentationState;
  attempt: Attempt;
}) {
  const [text, setText] = useState("");
  const [minutes, setMinutes] = useState("30");
  const { message, timerEnds } = live.stage;
  const now = useNow(!!timerEnds, 500);
  const left = (timerEnds ?? 0) - now;

  const show = () => void attempt(() => presentationApi.setStageMessage(text));

  return (
    <div className="flex flex-col gap-2">
      <div className="flex gap-1.5">
        <MessageInput
          value={text}
          onChange={setText}
          onEnter={show}
          label="Message for the stage"
          placeholder="Please finish soon"
        />
        <Button
          size="sm"
          className="h-9"
          disabled={!text.trim()}
          onClick={show}
        >
          Show
        </Button>
      </div>
      {message ? (
        <OnNow
          text={`On stage: ${message}`}
          action="Remove"
          onAction={() =>
            void attempt(() => presentationApi.setStageMessage(""))
          }
        />
      ) : null}
      {timerEnds ? (
        <OnNow
          text={
            left < 0
              ? `Over by ${formatLeft(-left)}`
              : `Time left: ${formatLeft(left)}`
          }
          action="Stop"
          onAction={() => void attempt(() => presentationApi.setStageTimer())}
        />
      ) : (
        <div className="flex items-center gap-1.5">
          <Input
            type="number"
            min={1}
            max={600}
            value={minutes}
            onChange={(event) => setMinutes(event.target.value)}
            className="h-8 w-16"
            aria-label="Minutes for the speaker"
          />
          <span className="flex-1 text-xs text-muted-foreground">minutes</span>
          <Button
            size="sm"
            disabled={!(Number(minutes) >= 1)}
            onClick={() =>
              void attempt(() =>
                presentationApi.setStageTimer(
                  Math.round(Math.min(600, Number(minutes)) * 60),
                ),
              )
            }
          >
            Start clock
          </Button>
        </div>
      )}
    </div>
  );
}

function MessageInput({
  value,
  onChange,
  onEnter,
  label,
  placeholder,
}: {
  value: string;
  onChange: (value: string) => void;
  onEnter: () => void;
  label: string;
  placeholder: string;
}) {
  return (
    <Input
      value={value}
      maxLength={200}
      onChange={(event) => onChange(event.target.value)}
      onKeyDown={(event) => {
        if (event.key === "Enter" && value.trim()) {
          onEnter();
        }
      }}
      placeholder={placeholder}
      aria-label={label}
    />
  );
}

/** What is showing at the moment, with a way to end it. */
function OnNow({
  text,
  action,
  onAction,
}: {
  text: string;
  action: string;
  onAction: () => void;
}) {
  return (
    <div className="flex items-center gap-2">
      <p
        className="min-w-0 flex-1 truncate text-xs text-success tabular-nums"
        title={text}
      >
        {text}
      </p>
      <Button size="sm" variant="outline" onClick={onAction}>
        {action}
      </Button>
    </div>
  );
}
