/** Entry point of the stage view and of everything opened in a browser. */

import { createRoot } from "react-dom/client";

import App from "@/web/App";
import { view } from "@/web/view";

import "../index.css";

/** Lower thirds lie over a picture, so everything else has to be see-through. */
if (view === "lower") {
  const key = { green: "#00b140", blue: "#0047bb", black: "#000000" }[
    new URLSearchParams(location.search).get("key") ?? ""
  ];
  document.body.style.background = key ?? "transparent";
} else if (view === "stage" || view === "screen") {
  document.body.style.background = "#000000";
}
document.documentElement.classList.add("dark");

const container = document.getElementById("root");
if (!container) {
  throw new Error("#root missing from web.html");
}

createRoot(container).render(<App />);
