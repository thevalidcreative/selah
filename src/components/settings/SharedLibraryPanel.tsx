import { useEffect, useState } from "react";
import { FolderOpen } from "lucide-react";

import { Panel } from "@/components/PageHeader";
import { Button } from "@/components/ui/button";
import { backupApi } from "@/lib/api";
import type { AppSettings, SharedLibraryState } from "@/types";

/** Songs and plans kept the same on several computers. */
export default function SharedLibraryPanel({
  library,
  saved,
  onChange,
}: {
  library: AppSettings["library"];
  /** Whether what is chosen here is in force. */
  saved: boolean;
  onChange: (library: AppSettings["library"]) => void;
}) {
  const [state, setState] = useState<SharedLibraryState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { folder } = library;

  useEffect(() => {
    if (!folder || !saved) {
      setState(null);
      return;
    }
    const look = () =>
      void backupApi
        .getSharedLibrary()
        .then(setState)
        .catch(() => setState(null));
    look();
    const timer = window.setInterval(look, 2000);
    return () => window.clearInterval(timer);
  }, [folder, saved]);

  return (
    <Panel title="Several computers">
      <div className="space-y-3">
        <p className="text-sm text-muted-foreground">
          Keep songs and service plans the same on every computer. Choose the
          same folder on each one: a network drive, or a Dropbox, OneDrive or
          Google Drive folder. Pictures, videos, Bibles and settings stay on
          their own computer.
        </p>
        {folder ? (
          <p className="selectable text-sm break-all">{folder}</p>
        ) : null}
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            onClick={() =>
              void backupApi
                .chooseSharedFolder()
                .then((chosen) => {
                  setError(null);
                  if (chosen) {
                    onChange({ folder: chosen });
                  }
                })
                .catch((e: unknown) =>
                  setError(e instanceof Error ? e.message : String(e)),
                )
            }
          >
            <FolderOpen className="size-4" />
            {folder ? "Choose another folder" : "Choose a folder"}
          </Button>
          {folder ? (
            <Button variant="ghost" onClick={() => onChange({ folder: null })}>
              Stop sharing
            </Button>
          ) : null}
        </div>
        {folder ? (
          <p
            role="status"
            className={
              state?.problem ? "text-sm text-warning" : "text-sm text-success"
            }
          >
            {!saved
              ? "Press Save settings to start."
              : state?.problem
                ? `Not up to date: ${state.problem}`
                : state?.upToDateAt
                  ? `Up to date at ${new Date(state.upToDateAt).toLocaleTimeString()}`
                  : "Looking…"}
          </p>
        ) : null}
        {error ? <p className="text-sm text-destructive">{error}</p> : null}
      </div>
    </Panel>
  );
}
