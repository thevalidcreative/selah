import { command } from "./client";
import type { AppSettings, SetupState, SharingState } from "../../types";

export function getSettings(): Promise<AppSettings> {
  return command<AppSettings>("get_settings");
}

export function updateSettings(settings: AppSettings): Promise<AppSettings> {
  return command<AppSettings>("update_settings", { request: { settings } });
}

/** Where Selah's pages for other devices are, if they are on. */
export function getSharing(): Promise<SharingState> {
  return command<SharingState>("get_sharing");
}

/** Starts hearing MIDI devices before the choice is saved. */
export function openMidi(): Promise<void> {
  return command<void>("open_midi");
}

export function getSetupState(): Promise<SetupState> {
  return command<SetupState>("get_setup_state");
}

export function completeSetup(): Promise<void> {
  return command<void>("complete_setup");
}