/**
 * TypeScript mirrors of the Rust domain types.
 *
 * Rust serializes with `#[serde(rename_all = "camelCase")]`, so the shapes
 * below map 1:1 to `src-tauri/src/models/*` and
 * `src-tauri/src/scripture/reference.rs`. Keep them in sync when the Rust
 * types change.
 */

// ------------------------------------------------------------------- content

export type ContentType =
  | "scripture"
  | "lyrics"
  | "text"
  | "image"
  | "video"
  | "announcement"
  | "slide"
  | "song";

/** A structurally valid Scripture reference (never stored as a string). */
export interface ScriptureReference {
  bookId: number;
  chapter: number;
  startVerse?: number;
  endVerse?: number;
}

export interface DetectedContent {
  type: "scripture" | "text" | "unknown";
  reference?: ScriptureReference;
  text?: string;
}

export interface DetectionResult {
  content: DetectedContent;
  /** 0.0 – 1.0; absent when the detection is not scored. */
  confidence?: number;
  /** Recognized by its words; nobody named it. */
  quoted?: boolean;
}

// ------------------------------------------------------------------- speech

export interface TranscriptSegment {
  text: string;
  startMs: number;
  endMs: number;
  confidence?: number;
}

export interface Transcript {
  text: string;
  segments: TranscriptSegment[];
  /** "mock" transcripts are development placeholders, never real speech. */
  source: "mock" | "moonshine";
  sampleCount: number;
}

export interface SpeechManagerState {
  listening: boolean;
  /** A voice model was found, so words can be written down. */
  modelFound: boolean;
  segmentsSeen: number;
  transcriptsGenerated: number;
  lastError?: string;
}

// -------------------------------------------------------------------- audio

export interface AudioDeviceInfo {
  id: string;
  name: string;
  isDefault: boolean;
  defaultSampleRate: number;
  channels: number;
}

export interface AudioCaptureState {
  capturing: boolean;
  deviceId?: string;
  sampleRate?: number;
  channels?: number;
  bufferedSamples: number;
}

// -------------------------------------------------------------------- bible

export interface Translation {
  id: string;
  name: string;
  language: string;
  abbreviation?: string;
  isDefault: boolean;
  createdAt: string;
  /**
   * True for the Bibles that come with Selah (WEB, KJV, ASV). They cannot be
   * renamed or removed.
   */
  builtin: boolean;
  /** `bundled`, `catalogue` or `operator` — where the translation came from. */
  origin: string;
}

export interface TranslationStatus {
  translation: Translation;
  verseCount: number;
}

/**
 * One published translation Selah knows how to hold.
 *
 * Metadata only — nothing is downloaded, and the words still come from a file
 * the operator owns or from verses they supply.
 */
export interface CatalogueEntry {
  id: string;
  name: string;
  abbreviation: string;
  language: string;
  /** `Classic`, `Modern`, `Everyday`, or `Added by you`. */
  group: string;
  /** One of Selah's own three, which cannot be removed. */
  builtin: boolean;
  installed: boolean;
  verseCount: number;
  /** Whether the translation text itself is public domain. */
  publicDomain: boolean;
}

export interface BibleBook {
  id: number;
  name: string;
  testament: "old" | "new" | string;
  abbreviation?: string;
  /** Canonical chapter count, resolved from the Rust Scripture registry. */
  chapters: number;
}

export interface Verse {
  translationId: string;
  bookId: number;
  chapter: number;
  verse: number;
  text: string;
}

export interface Passage {
  translationId: string;
  reference: string;
  verses: Verse[];
  text: string;
}

/**
 * A theme to offer when a search finds nothing.
 *
 * A suggestion is only a reference (plus the theme it answers) — the words
 * come from the installed translation.
 */
export interface TopicSuggestion {
  topic: string;
  why: string;
  bookId: number;
  chapter: number;
  verse: number;
  /** Human-readable reference, e.g. `Philippians 4:6`. */
  reference: string;
}

/** What a search found, and what to try when it found nothing. */
export interface BibleSearchResult {
  verses: Verse[];
  /** True when the exact words did not match and these are the closest. */
  related: boolean;
  /** Themes to offer when no verse matched at all. */
  suggestions: TopicSuggestion[];
}

/** One verse typed or pasted into the Custom translation tab. */
export interface CustomVerseInput {
  /** Book name, abbreviation or number, e.g. `John`, `Ps`, `43`. */
  book: string;
  chapter: number;
  verse: number;
  text: string;
}

