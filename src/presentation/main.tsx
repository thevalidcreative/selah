/**
 * Presentation window entry point.
 *
 * This webview is what the congregation sees. It subscribes to the
 * `presentation://changed` Tauri event emitted by the Rust presentation engine
 * and renders nothing but content — no operator chrome, no controls.
 *
 * It also listens to `presentation://settings`, which is how a Save in
 * Settings changes the background colour, text size and typeface of what is on
 * screen. Media files are loaded through Tauri's `asset:` protocol, because a
 * webview cannot read a plain filesystem path.
 */

import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { createRoot } from "react-dom/client";
import { listen } from "@tauri-apps/api/event";

import { SelahIcon } from "@/components/ui/selah-icon";
import { useLiveKeys } from "@/hooks/useLiveKeys";
import { useMessage } from "@/hooks/useMessage";
import { useNow } from "@/hooks/useNow";
import { usePlayableUrl } from "@/hooks/usePlayableUrl";
import { mediaApi, presentationApi, settingsApi } from "@/lib/api";
import { EVENTS, useTauriEvent } from "@/lib/events";
import { runLiveAction } from "@/lib/live";
import {
  hasVideo,
  lookFor,
  lookVariables,
  STANDARD_LOOK,
  type ScreenSettings,
} from "@/lib/look";
import { clipEndAction, mediaKindFromPath, mediaUrl } from "@/lib/media";
import { countdownEnd, formatLeft, loopIndex } from "@/lib/timing";
import type {
  BrandingSettings,
  ContentPayload,
  Look,
  MediaClip,
  MediaPlaybackCommand,
  PresentationItem,
  PresentationState,
  ScreenMessage,
} from "@/types";

import "../index.css";

const FALLBACK_SETTINGS: ScreenSettings = {
  ...STANDARD_LOOK,
  fullscreen: true,
  followLive: true,
  branding: { position: "bottom", sizePercent: 30 },
  repeatVideos: true,
  fadeMs: 250,
  themes: [],
};

/** Writes the standard look onto the document as CSS variables. */
function applyProjectorSettings(settings: ScreenSettings) {
  const root = document.documentElement;
  for (const [name, value] of Object.entries(lookVariables(settings))) {
    root.style.setProperty(name, String(value));
  }
  root.style.setProperty("--pres-fade", `${settings.fadeMs}ms`);

  // Branding is sized relative to the projected words, so a church with a big
  // screen and a church with a small one both get a sensible overlay.
  const percent =
    settings.branding?.sizePercent || FALLBACK_SETTINGS.branding.sizePercent;
  root.style.setProperty(
    "--pres-brand-size",
    `${(settings.fontSize * percent) / 100}px`,
  );

  // Paint the webview itself too, so nothing flashes between items.
  document.body.style.background = settings.background;
}

/** Something on the screen and whether it is on its way out. */
interface Layer<T> {
  id: string;
  value: T;
  leaving: boolean;
}

/**
 * Keeps the thing being replaced around until the new one has faded in.
 *
 * A value with the same id updates in place instead of fading.
 */
function useLayers<T>(
  id: string | undefined,
  value: T,
  fadeMs: number,
): Layer<T>[] {
  const [layers, setLayers] = useState<Layer<T>[]>([]);
  const latest = useRef(value);
  latest.current = value;

  useLayoutEffect(() => {
    setLayers((current) => {
      if (id === undefined) {
        return [];
      }
      const next = { id, value: latest.current, leaving: false };
      const top = current[current.length - 1];
      if (!top || top.id === id) {
        return [...current.slice(0, -1), next];
      }
      return [{ ...top, leaving: true }, next];
    });
    const timer = window.setTimeout(
      () => setLayers((current) => current.slice(-1)),
      fadeMs + 50,
    );
    return () => window.clearTimeout(timer);
  }, [id, fadeMs]);

  // The newest layer always draws the latest value.
  return layers.map((layer) =>
    !layer.leaving && layer.id === id ? { ...layer, value } : layer,
  );
}

/** What the projector was last told to show. */
type Shown = Pick<
  PresentationState,
  "current" | "mode" | "shownAt" | "message"
>;

