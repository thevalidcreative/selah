/**
 * The pages for a stage screen, phones, tablets and video programs. The same
 * ones run in a window of Selah's own and in a browser.
 */

import { useEffect, useState } from "react";

import { useServiceKeys } from "@/hooks/useLiveKeys";
import { useScreenScale } from "@/hooks/useScreenScale";
import { inApp } from "@/lib/env";
import { followService, type FeedStatus } from "@/lib/feed";
import Screen from "@/presentation/Screen";
import Captions from "@/web/Captions";
import { Chooser, CodePage, NoticePage } from "@/web/Entry";
import LowerThirds from "@/web/LowerThirds";
import Remote from "@/web/Remote";
import Stage from "@/web/Stage";
import { view } from "@/web/view";

function CopyOfTheScreen() {
  return <Screen copy scale={useScreenScale()} />;
}

function View({ status }: { status: FeedStatus }) {
  switch (view) {
    case "stage":
      return <Stage lost={status === "lost"} />;
    case "lower":
      return <LowerThirds />;
    case "captions":
      return <Captions />;
    case "screen":
      return <CopyOfTheScreen />;
    case "remote":
      return <Remote lost={status === "lost"} />;
    default:
      return <Chooser />;
  }
}

function AppWindow() {
  useServiceKeys();
  return <View status="on" />;
}

function BrowserPage() {
  const [status, setStatus] = useState<FeedStatus>("connecting");
  const [ready, setReady] = useState(false);
  const [attempt, setAttempt] = useState(0);

  useEffect(
    () =>
      followService((next) => {
        setStatus(next);
        if (next === "on") {
          setReady(true);
        }
      }),
    [attempt],
  );

  if (status === "code") {
    return <CodePage onCode={() => setAttempt((count) => count + 1)} />;
  }
  if (ready) {
    // A picture that goes out must not put a notice over the video.
    return <View status={status} />;
  }
  if (view === "lower" || view === "screen" || view === "captions") {
    return null;
  }
  return (
    <NoticePage
      text={
        status === "wait"
          ? "Too many wrong codes. This page tries again in a minute."
          : status === "lost"
            ? "Selah cannot be reached. Is it running, and is this device on the same Wi-Fi?"
            : "Connecting…"
      }
    />
  );
}

export default function App() {
  return inApp ? <AppWindow /> : <BrowserPage />;
}