export interface SaveCustomVersesRequest {
  /** Short id the verses are filed under, e.g. `my-notes`. */
  translationId?: string;
  /** Name shown in the Bible picker. */
  name?: string;
  abbreviation?: string;
  verses: CustomVerseInput[];
}

/** What was saved, and anything the operator should know about it. */
export interface CustomVerseImportResult {
  translationId: string;
  reference: string;
  bookId: number;
  chapter: number;
  versesSaved: number;
  /** Verse numbers inside the saved range that were not supplied. */
  missingVerses: number[];
}

// ------------------------------------------------------------- presentation

export type MediaKind = "image" | "video" | "audio";

/** What the operator asked the projector's player to do. */
export type MediaPlaybackAction = "play" | "pause" | "restart" | "stop";

/**
 * What the projector window says it is playing.
 *
 * A video keeps moving after it is on the screen, and only the projector knows
 * whether it really started, so the operator screen is told rather than
 * guessing.
 */
export interface MediaPlaybackState {
  /** The item on screen, when there is one. */
  itemId?: string;
  /** `image`, `video` or `audio`, when the item is media. */
  mediaKind?: MediaKind;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  /** A video that has run to its end. */
  ended: boolean;
}

export type ContentPayload =
  | {
      kind: "scripture";
      reference: string;
      translation: string;
      text: string;
      /** The same verse from a second Bible, shown underneath. */
      second?: string;
      /** Operator-supplied heading; wins over the reference on screen. */
      heading?: string;
      /**
       * Exact heading size in CSS pixels, chosen on the Bible screen. Absent
       * means "use the saved projector size".
       */
      headingSize?: number;
      /** Exact verse size in CSS pixels. Absent uses the saved projector size. */
      textSize?: number;
    }
  | { kind: "text"; heading?: string; text: string }
  | {
      kind: "media";
      path: string;
      /** Absent for files registered by an earlier build. */
      mediaKind?: MediaKind;
      /** Optional caption drawn over the media. */
      heading?: string;
      /** Where playback begins, in milliseconds. Absent means the beginning. */
      startMs?: number;
      /** Where playback ends, in milliseconds. Absent runs to the end. */
      endMs?: number;
      /**
       * Whether a video starts again at the end (or at the end of the chosen
       * range) instead of stopping. Absent for pictures and sound; the projector
       * then follows the saved Screen setting.
       */
      repeat?: boolean;
    }
  | {
      kind: "song";
      title: string;
      label?: string;
      text: string;
      /** The same words in a second language, shown underneath. */
      second?: string;
      /** 1-based position of this section within the song. */
      index: number;
      total: number;
      /** Writers, copyright and licence, drawn small. */
      credit?: string;
    }
  | {
      kind: "countdown";
      heading?: string;
      /** How long to count for, from when it is shown. */
      seconds?: number;
      /** Or the time of day to count down to, as `HH:MM`. */
      until?: string;
      /** Move on to the next slide at zero. */
      thenNext: boolean;
    }
  | {
      kind: "loop";
      title: string;
      /** How long each one stays up. */
      seconds: number;
      slides: ContentPayload[];
    };

export interface PresentationItem {
  id: string;
  contentType: ContentType;
  title: string;
  payload: ContentPayload;
  /** The theme chosen for this item; absent follows Settings. */
  themeId?: string;
}

/** A line laid over whatever is on the screen. */
export interface ScreenMessage {
  text: string;
  /** When it goes away by itself, in milliseconds since 1970. */
  untilMs?: number | null;
}

/** What only the people on the stage see. */
export interface StageNotes {
  message?: string | null;
  /** When the speaker's time is up, in milliseconds since 1970. */
  timerEnds?: number | null;
}

export interface PresentationState {
  current?: PresentationItem;
  queue: PresentationItem[];
  history: PresentationItem[];
  mode: ScreenMode;
  /** The service plan being run, if any. */
  planId?: string | null;
  /** When the current item went up, in milliseconds since 1970. */
  shownAt: number;
  message?: ScreenMessage | null;
  stage: StageNotes;
}

/**
 * What the projector is doing with the current item. Everything but `normal`
 * hides it without losing the place in the service.
 */
export type ScreenMode = "normal" | "black" | "logo" | "clear";

/** One plan item with the slides it opens out into. */
export interface PlanEntry {
  itemId: string;
  typeName: string;
  title: string;
  slides: PresentationItem[];
  themeId?: string | null;
  /** Why this item cannot be shown. */
  problem?: string | null;
}

export interface Plan {
  id: string;
  name: string;
  entries: PlanEntry[];
}