/**
 * Everything the congregation sees.
 *
 * From the back: the background of the current look, the item, the church's
 * name, a message. Black and Logo cover the item rather than replacing it, so
 * the operator can come straight back to it.
 */
function PresentationScreen() {
  const [shown, setShown] = useState<Shown>({ mode: "normal", shownAt: 0 });
  const [settings, setSettings] = useState<ScreenSettings>(FALLBACK_SETTINGS);

  const applySettings = useCallback((next: ScreenSettings) => {
    applyProjectorSettings(next);
    setSettings(next);
  }, []);

  useTauriEvent(EVENTS.presentationChanged, ({ item, ...rest }) =>
    setShown({ ...rest, current: item ?? undefined }),
  );
  useTauriEvent(EVENTS.presentationSettings, applySettings);

  // The events above cover changes made while this window is up. The window is
  // usually opened *by* the first item, so that one has to be asked for.
  useEffect(() => {
    presentationApi
      .getPresentationState()
      .then(setShown)
      .catch(() => undefined);
    settingsApi
      .getSettings()
      .then((saved) => applySettings(saved.presentation))
      .catch(() => applySettings(FALLBACK_SETTINGS));
  }, [applySettings]);

  // This window can hold the keyboard after it opens, so a clicker has to work
  // here as well as on the operator's screen.
  useLiveKeys(
    useCallback((action) => {
      void runLiveAction(action).catch(() => undefined);
    }, []),
  );

  const { current, mode } = shown;
  const branding = settings.branding ?? FALLBACK_SETTINGS.branding;
  const look = lookFor(current, settings);

  return (
    <div className="pres-stage">
      <Backdrop look={look} fadeMs={settings.fadeMs} />
      <div className="pres-items" data-hidden={mode === "clear"}>
        <Items
          item={current}
          settings={settings}
          shownAt={shown.shownAt}
          hidden={mode !== "normal"}
        />
      </div>
      <div style={lookVariables(look)}>
        <BrandingOverlay branding={branding} />
      </div>
      <div
        className="pres-cover pres-cover--logo"
        data-on={mode === "logo" || (mode === "normal" && !current)}
      >
        <LogoSlate branding={branding} />
      </div>
      <MessageBar message={shown.message} />
      <div className="pres-cover pres-cover--black" data-on={mode === "black"} />
    </div>
  );
}

/**
 * What lies behind the words.
 *
 * It is separate from them, so a moving background carries on from verse to
 * verse and only changes when the look does.
 */
function Backdrop({ look, fadeMs }: { look: Look; fadeMs: number }) {
  const { background, backgroundFile, dim } = look;
  const id = [background, backgroundFile ?? "", dim].join("|");
  return useLayers(id, look, fadeMs).map(({ id: key, value }) => (
    <div
      key={key}
      className="pres-layer"
      style={{ background: value.background }}
    >
      {value.backgroundFile ? (
        <>
          <BackdropFile path={value.backgroundFile} moving={hasVideo(value)} />
          <div
            className="pres-backdrop__dim"
            style={{ opacity: value.dim / 100 }}
          />
        </>
      ) : null}
    </div>
  ));
}

function BackdropFile({ path, moving }: { path: string; moving: boolean }) {
  const { src, onError } = usePlayableUrl(path);
  return moving ? (
    <video
      className="pres-backdrop"
      src={src}
      onError={onError}
      autoPlay
      muted
      loop
      playsInline
    />
  ) : (
    <img className="pres-backdrop" src={mediaUrl(path)} alt="" />
  );
}

/** The current item, with the one before it fading away underneath. */
function Items({
  item,
  settings,
  shownAt,
  hidden,
}: {
  item?: PresentationItem;
  settings: ScreenSettings;
  shownAt: number;
  /** Covered up: media must hold still and stay quiet. */
  hidden: boolean;
}) {
  const layers = useLayers(item?.id, item, settings.fadeMs);
  // Media fills the screen, so what it covers can stay put until it is hidden.
  // Words are see-through, so whatever is behind them has to fade out.
  const covers = item?.payload.kind === "media";
  return layers.map(({ id, value, leaving }) =>
    value ? (
      <div
        key={id}
        className="pres-layer"
        data-leaving={leaving && !covers}
        style={lookVariables(lookFor(value, settings))}
      >
        <ProjectedItem
          item={value}
          settings={settings}
          shownAt={shownAt}
          hidden={hidden || leaving}
        />
      </div>
    ) : null,
  );
}

