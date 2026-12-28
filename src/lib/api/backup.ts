import { command } from "./client";
import type { SharedLibraryState } from "../../types";

/** Asks where to save, then writes a backup. `null` means cancelled. */
export function backupLibrary(): Promise<string | null> {
  return command<string | null>("backup_library");
}

/** Asks for a backup file and checks it. Changes nothing yet. */
export function chooseBackup(): Promise<string | null> {
  return command<string | null>("choose_backup");
}

/** Replaces the library with the backup, then restarts Selah. */
export function restoreLibrary(path: string): Promise<void> {
  return command<void>("restore_library", { path });
}

/** How sharing songs and plans with other computers is going. */
export function getSharedLibrary(): Promise<SharedLibraryState> {
  return command<SharedLibraryState>("get_shared_library");
}

/** Asks for a folder. `null` means cancelled. */
export function chooseSharedFolder(): Promise<string | null> {
  return command<string | null>("choose_shared_folder");
}