/** One result of the quick search, ready to show or add to a plan. */
export interface QuickResult {
  kind: "song" | "scripture" | "image" | "video" | "audio";
  title: string;
  detail: string;
  typeName: string;
  /** JSON, exactly as a plan item stores it. */
  payload: string;
}

/** A persisted presentation row (with its ordered item records). */
export interface Presentation {
  id: string;
  name: string;
  createdAt: string;
  updatedAt: string;
  items?: PresentationItemRecord[];
}

export interface PresentationItemRecord {
  id: string;
  presentationId: string;
  typeName: string;
  position: number;
  payload: string;
}

export interface DisplayInfo {
  index: number;
  name?: string;
  size: [number, number];
  position: [number, number];
  scaleFactor: number;
  isPrimary: boolean;
}

// -------------------------------------------------------------------- media

export interface MediaItem {
  id: string;
  kind: "image" | "video" | "audio" | string;
  name: string;
  path: string;
  metadata?: Record<string, unknown>;
  createdAt: string;
}

/** One row in the media folder picker. */
export interface DirectoryEntry {
  name: string;
  path: string;
  isDir: boolean;
  /** `image` / `video` / `audio` for files Selah can present. */
  mediaKind?: MediaKind;
}

/** The contents of one folder, as listed by the media folder picker. */
export interface DirectoryListing {
  path: string;
  parent?: string;
  entries: DirectoryEntry[];
}

/** The result of loading a folder into the media library. */
export interface MediaScan {
  directory: string;
  /** Files registered for the first time by this scan. */
  added: number;
  /** Media files now known inside the folder. */
  total: number;
  /**
   * Folders inside the chosen folder that could not be read. Reported so files
   * never appear to be missing without explanation.
   */
  skipped: number;
  /**
   * True when Selah stopped before the end of the folder — the file limit was
   * reached, or the folder tree was deeper than Selah walks.
   */
  truncated: boolean;
  items: MediaItem[];
}

/**
 * How a video should be played: where to begin, where to stop, and whether it
 * starts again instead of stopping.
 *
 * A clip with no range (`startMs: 0`, no `endMs`) is still meaningful: it is the
 * "stop or repeat" choice for the whole file, which is what the Screen setting
 * holds by default.
 */
export interface MediaClip {
  /** Where playback begins, in milliseconds from the start of the file. */
  startMs: number;
  /** Where playback ends, in milliseconds. Absent runs to the end. */
  endMs?: number;
  /** Whether playback starts again at `startMs` instead of stopping. */
  repeat: boolean;
}

/** The clip as sent to the backend; `repeat` may be left to the saved setting. */
export interface MediaClipRequest {
  startMs?: number;
  endMs?: number;
  repeat?: boolean;
}

// -------------------------------------------------------------------- songs

/** One section of a song (verse, chorus, bridge…). */
export interface SongSection {
  id: string;
  label?: string;
  text: string;
  /** The same words in a second language. */
  second?: string | null;
  /** 1-based order within the song. */
  position: number;
}

export interface Song {
  id: string;
  title: string;
  author?: string;
  copyright?: string;
  ccliNumber?: string;
  /** 1-based section positions as they are sung; empty is straight through. */
  order: number[];
  createdAt: string;
  updatedAt: string;
  /** Absent in the library list; present when one song is loaded. */
  sections?: SongSection[];
}

/** A section as sent to the backend (the store assigns ids). */
export interface SongSectionInput {
  label?: string;
  text: string;
  second?: string;
}

export interface SongInput {
  title: string;
  author?: string;
  copyright?: string;
  ccliNumber?: string;
  order: number[];
  sections: SongSectionInput[];
}

/** What came of importing songs. */
export interface SongImport {
  added: string[];
  alreadyThere: string[];
  /** Files that could not be read, each with the reason. */
  failed: string[];
}

// ---------------------------------------------------------------- settings

/**
 * Where the branding overlay sits on the projector.
 *
 * The overlay hugs one edge and is centred along it, so a logo always looks
 * deliberate rather than floating.
 */
export type BrandingPosition = "top" | "bottom" | "left" | "right";

/**
 * The operator's branding: a line of text and/or a logo image, drawn over every
 * projected item so the screen looks like their church's.
 *
 * Both parts are optional — an empty text and no logo simply means no branding,
 * so there is no separate on/off switch to fall out of sync.
 */
export interface BrandingSettings {
  position: BrandingPosition;
  /** Church name, service title, slogan… */
  text?: string;
  /** Absolute path to a logo image; drawn through the `asset:` protocol. */
  logo?: string;
  /** Overlay size as a percentage of the projected text size. */
  sizePercent: number;
}

