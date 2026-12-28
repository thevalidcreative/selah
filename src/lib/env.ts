/**
 * Where this page is running: in one of Selah's own windows, or in a browser on
 * a phone, a tablet or a video program that opened it over the network.
 */
export const inApp = "__TAURI_INTERNALS__" in globalThis;

const KEY = "selah.code";

/** The code that opens Selah's pages: from the link, or typed in before. */
export function webCode(): string {
  if (inApp) {
    return "";
  }
  return (
    new URLSearchParams(location.search).get("code") ??
    localStorage.getItem(KEY) ??
    ""
  );
}

/** Remembers a typed code on this device. */
export function saveWebCode(code: string): void {
  localStorage.setItem(KEY, code);
}