/** A line over the bottom of the screen, such as a call to a parent. */
function MessageBar({ message }: { message?: ScreenMessage | null }) {
  const active = useMessage(message);
  return active ? (
    <div className="pres-message" role="status">
      {active.text}
    </div>
  ) : null;
}

/** The church's own logo and name, or Selah's mark when none is set. */
function LogoSlate({ branding }: { branding: BrandingSettings }) {
  const text = branding.text?.trim();
  const logo = branding.logo?.trim();
  if (!text && !logo) {
    return <SelahIcon size={120} title="Selah" />;
  }
  return (
    <>
      {logo ? <img className="pres-slate__logo" src={mediaUrl(logo)} alt="" /> : null}
      {text ? <p className="pres-slate__text">{text}</p> : null}
    </>
  );
}

/**
 * The operator's logo and/or line of text, drawn over whatever is on screen.
 *
 * It is a sibling of the content rather than part of it, so branding appears
 * over verses, words, songs and media alike — and never pushes content around,
 * which would break a carefully laid-out verse.
 */
function BrandingOverlay({ branding }: { branding: BrandingSettings }) {
  const text = branding.text?.trim();
  const logo = branding.logo?.trim();
  if (!text && !logo) {
    return null;
  }

  return (
    <div
      className={`pres-brand pres-brand--${branding.position}`}
      aria-hidden="true"
    >
      {logo ? (
        <img className="pres-brand__logo" src={mediaUrl(logo)} alt="" />
      ) : null}
      {text ? <span className="pres-brand__text">{text}</span> : null}
    </div>
  );
}

function ProjectedItem({
  item,
  settings,
  shownAt,
  hidden,
}: {
  item: PresentationItem;
  settings: ScreenSettings;
  shownAt: number;
  /** Covered up or on its way out: media must hold still and stay quiet. */
  hidden: boolean;
}) {
  // Words are measured again whenever anything that changes their size does.
  const look = lookFor(item, settings);
  const fitKey = `${look.fontSize}/${look.fontFamily}`;
  const payload = item.payload;

  switch (payload.kind) {
    case "media":
      return (
        <ProjectedMedia
          payload={payload}
          title={item.title}
          itemId={item.id}
          repeatVideos={settings.repeatVideos}
          hidden={hidden}
        />
      );
    case "song":
      return (
        <ProjectedText
          fitKey={fitKey}
          heading={payload.title}
          label={payload.label}
          text={payload.text}
          counter={`${payload.index} / ${payload.total}`}
          credit={payload.credit}
        />
      );
    case "scripture":
      return (
        <ProjectedText
          fitKey={fitKey}
          // A heading typed by the operator wins; otherwise the reference.
          heading={payload.heading ?? payload.reference}
          label={payload.translation}
          text={payload.text}
          headingSize={payload.headingSize}
          textSize={payload.textSize}
        />
      );
    case "text":
      return (
        <ProjectedText
          fitKey={fitKey}
          heading={payload.heading}
          text={payload.text}
          // Notices get their own look so the congregation can tell an
          // announcement from Scripture at a glance.
          variant={item.contentType === "announcement" ? "notice" : "words"}
        />
      );
    case "countdown":
      return (
        <ProjectedCountdown
          itemId={item.id}
          payload={payload}
          shownAt={shownAt}
          live={!hidden}
        />
      );
    case "loop":
      return (
        <ProjectedLoop
          item={item}
          payload={payload}
          settings={settings}
          shownAt={shownAt}
          hidden={hidden}
        />
      );
  }
}