/** How words look on the screen. */
export interface Look {
  background: string;
  /** A picture or video behind the words, instead of the plain colour. */
  backgroundFile?: string | null;
  /** How much the picture is darkened, in percent. */
  dim: number;
  fontSize: number;
  /** Projected typeface; one of the bundled families (see `lib/fonts`). */
  fontFamily: string;
}

/** A named look that songs, verses or one plan item can use. */
export interface Theme extends Look {
  id: string;
  name: string;
}

/** What a screen besides the congregation's can show. */
export type ScreenKind = "congregation" | "stage" | "lowerThirds";

export interface ExtraScreen {
  display: number;
  shows: ScreenKind;
}

/** Who can open Selah's pages in a browser. */
export type Reach = "off" | "thisComputer" | "network";

/** Where those pages are, once they are on. */
export interface SharingState {
  local?: string | null;
  network?: string | null;
  code: string;
  /** Why they could not be turned on. */
  problem?: string | null;
}

export interface AppSettings {
  general: {
    appName: string;
    defaultTranslationId?: string;
    theme: string;
    /** The church's CCLI licence, printed with songs that have a number. */
    ccliLicence?: string;
    /** Only the Live page, for a new volunteer. */
    volunteerMode?: boolean;
  };
  audio: {
    inputDeviceId?: string;
    sampleRate: number;
  };
  /** Songs and plans shared through a folder other computers see as well. */
  library: { folder?: string | null };
  midi: {
    on: boolean;
    /** The button taught for each live action. */
    buttons: Record<string, string>;
  };
  speech: {
    /** The operator's own voice model, instead of the one Selah brings. */
    modelPath?: string | null;
    /** Suggest verses that are quoted without being named. */
    quotes: boolean;
    /** Let "next slide" and "previous slide" change the slide. */
    commands: boolean;
  };
  /** The look here is the standard one; `themes` are the others. */
  presentation: Look & {
    /** The congregation's screen; absent picks one that is not the operator's. */
    displayIndex?: number;
    /** Whether this computer has a screen for the congregation at all. */
    ownScreen: boolean;
    /** Other connected screens that are in use. */
    extraScreens: ExtraScreen[];
    fullscreen: boolean;
    themes: Theme[];
    songThemeId?: string | null;
    scriptureThemeId?: string | null;
    /** A second Bible whose words are shown under the first. */
    secondTranslationId?: string | null;
    /** No longer used; kept so that older versions can read the settings. */
    followLive: boolean;
    /** The operator's own logo and line of text, drawn on every item. */
    branding: BrandingSettings;
    /**
     * Whether a video starts again when it reaches the end (or the end of the
     * time range chosen for it on the Media screen). The per-file choice there
     * starts from this.
     */
    repeatVideos: boolean;
    /** How long one slide takes to fade into the next; 0 is a straight cut. */
    fadeMs: number;
  };
  /** Where the media library reads files from (chosen at runtime). */
  media: {
    directory?: string;
    recursive: boolean;
  };
  sharing: {
    reach: Reach;
    /** Six digits every page asks for; empty makes a new one. */
    code: string;
  };
}

export interface SetupState {
  completed: boolean;
  hasTranslations: boolean;
  hasModel: boolean;
}

// ------------------------------------------------------------------- events

/** Sent several times a second while listening. */
export interface SpeechLevelEvent {
  /** Loudest sound since the last event, 0 to 1. */
  level: number;
  /** Someone is speaking right now. */
  speaking: boolean;
  /** Nothing at all has come from the microphone for a few seconds. */
  silent: boolean;
}

export interface DetectionEvent {
  source: string;
  results: DetectionResult[];
}

export interface PresentationChangedEvent {
  item?: PresentationItem | null;
  mode: ScreenMode;
  projected: boolean;
  shownAt: number;
  message?: ScreenMessage | null;
}

export interface PresentationDisplayEvent {
  open: boolean;
}

/** Payload of `media://playback` — what the operator asked the player to do. */
export interface MediaPlaybackCommand {
  action: MediaPlaybackAction;
  /** The item the action is for, so a stale command cannot affect a new file. */
  itemId?: string;
}

/** Serialized error payload returned by failing commands. */
export interface ErrorPayload {
  kind: string;
  message: string;
}

/** How sharing songs and plans with other computers is going. */
export interface SharedLibraryState {
  upToDateAt?: number | null;
  problem?: string | null;
}
