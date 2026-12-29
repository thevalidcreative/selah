//! Persisted application settings.
//!
//! Stored as a single JSON document in the `settings` table so new fields do
//! not require schema migrations. Defaults are conservative.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneralSettings {
    pub app_name: String,
    pub default_translation_id: Option<String>,
    pub theme: String,
    /// The church's CCLI licence, printed with songs that have a CCLI number.
    #[serde(default)]
    pub ccli_licence: Option<String>,
    /// Only the Live page, so a new volunteer cannot change anything else.
    #[serde(default)]
    pub volunteer_mode: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSettings {
    pub input_device_id: Option<String>,
    /// 0 = device default sample rate.
    pub sample_rate: u32,
}

/// Older versions stored more here (an on/off choice, sample rates); those
/// fields are ignored when read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SpeechSettings {
    /// A voice model folder to use instead of the one that comes with Selah.
    pub model_path: Option<String>,
    /// Suggest verses that are quoted without being named.
    pub quotes: bool,
    /// Let "next slide" and "previous slide" change the slide.
    pub commands: bool,
}

impl Default for SpeechSettings {
    fn default() -> Self {
        Self {
            model_path: None,
            quotes: true,
            commands: false,
        }
    }
}

/// Font family the projector draws with when a setting does not name one.
pub fn default_font_family() -> String {
    "Creato Display".to_string()
}

/// Background colour the projector falls back to when none is set.
pub fn default_background() -> String {
    "#000000".to_string()
}

/// Text size (in CSS pixels) the projector falls back to when none is set.
pub fn default_font_size() -> u32 {
    64
}

/// Which edge of the screen the branding overlay is drawn against.
///
/// Stored in settings, so the set of values is deliberately small and stable:
/// an unknown value from a hand-edited document falls back to the default
/// rather than failing to load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BrandingPosition {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

impl BrandingPosition {
    /// The CSS class-safe name used by the presentation window.
    pub fn as_str(self) -> &'static str {
        match self {
            BrandingPosition::Top => "top",
            BrandingPosition::Bottom => "bottom",
            BrandingPosition::Left => "left",
            BrandingPosition::Right => "right",
        }
    }
}

/// Longest branding line Selah will draw. Anything longer is trimmed in
/// [`BrandingSettings::sanitized`] so a pasted paragraph cannot be mistaken for
/// projected content.
pub const MAX_BRANDING_TEXT: usize = 120;

/// The operator's own branding: a line of text and/or a logo image, drawn on
/// every projected item.
///
/// Both are optional: an empty `text` and no `logo` simply means "no branding",
/// so there is no separate on/off flag to fall out of sync with the content.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BrandingSettings {
    /// Which edge the overlay hugs.
    pub position: BrandingPosition,
    /// Church name, service title, slogan…
    pub text: Option<String>,
    /// Absolute path to a logo image the operator chose. The projector window
    /// receives it as an `asset:` URL, exactly like media files.
    pub logo: Option<String>,
    /// How much smaller than the projected text the overlay is, as a
    /// percentage. Kept small so branding never competes with Scripture.
    #[serde(default = "default_branding_size_percent")]
    pub size_percent: u32,
}

impl BrandingSettings {
    /// Largest overlay size allowed, as a percentage of the projected text.
    pub const MAX_SIZE_PERCENT: u32 = 60;
    /// Smallest overlay size allowed.
    pub const MIN_SIZE_PERCENT: u32 = 10;

    /// Trims, de-duplicates whitespace and repairs values that would render
    /// badly.
    pub fn sanitized(&self) -> (Self, bool) {
        let mut fixed = self.clone();
        let mut changed = false;

        let text = self
            .text
            .as_deref()
            .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|t| !t.is_empty())
            .map(|t| {
                if t.chars().count() > MAX_BRANDING_TEXT {
                    t.chars().take(MAX_BRANDING_TEXT).collect::<String>()
                } else {
                    t
                }
            });
        if text != fixed.text {
            fixed.text = text;
            changed = true;
        }

        // Only an absolute path can be opened by the projector window; a
        // relative one is a typo rather than something to guess at.
        let logo = self
            .logo
            .as_deref()
            .map(str::trim)
            .filter(|l| std::path::Path::new(l).is_absolute())
            .map(str::to_string);
        if logo != fixed.logo {
            fixed.logo = logo;
            changed = true;
        }

