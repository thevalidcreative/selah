import { useEffect, useMemo, useState } from "react";
import { Check, Copy, QrCode } from "lucide-react";
import { renderSVG } from "uqr";

import { EmptyHint, Panel } from "@/components/PageHeader";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { settingsApi } from "@/lib/api";
import type { AppSettings, Reach, SharingState } from "@/types";

const PAGES = [
  {
    page: "remote",
    title: "Remote control",
    hint: "Change slides from a phone.",
    device: true,
  },
  {
    page: "stage",
    title: "Stage view",
    hint: "Words, what comes next, the time and your messages, on a tablet.",
    device: true,
  },
  {
    page: "screen",
    title: "The screen",
    hint: "What the congregation sees, for a TV in another room. No sound.",
    device: true,
  },
  {
    page: "lower",
    title: "Words for OBS or vMix",
    hint: "Add it as a browser source, 1920 by 1080. The background is see-through.",
    device: false,
  },
  {
    page: "captions",
    title: "Captions",
    hint: "What is being said, while Selah is listening on the Live page.",
    device: true,
  },
];

const BUTTONS = [
  { action: "next", title: "Next" },
  { action: "previous", title: "Back" },
  { action: "black", title: "Black screen" },
  { action: "logo", title: "Logo" },
  { action: "clear", title: "Clear" },
];

/** Selah's pages for phones, tablets and video programs. */
export default function SharingPanel({
  sharing,
  saved,
  onChange,
}: {
  sharing: AppSettings["sharing"];
  /** Whether what is chosen here is in force. */
  saved: boolean;
  onChange: (patch: Partial<AppSettings["sharing"]>) => void;
}) {
  const [state, setState] = useState<SharingState | null>(null);
  const [code, setCode] = useState<{ title: string; address: string } | null>(
    null,
  );

  useEffect(() => {
    if (saved) {
      settingsApi
        .getSharing()
        .then(setState)
        .catch(() => setState(null));
    }
  }, [saved]);

  const devices = state?.network;
  const pages = PAGES.filter(({ device }) => !device || devices);
  const base = devices ?? state?.local;

  return (
    <Panel title="Phones, tablets and OBS">
      <div className="space-y-4">
        <div className="space-y-1.5">
          <Label htmlFor="sharing-reach">Who can open Selah&apos;s pages</Label>
          <Select
            value={sharing.reach}
            onValueChange={(reach) => onChange({ reach: reach as Reach })}
          >
            <SelectTrigger id="sharing-reach">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="off">Nobody</SelectItem>
              <SelectItem value="thisComputer">
                Programs on this computer, such as OBS
              </SelectItem>
              <SelectItem value="network">
                Phones and tablets on the same Wi-Fi as well
              </SelectItem>
            </SelectContent>
          </Select>
          <p className="text-xs text-muted-foreground">
            No internet is needed. If your computer asks whether Selah may be
            reached on the network, allow it.
          </p>
        </div>

        {sharing.reach === "off" ? null : !saved ? (
          <EmptyHint>
            Press Save settings and the addresses appear here.
          </EmptyHint>
        ) : state?.problem ? (
          <p className="text-sm text-destructive">
            The pages could not be turned on: {state.problem}
          </p>
        ) : state?.local ? (
          <>
            {sharing.reach === "network" && !devices ? (
              <p className="text-sm text-warning">
                This computer is not on a network, so phones cannot reach it.
              </p>
            ) : null}
            <ul className="divide-y divide-border/60 rounded-lg border border-border/60">
              {pages.map(({ page, title, hint, device }) => {
                const address = `${base}/${page}?code=${state.code}`;
                return (
                  <li
                    key={page}
                    className="flex flex-wrap items-center gap-x-3 gap-y-2 px-3 py-2.5"
                  >
                    <div className="min-w-0 flex-1 basis-60">
                      <p className="text-sm font-medium">{title}</p>
                      <p className="text-xs text-muted-foreground">{hint}</p>
                      <p className="selectable truncate font-mono text-xs">
                        {address}
                      </p>
                    </div>
                    <CopyButton text={address} />
                    {device ? (
                      <Button
                        size="sm"
                        variant="outline"
                        onClick={() => setCode({ title, address })}
                      >
                        <QrCode className="size-3.5" /> Show code
                      </Button>
                    ) : null}
                  </li>
                );
              })}
            </ul>
            <details className="rounded-lg border border-border/60 px-3 py-2.5">
              <summary className="cursor-pointer text-sm font-medium">
                Buttons for a Stream Deck
              </summary>
              <p className="mt-1 text-xs text-muted-foreground">
                Give each button the Website action, turn on “GET request in
                background” and paste its address. Other button programs that
                can open an address work as well.
              </p>
              <ul className="mt-2 space-y-2">
                {BUTTONS.map(({ action, title }) => (
                  <li
                    key={action}
                    className="flex items-center justify-between gap-3 text-sm"
                  >
                    {title}
                    <CopyButton
                      text={`${state.local}/do/${action}?code=${state.code}`}
                    />
                  </li>
                ))}
              </ul>
            </details>
            <div className="flex flex-wrap items-center justify-between gap-2">
              <p className="text-sm">
                Code for typing the address by hand:{" "}
                <span className="selectable font-mono font-semibold tracking-widest">
                  {state.code}
                </span>
              </p>
              <Button
                size="sm"
                variant="ghost"
                title="Everyone who has the old addresses needs the new ones"
                onClick={() => onChange({ code: "" })}
              >
                Make a new code
              </Button>
            </div>
          </>
        ) : null}
      </div>
      <ScanDialog code={code} onClose={() => setCode(null)} />
    </Panel>
  );
}

function CopyButton({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);
  return (
    <Button
      size="sm"
      variant="outline"
      onClick={() =>
        void copy(text).then(() => {
          setCopied(true);
          window.setTimeout(() => setCopied(false), 2000);
        })
      }
    >
      {copied ? <Check className="size-3.5" /> : <Copy className="size-3.5" />}
      {copied ? "Copied" : "Copy"}
    </Button>
  );
}

/** Not every system lets a window write to the clipboard the modern way. */
async function copy(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const field = document.createElement("textarea");
    field.value = text;
    document.body.append(field);
    field.select();
    document.execCommand("copy");
    field.remove();
  }
}

/** The address as a code a phone's camera opens. */
function ScanDialog({
  code,
  onClose,
}: {
  code: { title: string; address: string } | null;
  onClose: () => void;
}) {
  const picture = useMemo(
    () =>
      code &&
      `data:image/svg+xml,${encodeURIComponent(renderSVG(code.address, { border: 2 }))}`,
    [code],
  );
  return (
    <Dialog open={!!code} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="max-w-sm">
        <DialogHeader>
          <DialogTitle>{code?.title}</DialogTitle>
          <DialogDescription>
            Point the camera of a phone or tablet at this. It has to be on the
            same Wi-Fi as this computer.
          </DialogDescription>
        </DialogHeader>
        {picture ? (
          <img
            src={picture}
            alt={`Code that opens ${code?.address}`}
            className="mx-auto w-64 rounded-lg bg-white"
          />
        ) : null}
      </DialogContent>
    </Dialog>
  );
}
