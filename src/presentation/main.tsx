/** Entry point of the window on the congregation's screen. */

import { createRoot } from "react-dom/client";

import { useServiceKeys } from "@/hooks/useLiveKeys";
import { useScreenScale } from "@/hooks/useScreenScale";
import Screen from "@/presentation/Screen";

import "../index.css";

function MainScreen() {
  useServiceKeys();
  return <Screen />;
}

/** The same on another display, which may have another width. */
function CopyScreen() {
  useServiceKeys();
  return <Screen copy scale={useScreenScale()} />;
}

const container = document.getElementById("presentation-root");
if (!container) {
  throw new Error("#presentation-root missing from presentation.html");
}

createRoot(container).render(
  new URLSearchParams(location.search).has("copy") ? (
    <CopyScreen />
  ) : (
    <MainScreen />
  ),
);