        if !(Self::MIN_SIZE_PERCENT..=Self::MAX_SIZE_PERCENT).contains(&self.size_percent) {
            fixed.size_percent = Self::default().size_percent;
            changed = true;
        }

        (fixed, changed)
    }

    /// Whether there is anything to draw at all.
    pub fn is_empty(&self) -> bool {
        self.text.is_none() && self.logo.is_none()
    }
}

/// Default overlay size, as a percentage of the projected text.
pub fn default_branding_size_percent() -> u32 {
    30
}

impl Default for BrandingSettings {
    fn default() -> Self {
        Self {
            position: BrandingPosition::default(),
            text: None,
            logo: None,
            size_percent: default_branding_size_percent(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationSettings {
    /// The congregation's screen. `None` picks one that is not the operator's.
    pub display_index: Option<usize>,
    /// Whether this computer has a screen for the congregation at all. A church
    /// that only feeds a stream or a video mixer turns it off.
    #[serde(default = "yes")]
    pub own_screen: bool,
    /// Other connected screens that are in use.
    #[serde(default)]
    pub extra_screens: Vec<ExtraScreen>,
    pub fullscreen: bool,
    #[serde(default = "default_background")]
    pub background: String,
    #[serde(default = "default_font_size")]
    pub font_size: u32,
    /// Family used for projected text. Matched against the frontend font
    /// catalog, so a stale value simply falls back to the interface default.
    #[serde(default = "default_font_family")]
    pub font_family: String,
    /// No longer used. Kept, because older versions cannot read settings (or a
    /// restored backup) without it.
    #[serde(default = "yes")]
    pub follow_live: bool,
    /// The operator's own logo and line of text, drawn on every projected item.
    #[serde(default)]
    pub branding: BrandingSettings,
    /// Whether a video starts again when it reaches the end (or the end of the
    /// time range chosen for it on the Media screen).
    ///
    /// This is the default the per-file choice on the Media screen starts from,
    /// so a church that always wants video to loop sets it once; a church that
    /// would rather it stop on its last frame sets it the other way and nothing
    /// else needs touching.
    #[serde(default = "default_repeat_videos")]
    pub repeat_videos: bool,
    /// How long one slide takes to fade into the next, in milliseconds. Zero is
    /// a straight cut.
    #[serde(default = "default_fade_ms")]
    pub fade_ms: u32,
    /// A picture or video behind the words, instead of the plain colour.
    #[serde(default)]
    pub background_file: Option<String>,
    /// How much `background_file` is darkened, in percent, to keep words clear.
    #[serde(default = "default_dim")]
    pub dim: u32,
    /// Other looks to choose from. The fields above are the standard one.
    #[serde(default)]
    pub themes: Vec<Theme>,
    /// Themes used for songs and for Bible passages. `None` is the standard look.
    #[serde(default)]
    pub song_theme_id: Option<String>,
    #[serde(default)]
    pub scripture_theme_id: Option<String>,
    /// A second Bible whose words are shown under the first.
    #[serde(default)]
    pub second_translation_id: Option<String>,
}

/// Something a screen can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenKind {
    /// The same as the main screen.
    Congregation,
    /// Large words, what comes next and the time, for whoever is on the stage.
    Stage,
    /// Only the words along the bottom, over green, for a video mixer.
    LowerThirds,
}

/// A connected screen besides the congregation's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraScreen {
    pub display: usize,
    pub shows: ScreenKind,
}

fn yes() -> bool {
    true
}

/// Who can open Selah's pages in a browser.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reach {
    #[default]
    Off,
    /// Programs on this computer, such as OBS.
    ThisComputer,
    /// Phones, tablets and computers on the same network as well.
    Network,
}

/// Pages for phones, tablets and video programs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SharingSettings {
    pub reach: Reach,
    /// Six digits every page asks for. Leaving it empty makes a new one.
    pub code: String,
}

impl SharingSettings {
    /// Makes sure sharing is never on without a proper code.
    pub fn sanitized(mut self) -> Self {
        let proper = self.code.len() == 6 && self.code.bytes().all(|b| b.is_ascii_digit());
        if self.reach != Reach::Off && !proper {
            self.code = format!("{:06}", uuid::Uuid::new_v4().as_u128() % 1_000_000);
        }
        self
    }
}

/// Sharing songs and plans with other computers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LibrarySettings {
    /// A folder every computer can see. `None` keeps the library to this one.
    pub folder: Option<String>,
}