/** Time left, worked out from when the countdown went up. */
function ProjectedCountdown({
  itemId,
  payload,
  shownAt,
  live,
}: {
  itemId: string;
  payload: Extract<ContentPayload, { kind: "countdown" }>;
  shownAt: number;
  live: boolean;
}) {
  const left = countdownEnd(payload, shownAt) - useNow(live);
  const finished = left <= 0;

  // Moves on once, at the moment it runs out. One that had already run out when
  // it was shown stays, so Back does not bounce straight forward again.
  const ran = useRef(false);
  useEffect(() => {
    if (!live) {
      return;
    }
    if (!finished) {
      ran.current = true;
    } else if (ran.current && payload.thenNext) {
      ran.current = false;
      void presentationApi.finishCountdown(itemId).catch(() => undefined);
    }
  }, [finished, itemId, live, payload.thenNext]);

  return (
    <div className="pres-shell">
      <div className="pres-countdown">
        {payload.heading ? (
          <h1 className="pres-content__heading">{payload.heading}</h1>
        ) : null}
        <p className="pres-countdown__time" role="timer">
          {formatLeft(left)}
        </p>
      </div>
    </div>
  );
}

/** Notices and pictures taking turns until the operator moves on. */
function ProjectedLoop({
  item,
  payload,
  settings,
  shownAt,
  hidden,
}: {
  item: PresentationItem;
  payload: Extract<ContentPayload, { kind: "loop" }>;
  settings: ScreenSettings;
  shownAt: number;
  hidden: boolean;
}) {
  const index = loopIndex(payload, useNow(true) - shownAt);
  const slide = payload.slides[index];
  return slide ? (
    <Items
      item={{ ...item, id: `${item.id}/${index}`, payload: slide }}
      settings={settings}
      shownAt={shownAt}
      hidden={hidden}
    />
  ) : null;
}

/** Heading + optional label + words, shared by text, Scripture and songs. */
function ProjectedText({
  heading,
  label,
  text,
  counter,
  credit,
  headingSize,
  textSize,
  variant = "words",
  fitKey,
}: {
  heading?: string;
  label?: string;
  text: string;
  counter?: string;
  /** Writers, copyright and licence, in small print. */
  credit?: string;
  /** Exact sizes in CSS pixels, chosen for this one item. */
  headingSize?: number;
  textSize?: number;
  variant?: "words" | "notice";
  fitKey: string;
}) {
  const article = useRef<HTMLElement | null>(null);

  // Long words are drawn smaller rather than running off the screen.
  useLayoutEffect(() => {
    const element = article.current;
    if (!element) {
      return undefined;
    }
    const fit = () => {
      for (let scale = 1; scale >= 0.35; scale -= 0.05) {
        element.style.setProperty("--pres-fit", scale.toFixed(2));
        if (element.scrollHeight <= element.clientHeight + 1) {
          break;
        }
      }
    };
    fit();
    void document.fonts.ready.then(fit);
    window.addEventListener("resize", fit);
    return () => window.removeEventListener("resize", fit);
  }, [heading, label, text, credit, headingSize, textSize, fitKey]);

  return (
    <div className={`pres-shell pres-shell--${variant}`}>
      <article
        ref={article}
        className={`pres-scripture pres-scripture--${variant}`}
      >
        <header className="pres-content__head">
          {heading ? (
            <h1
              className="pres-content__heading"
              style={headingSize ? { fontSize: `${headingSize}px` } : undefined}
            >
              {heading}
            </h1>
          ) : null}
          {label ? <span className="pres-content__label">{label}</span> : null}
        </header>
        <p
          className="pres-content__text"
          style={textSize ? { fontSize: `${textSize}px` } : undefined}
        >
          {text}
        </p>
        {counter ? (
          <span className="pres-content__counter">{counter}</span>
        ) : null}
        {credit ? <p className="pres-content__credit">{credit}</p> : null}
      </article>
    </div>
  );
}

/**
 * An image, video or audio file, taking over the whole screen.
 *
 * The file is fitted **inside** the window (`object-contain`, never cropped) and
 * centred in the space it does not fill, which is painted the projector's own
 * background colour — so a portrait photo on a wide screen never spills past the
 * edges, and nothing is ever cut off.
 *
 * A video can be a *part* of a file: the Media screen lets the operator choose
 * where it starts and where it stops, and whether it repeats, so a long clip can
 * be trimmed to the seconds that matter. Music gets a card instead of a blank
 * screen and plays once.
 *
 * Video and sound also answer the operator's play/pause/restart/stop buttons
 * and report back what they are actually doing: the operator screen cannot see
 * this one, so it is told rather than left guessing.
 */
