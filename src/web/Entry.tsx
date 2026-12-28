import { useState } from "react";
import { Captions, MonitorPlay, Presentation, Smartphone } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { SelahIcon } from "@/components/ui/selah-icon";
import { saveWebCode } from "@/lib/env";

function Page({ children }: { children: React.ReactNode }) {
  return (
    <main className="mx-auto flex min-h-full max-w-sm flex-col items-center justify-center gap-5 p-6 text-center">
      <SelahIcon size={56} title="Selah" />
      {children}
    </main>
  );
}

export function NoticePage({ text }: { text: string }) {
  return (
    <Page>
      <p className="text-sm text-muted-foreground">{text}</p>
    </Page>
  );
}

/** Asks for the code shown in Settings on the computer running Selah. */
export function CodePage({ onCode }: { onCode: () => void }) {
  const [code, setCode] = useState("");
  const [tried, setTried] = useState(
    () =>
      new URLSearchParams(location.search).has("code") ||
      !!localStorage.getItem("selah.code"),
  );

  return (
    <Page>
      <form
        className="flex w-full flex-col gap-3"
        onSubmit={(event) => {
          event.preventDefault();
          setTried(true);
          saveWebCode(code);
          // A code in the address would win over the one just typed.
          history.replaceState(null, "", location.pathname);
          onCode();
        }}
      >
        <label htmlFor="code" className="text-sm" role="status">
          {tried
            ? "That code is not right. Type the one shown in Selah under Settings, Screen."
            : "Type the code shown in Selah under Settings, Screen."}
        </label>
        <Input
          id="code"
          value={code}
          onChange={(event) =>
            setCode(event.target.value.replace(/\D/g, "").slice(0, 6))
          }
          inputMode="numeric"
          autoComplete="off"
          autoFocus
          className="h-12 text-center text-2xl tracking-[0.3em]"
        />
        <Button type="submit" size="lg" disabled={code.length !== 6}>
          Open
        </Button>
      </form>
    </Page>
  );
}

const PAGES = [
  { href: "/remote", label: "Remote control", icon: Smartphone },
  { href: "/stage", label: "Stage view", icon: Presentation },
  { href: "/screen", label: "The screen", icon: MonitorPlay },
  { href: "/captions", label: "Captions", icon: Captions },
];

/** For someone who typed the address by hand. */
export function Chooser() {
  return (
    <Page>
      <nav className="flex w-full flex-col gap-3">
        {PAGES.map(({ href, label, icon: Icon }) => (
          <Button key={href} asChild size="lg" variant="outline">
            <a href={href + location.search}>
              <Icon /> {label}
            </a>
          </Button>
        ))}
      </nav>
    </Page>
  );
}