/// MIDI pedals and pads.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MidiSettings {
    pub on: bool,
    /// The button taught for each live action, such as `next`.
    pub buttons: std::collections::BTreeMap<String, String>,
}

/// A named look for the words on the projector.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: String,
    pub name: String,
    #[serde(default = "default_background")]
    pub background: String,
    #[serde(default)]
    pub background_file: Option<String>,
    #[serde(default = "default_dim")]
    pub dim: u32,
    #[serde(default = "default_font_size")]
    pub font_size: u32,
    #[serde(default = "default_font_family")]
    pub font_family: String,
}

/// Dark enough for white words over most photographs.
fn default_dim() -> u32 {
    40
}

/// Darker than this and the picture is not worth having.
const MAX_DIM: u32 = 90;

/// A short fade: soft, but never behind the singing.
fn default_fade_ms() -> u32 {
    250
}

/// Whether video repeats by default.
///
/// On, because a projected background loop that stops the moment it ends is
/// usually a mistake rather than a decision — and because it is what Selah did
/// before the choice existed.
pub fn default_repeat_videos() -> bool {
    true
}

impl Default for PresentationSettings {
    fn default() -> Self {
        Self {
            display_index: None,
            own_screen: true,
            extra_screens: Vec::new(),
            fullscreen: true,
            background: default_background(),
            font_size: default_font_size(),
            font_family: default_font_family(),
            follow_live: true,
            branding: BrandingSettings::default(),
            repeat_videos: default_repeat_videos(),
            fade_ms: default_fade_ms(),
            background_file: None,
            dim: default_dim(),
            themes: Vec::new(),
            song_theme_id: None,
            scripture_theme_id: None,
            second_translation_id: None,
        }
    }
}

/// Where the media library reads files from.
///
/// Nothing is hardcoded: the operator picks a folder at runtime and Selah
/// remembers it, so the same installation works on any machine.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSettings {
    /// Folder chosen by the operator. `None` until they pick one.
    pub directory: Option<String>,
    /// Whether sub-folders are read as well.
    pub recursive: bool,
}

impl PresentationSettings {
    /// Every file the projector window has to be able to read for its look.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.themes
            .iter()
            .map(|theme| &theme.background_file)
            .chain([&self.background_file, &self.branding.logo])
            .filter_map(|file| file.as_deref())
    }

    /// Repairs values that would break the projector window.
    ///
    /// Settings are a free-form JSON document, so a hand-edited or partially
    /// written file can contain a malformed background colour (for example
    /// `#06666`) or a font size small enough to be unreadable from the back of
    /// a room. Rather than silently render a black-on-black or hair-thin
    /// service, clamp those two fields back into a safe range and report
    /// whether anything was changed.
    pub fn sanitized(&self) -> (Self, bool) {
        let mut fixed = self.clone();
        let mut changed = false;

        if !is_valid_hex_color(&self.background) {
            fixed.background = Self::default().background;
            changed = true;
        }
        if !(MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&self.font_size) {
            fixed.font_size = Self::default().font_size;
            changed = true;
        }
        if self.fade_ms > MAX_FADE_MS {
            fixed.fade_ms = MAX_FADE_MS;
            changed = true;
        }
        if self.font_family.trim().is_empty() {
            fixed.font_family = Self::default().font_family;
            changed = true;
        }

        fixed.dim = fixed.dim.min(MAX_DIM);
        for theme in &mut fixed.themes {
            theme.name = theme.name.trim().to_string();
            if theme.name.is_empty() {
                theme.name = "Untitled".to_string();
            }
            if !is_valid_hex_color(&theme.background) {
                theme.background = default_background();
            }
            theme.font_size = theme.font_size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
            theme.dim = theme.dim.min(MAX_DIM);
            if theme.font_family.trim().is_empty() {
                theme.font_family = default_font_family();
            }
        }
        // A deleted theme must not stay chosen.
        let known = |id: &String| self.themes.iter().any(|theme| &theme.id == id);
        fixed.song_theme_id = fixed.song_theme_id.filter(known);
        fixed.scripture_theme_id = fixed.scripture_theme_id.filter(known);
        changed |= fixed != *self;

        let (branding, branding_changed) = self.branding.sanitized();
        if branding_changed {
            fixed.branding = branding;
            changed = true;
        }

        (fixed, changed)
    }
}

/// Longest fade; anything slower leaves the words behind the service.
const MAX_FADE_MS: u32 = 2000;
/// Smallest projector font size considered readable (theatre/back-of-room).
const MIN_FONT_SIZE: u32 = 16;
/// Largest projector font size; above this a single word fills the screen.
const MAX_FONT_SIZE: u32 = 200;