function ProjectedMedia({
  payload,
  title,
  itemId,
  repeatVideos,
  hidden,
}: {
  payload: Extract<ContentPayload, { kind: "media" }>;
  title: string;
  itemId: string;
  /** Saved "stop or repeat" answer; a per-file choice in the item wins. */
  repeatVideos: boolean;
  hidden: boolean;
}) {
  const { src: source, onError } = usePlayableUrl(payload.path);
  const kind = payload.mediaKind ?? mediaKindFromPath(payload.path);
  const heading = payload.heading ?? title;
  const player = useRef<HTMLVideoElement | HTMLAudioElement | null>(null);

  // The part of the video to play. A picture and a piece of music never carry a
  // range, and only video repeats — sound has always played once and stopped.
  const clip: MediaClip | undefined =
    kind === "video"
      ? {
          startMs: Math.max(0, payload.startMs ?? 0),
          endMs: payload.endMs,
          repeat: payload.repeat ?? repeatVideos,
        }
      : undefined;
  const startSeconds = (clip?.startMs ?? 0) / 1000;
  const endMs = clip?.endMs;

  /**
   * Puts the player on the first frame of the chosen part.
   *
   * A seek made before the file knows its own length is ignored by the player,
   * which would silently start the video from the very beginning.
   */
  function seekToStart(element: HTMLVideoElement | HTMLAudioElement) {
    if (startSeconds > 0 && Number.isFinite(element.duration)) {
      element.currentTime = Math.min(startSeconds, element.duration);
    }
  }

  /** Where a video should stop, whether the range says so or the file ends. */
  function rangeEnd(
    element: HTMLVideoElement | HTMLAudioElement,
  ): number | undefined {
    if (endMs !== undefined) {
      return endMs;
    }
    return Number.isFinite(element.duration)
      ? element.duration * 1000
      : undefined;
  }

  /**
   * Holds the player inside the chosen range.
   *
   * Run on every `timeupdate`: a range that should repeat goes back to its
   * start, and one that should stop is paused on its last frame, so the
   * congregation sees the end of what the operator chose instead of the file
   * carrying on.
   */
  function holdWithinRange(element: HTMLVideoElement | HTMLAudioElement) {
    if (!clip) {
      return;
    }
    const action = clipEndAction(
      element.currentTime * 1000,
      clip,
      rangeEnd(element) ?? 0,
    );
    if (action === "restart") {
      element.currentTime = startSeconds;
      void element.play().catch(() => undefined);
      return;
    }
    if (action === "end") {
      element.pause();
      if (endMs !== undefined) {
        // Land exactly on the chosen end so the last frame stays visible.
        element.currentTime = endMs / 1000;
      }
      reportElement(element, true);
    }
  }

  // Hold still while covered, and carry on from the same place afterwards.
  const resume = useRef(false);
  useEffect(() => {
    const element = player.current;
    if (!element) {
      return;
    }
    if (hidden) {
      // Not loaded yet counts as playing: it was about to start.
      resume.current = !element.paused || element.readyState === 0;
      element.pause();
    } else if (resume.current) {
      resume.current = false;
      void element.play().catch(() => undefined);
    }
  }, [hidden]);

  // Commands from the operator screen, and reports back to it.
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;

    if (kind === "image") {
      // A picture has nothing to play; say so once so the Media screen shows
      // "showing" instead of "paused".
      void mediaApi
        .reportMediaPlayback({ playing: false, ended: false })
        .catch(() => undefined);
      return undefined;
    }

    const report = () => {
      if (player.current) {
        reportElement(player.current);
      }
    };

    listen<MediaPlaybackCommand>(EVENTS.mediaPlayback, (event) => {
      // A command for a different item is stale: it was aimed at whatever was
      // on the screen when the button was pressed.
      if (event.payload.itemId && event.payload.itemId !== itemId) {
        return;
      }
      const element = player.current;
      if (!element) {
        return;
      }

      switch (event.payload.action) {
        case "play": {
          // Held at the end of the range: playing again starts the range over
          // rather than instantly finishing again.
          const end =
            endMs ??
            (Number.isFinite(element.duration)
              ? element.duration * 1000
              : undefined);
          if (end !== undefined && element.currentTime * 1000 >= end - 50) {
            element.currentTime = startSeconds;
          }
          void element.play().catch(() => undefined);
          break;
        }
        case "pause":
          element.pause();
          break;
        case "restart":
          // "Start again" means the beginning of what is being shown, which is
          // the chosen start for a trimmed video — not the start of the file the
          // operator deliberately skipped.
          element.currentTime = startSeconds;
          void element.play().catch(() => undefined);
          break;
        case "stop":
          element.pause();
          element.currentTime = startSeconds;
          break;
      }
      // Report straight away so the button feels connected, then again when the
      // element has caught up.
      report();
      window.setTimeout(report, 250);
    }).then((fn) => {
      if (disposed) {
        fn();
        return;
      }
      unlisten = fn;
    });

    return () => {
      disposed = true;
      unlisten?.();
    };
    // `startSeconds`/`endMs` change with the projected item, which is also what
    // re-subscribes the command listener, so they belong in the deps.
  }, [itemId, kind, startSeconds, endMs]);

  /** Reports on the events the player itself raises. */
  const elementRef = useCallback(
    (element: HTMLVideoElement | HTMLAudioElement | null) => {
      player.current = element;
    },
    [],
  );

  return (
    <div className="pres-shell pres-shell--media">
      <div className="pres-media__frame">
        {kind === "video" ? (
          <video
            ref={elementRef}
            className="pres-media"
            src={source}
            onError={onError}
            autoPlay
            playsInline
            /*
              `loop` is deliberately not used. A repeating video is sent back to
              the start of the *chosen range*, not to the start of the file, and
              a video that should stop has to be able to reach its end.
            */
            onLoadedMetadata={(event) => {
              seekToStart(event.currentTarget);
              reportElement(event.currentTarget);
            }}
            onPlay={(event) => reportElement(event.currentTarget)}
            onPause={(event) => reportElement(event.currentTarget)}
            onEnded={(event) => {
              const element = event.currentTarget;
              if (clip?.repeat) {
                element.currentTime = startSeconds;
                void element.play().catch(() => undefined);
                return;
              }
              reportElement(element, true);
            }}
            onTimeUpdate={(event) => {
              holdWithinRange(event.currentTarget);
              reportElement(event.currentTarget, false, true);
            }}
          />
        ) : kind === "audio" ? (
          <div className="pres-audio">
            <span className="pres-audio__icon">♪</span>
            {heading ? (
              <h1 className="pres-content__heading">{heading}</h1>
            ) : null}
            <audio
              ref={elementRef}
              src={source}
              onError={onError}
              autoPlay
              onPlay={(event) => reportElement(event.currentTarget)}
              onPause={(event) => reportElement(event.currentTarget)}
              onEnded={(event) => reportElement(event.currentTarget, true)}
              onLoadedMetadata={(event) => reportElement(event.currentTarget)}
            />
          </div>
        ) : (
          <img className="pres-media" src={mediaUrl(payload.path)} alt={heading} />
        )}
      </div>
    </div>
  );
}

/** Last time a progress report was sent, so `timeupdate` cannot flood the IPC. */
let lastProgressReport = 0;

/**
 * Tells the operator screen what a media element is doing.
 *
 * `playing` is read from the element rather than assumed: a browser can refuse
 * autoplay, and a video that never started must not show as "playing".
 */
function reportElement(
  element: HTMLVideoElement | HTMLAudioElement,
  ended = false,
  progressOnly = false,
) {
  if (progressOnly) {
    const now = Date.now();
    if (now - lastProgressReport < 1000) {
      return;
    }
    lastProgressReport = now;
  }

  void mediaApi
    .reportMediaPlayback({
      playing: !element.paused && !element.ended,
      positionMs: element.currentTime * 1000,
      durationMs: Number.isFinite(element.duration)
        ? element.duration * 1000
        : 0,
      ended: ended || element.ended,
    })
    .catch(() => undefined);
}

const container = document.getElementById("presentation-root");
if (!container) {
  throw new Error("#presentation-root missing from presentation.html");
}

createRoot(container).render(<PresentationScreen />);
