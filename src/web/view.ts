import { inApp } from "@/lib/env";

/** Which of the pages this is: its address, or a word in one of Selah's windows. */
export const view = inApp
  ? new URLSearchParams(location.search).get("view")
  : location.pathname.slice(1);