/// Whether `value` is a `#RRGGBB` colour literal.
fn is_valid_hex_color(value: &str) -> bool {
    let Some(digits) = value.strip_prefix('#') else {
        return false;
    };
    digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub general: GeneralSettings,
    pub audio: AudioSettings,
    pub speech: SpeechSettings,
    pub presentation: PresentationSettings,
    /// Where the media library reads files from (chosen at runtime).
    #[serde(default)]
    pub media: MediaSettings,
    pub sharing: SharingSettings,
    pub midi: MidiSettings,
    pub library: LibrarySettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            general: GeneralSettings {
                app_name: "Selah".to_string(),
                default_translation_id: None,
                theme: "dark".to_string(),
                ccli_licence: None,
                volunteer_mode: false,
            },
            audio: AudioSettings {
                input_device_id: None,
                sample_rate: 0,
            },
            speech: SpeechSettings::default(),
            presentation: PresentationSettings::default(),
            media: MediaSettings::default(),
            sharing: SharingSettings::default(),
            midi: MidiSettings::default(),
            library: LibrarySettings::default(),
        }
    }
}

/// Storage key for the settings JSON document.
pub const SETTINGS_KEY: &str = "app_settings";
/// Storage key marking that the first-run setup has been completed.
pub const SETUP_COMPLETE_KEY: &str = "setup_complete";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_are_sane() {
        let s = AppSettings::default();
        assert_eq!(s.speech.model_path, None);
        assert_eq!(s.audio.input_device_id, None);
    }

    #[test]
    fn serde_roundtrip() {
        let s = AppSettings::default();
        let json = serde_json::to_string(&s).unwrap();
        let back: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn sharing_always_has_a_code() {
        let shared = SharingSettings {
            reach: Reach::Network,
            code: "12".into(),
        }
        .sanitized();
        assert_eq!(shared.code.len(), 6);
        assert_eq!(shared.clone().sanitized(), shared);
        assert!(SharingSettings::default().sanitized().code.is_empty());
    }

    #[test]
    fn speech_settings_of_older_versions_still_load() {
        let json = r#"{
            "speech": { "recognizer": "whisper", "modelPath": "/x", "language": null,
                        "threads": 4, "vadEnabled": true, "speechSampleRate": 16000 }
        }"#;
        let s: AppSettings = serde_json::from_str(json).unwrap();
        assert_eq!(s.speech.model_path.as_deref(), Some("/x"));
    }

    #[test]
    fn sanitize_repairs_malformed_projector_settings() {
        // Reproduces the truncated values seen in a real settings document:
        // an invalid 5-digit colour and a font size far too small to read.
        let broken = PresentationSettings {
            display_index: None,
            fullscreen: false,
            background: "#06666".to_string(),
            font_size: 10,
            font_family: "   ".to_string(),
            follow_live: true,
            branding: BrandingSettings::default(),
            // A settings document written before the choice existed has no
            // `repeatVideos` key at all; `serde` fills the default in.
            repeat_videos: crate::models::settings::default_repeat_videos(),
            fade_ms: 60_000,
            song_theme_id: Some("deleted".to_string()),
            ..PresentationSettings::default()
        };
        let (fixed, changed) = broken.sanitized();
        assert!(changed);
        assert_eq!(fixed.background, "#000000");
        assert_eq!(fixed.font_size, 64);
        assert_eq!(fixed.fade_ms, MAX_FADE_MS);
        assert_eq!(fixed.song_theme_id, None);
        assert_eq!(fixed.font_family, "Creato Display");
        // Fields that were already valid are left alone.
        assert!(!fixed.fullscreen);
        assert!(fixed.follow_live);
    }

    #[test]
    fn a_settings_document_without_the_repeat_choice_still_loads() {
        // Settings written by an earlier build have no `repeatVideos` key at
        // all. Video must keep looping the way it always did, rather than
        // silently starting to stop on its last frame.
        let json = r##"{
            "presentation": { "displayIndex": null, "fullscreen": true,
                              "background": "#101010", "fontSize": 72, "followLive": true }
        }"##;
        let settings: AppSettings = serde_json::from_str(json).unwrap();
        assert!(settings.presentation.repeat_videos);

        // An explicit choice — including "stop at the end" — is what is kept.
        let off = r##"{
            "presentation": { "displayIndex": null, "fullscreen": true,
                              "background": "#101010", "fontSize": 72, "followLive": true,
                              "repeatVideos": false }
        }"##;
        let settings: AppSettings = serde_json::from_str(off).unwrap();
        assert!(!settings.presentation.repeat_videos);
    }

    #[test]
    fn settings_written_before_fonts_and_media_existed_still_load() {
        // A settings document from an earlier build names neither a font nor a
        // media folder; both must fall back to defaults rather than fail.
        let json = r##"{
            "general": { "appName": "Selah", "defaultTranslationId": null, "theme": "dark" },
            "audio": { "inputDeviceId": null, "sampleRate": 0 },
            "speech": { "recognizer": "mock", "modelPath": null, "language": null,
                        "threads": 4, "vadEnabled": true, "speechSampleRate": 16000 },
            "presentation": { "displayIndex": null, "fullscreen": true,
                              "background": "#101010", "fontSize": 72, "followLive": true }
        }"##;
        let s: AppSettings = serde_json::from_str(json).unwrap();
        assert_eq!(s.presentation.font_family, "Creato Display");
        assert_eq!(s.presentation.font_size, 72);
        assert_eq!(s.media.directory, None);
        assert!(!s.media.recursive);
    }

    #[test]
    fn sanitize_leaves_valid_settings_untouched() {
        let settings = PresentationSettings::default();
        let (fixed, changed) = settings.sanitized();
        assert!(!changed);
        assert_eq!(fixed, settings);
    }

    #[test]
    fn branding_without_text_or_logo_draws_nothing() {
        let branding = BrandingSettings::default();
        assert!(branding.is_empty());
        assert_eq!(branding.position, BrandingPosition::Bottom);
        assert_eq!(branding.size_percent, default_branding_size_percent());
    }

    #[test]
    fn branding_text_is_trimmed_and_capped() {
        // A pasted paragraph must not turn into projected content: the overlay
        // is one line, so it is collapsed and cut to length.
        let crowded = BrandingSettings {
            text: Some(format!("  Grace   Chapel\n{}", "x".repeat(400))),
            ..BrandingSettings::default()
        };
        let (fixed, changed) = crowded.sanitized();
        assert!(changed);
        let text = fixed.text.expect("text kept");
        assert!(text.starts_with("Grace Chapel x"));
        assert_eq!(text.chars().count(), MAX_BRANDING_TEXT);
    }

    #[test]
    fn a_relative_logo_path_is_dropped_but_a_real_one_is_kept() {
        let wrong = BrandingSettings {
            logo: Some("logo.png".to_string()),
            ..BrandingSettings::default()
        };
        let (fixed, changed) = wrong.sanitized();
        assert!(changed);
        assert_eq!(fixed.logo, None);

        // An absolute path needs a drive letter on Windows.
        let absolute = if cfg!(windows) {
            r"C:\Users\someone\logo.png"
        } else {
            "/Users/someone/logo.png"
        };
        let right = BrandingSettings {
            logo: Some(absolute.to_string()),
            size_percent: 40,
            ..BrandingSettings::default()
        };
        let (fixed, changed) = right.sanitized();
        assert!(!changed);
        assert_eq!(fixed.logo.as_deref(), Some(absolute));
    }

    #[test]
    fn an_out_of_range_branding_size_falls_back() {
        let silly = BrandingSettings {
            size_percent: 5000,
            ..BrandingSettings::default()
        };
        let (fixed, changed) = silly.sanitized();
        assert!(changed);
        assert_eq!(fixed.size_percent, default_branding_size_percent());
    }

    #[test]
    fn settings_without_branding_still_load() {
        // A document saved before branding existed must load with no branding
        // rather than failing and blocking start-up.
        let json = r##"{
            "general": { "appName": "Selah", "defaultTranslationId": null, "theme": "dark" },
            "audio": { "inputDeviceId": null, "sampleRate": 0 },
            "speech": { "recognizer": "mock", "modelPath": null, "language": null,
                        "threads": 4, "vadEnabled": true, "speechSampleRate": 16000 },
            "presentation": { "displayIndex": null, "fullscreen": true,
                              "background": "#101010", "fontSize": 72,
                              "fontFamily": "Inter", "followLive": true }
        }"##;
        let s: AppSettings = serde_json::from_str(json).unwrap();
        assert!(s.presentation.branding.is_empty());
        assert_eq!(s.presentation.branding.position, BrandingPosition::Bottom);
    }
}
