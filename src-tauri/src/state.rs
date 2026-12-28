//! Centralized Rust application state.
//!
//! Managed once via `app.manage(AppState)`. No global mutable variables —
//! every Tauri command receives `State<'_, AppState>` and borrows what it
//! needs.

use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager};

use crate::audio::AudioManager;
use crate::bible::Database;
use crate::errors::AppError;
use crate::models::settings::AppSettings;
use crate::presentation::{DisplayManager, PresentationEngine};
use crate::speech::SpeechManager;
use crate::storage::AppPaths;

/// The application's shared services.
pub struct AppState {
    pub db: Mutex<Database>,
    pub audio: AudioManager,
    pub speech: SpeechManager,
    pub presentation: PresentationEngine,
    pub display: DisplayManager,
    /// Pages for phones, tablets and video programs.
    pub sharing: crate::sharing::Sharing,
    /// Pedals and pads that change slides.
    pub midi: crate::midi::Midi,
    /// Songs and plans shared with other computers.
    pub shared: crate::shared::SharedLibrary,
    pub settings: Mutex<AppSettings>,
    /// What the projector says it is playing, so the Media screen can show
    /// "playing" and offer start/stop without guessing.
    pub media_playback: Mutex<crate::events::MediaPlaybackState>,
    pub paths: AppPaths,
}

impl AppState {
    /// Builds all services during Tauri `setup`.
    pub fn init(app: &AppHandle) -> Result<Self, AppError> {
        let paths = AppPaths::init(app)?;
        Self::init_with_paths(app, paths)
    }

    /// Builds all services with already-resolved storage paths.
    ///
    /// `setup` resolves the paths first so logging can start before any service
    /// is constructed.
    pub fn init_with_paths(app: &AppHandle, paths: AppPaths) -> Result<Self, AppError> {
        let db = Database::open(&paths.db_path)?;

        // Install the public-domain translations that ship with Selah, so a
        // fresh install can show Scripture without a setup step. Already
        // installed translations are left alone, making this safe every start.
        let resource_dir = app.path().resource_dir().ok();
        if let Some(dir) = crate::bible::resolve_bundled_dir(resource_dir.as_deref()) {
            match db.with_conn(|conn| crate::bible::seed_bundled_translations(conn, &dir)) {
                Ok(0) => tracing::debug!("bundled Bible translations already installed"),
                Ok(added) => {
                    tracing::info!(added, "bundled Bible translations installed")
                }
                Err(err) => tracing::warn!(
                    error = %err,
                    "bundled Bible translations could not be installed"
                ),
            }
        } else {
            tracing::warn!("no bundled Bible folder found; import a translation manually");
        }

        // Restore persisted settings (or defaults).
        let mut settings = {
            let conn = db
                .inner
                .lock()
                .map_err(|_| AppError::Internal("database lock poisoned".into()))?;
            let repo = crate::bible::repository::SettingsRepository::new(&conn);
            repo.get_json::<AppSettings>(crate::models::settings::SETTINGS_KEY)?
                .unwrap_or_default()
        };

        // Repair projector settings that would produce an unusable screen — a
        // malformed colour, or a font too small to read from the back of a
        // room. These values are persisted by hand-edited or partially written
        // settings documents, so fix them once and carry on.
        let (presentation, presentation_repaired) = settings.presentation.sanitized();
        if presentation_repaired {
            tracing::warn!("presentation settings were out of range; defaults restored");
            settings.presentation = presentation;
        }

        // Media is served to the projector window from a folder the operator
        // chose at runtime. Re-open that folder now so saved media still works
        // after a restart, without re-picking it.
        if let Some(directory) = settings.media.directory.clone() {
            let path = std::path::PathBuf::from(&directory);
            match crate::media::grant_directory(app, &path) {
                Ok(()) => tracing::info!(directory = %directory, "media folder opened"),
                Err(err) => tracing::warn!(
                    error = %err,
                    "saved media folder could not be opened; it can be chosen again on the Media screen"
                ),
            }
        }

        // The logo and backgrounds have to be readable by the projector window
        // too, and they can live outside the media folder. Grant them on every
        // start so they survive a restart without being chosen again.
        for file in settings.presentation.files() {
            if let Err(err) = crate::media::grant_file(app, std::path::Path::new(file)) {
                tracing::warn!(error = %err, "a file used by the screen could not be opened");
            }
        }

        let audio = AudioManager::default();
        let model_dir = crate::speech::model::find(
            settings.speech.model_path.as_deref(),
            &paths.moonshine_models_dir,
            resource_dir.as_deref(),
        );
        let speech = SpeechManager::new(app.clone(), audio.buffer(), model_dir);

        let state = Self {
            db: Mutex::new(db),
            audio,
            speech,
            presentation: PresentationEngine::new(),
            display: DisplayManager::new(app.clone()),
            sharing: crate::sharing::Sharing::new(app.clone()),
            midi: crate::midi::Midi::new(app.clone()),
            shared: crate::shared::SharedLibrary::new(app.clone(), paths.db_path.clone()),
            settings: Mutex::new(settings),
            media_playback: Mutex::new(crate::events::MediaPlaybackState::default()),
            paths,
        };

        // Persist repairs so they are not rediscovered on every launch.
        if presentation_repaired {
            if let Err(err) = state.save_settings() {
                tracing::warn!(error = %err, "could not persist repaired settings");
            }
        }

        Ok(state)
    }

    /// Locks the database connection and runs `f` against it.
    pub fn with_conn<T>(
        &self,
        f: impl FnOnce(&rusqlite::Connection) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let db = self
            .db
            .lock()
            .map_err(|_| AppError::Internal("database lock poisoned".to_string()))?;
        db.with_conn(f)
    }

    /// Persists the current settings document.
    pub fn save_settings(&self) -> Result<(), AppError> {
        let settings = self.settings()?;
        self.with_conn(|conn| {
            crate::bible::repository::SettingsRepository::new(conn)
                .set_json(crate::models::settings::SETTINGS_KEY, &settings)
        })
    }

    /// Projects an item that is not part of the running plan.
    pub fn project(
        &self,
        item: crate::models::presentation::PresentationItem,
        app: &AppHandle,
    ) -> Result<(), AppError> {
        self.present(app, |state| state.show_aside(vec![item]))
            .map(|_| ())
    }

    /// Applies a change that puts something on the projector, opening the
    /// window first if it is not already up.
    ///
    /// The saved screen and "fill the whole screen" choices are used when the
    /// window has to be created, so words never land on the operator's own
    /// screen because Settings had not been opened since the last start.
    ///
    /// `change` returns whether anything moved; `false` leaves the projector
    /// alone. Callers must be `async` commands: creating a window from a
    /// synchronous one can deadlock on Windows.
    pub fn present(
        &self,
        app: &AppHandle,
        change: impl FnOnce(&mut crate::models::presentation::PresentationState) -> bool,
    ) -> Result<bool, AppError> {
        if !self.display.is_open() {
            let settings = self.settings()?.presentation;
            self.display.open(&settings)?;
        }

        let before = self.presentation.state();
        let moved = self.presentation.update(change)?;
        if !moved {
            return Ok(false);
        }

        // A new item means whatever was playing has gone: reset the playback
        // picture so the Media screen never shows "playing" for a video that is
        // no longer on the screen. The projector window reports the real state
        // as soon as it has loaded the file.
        let now = self.presentation.state();
        let current = now.current.as_ref().map(|item| item.id.clone());
        if current != before.current.map(|item| item.id) {
            if let Ok(mut playback) = self.media_playback.lock() {
                *playback = crate::events::MediaPlaybackState::for_item(current);
            }
        }
        if now.shown_at != before.shown_at {
            follow_countdown(app, now);
        }
        self.announce(app);
        Ok(true)
    }

    /// A copy of the saved settings.
    pub fn settings(&self) -> Result<AppSettings, AppError> {
        self.settings
            .lock()
            .map(|settings| settings.clone())
            .map_err(|_| AppError::Internal("settings lock poisoned".to_string()))
    }

    /// Tells every window what is on the projector now.
    pub fn announce(&self, app: &AppHandle) {
        self.sharing.changed();
        let state = self.presentation.state();
        let _ = app.emit(
            crate::events::PRESENTATION_CHANGED,
            crate::events::PresentationChangedEvent {
                item: state.current,
                mode: state.mode,
                projected: self.display.is_open(),
                shown_at: state.shown_at,
                message: state.message,
            },
        );
    }

    /// Follows an edit to the plan being run, or to a song inside it, so Next
    /// always means what the operator sees. What is on the screen stays.
    pub fn refresh_live_plan(&self, app: &AppHandle) -> Result<(), AppError> {
        let Some(plan_id) = self.presentation.state().plan_id else {
            return Ok(());
        };
        let slides = self.with_conn(|conn| {
            let plan = crate::bible::repository::PresentationRepository::new(conn).get(&plan_id)?;
            Ok(plan
                .map(|plan| crate::plan::slides(&crate::plan::entries(conn, &plan)))
                .unwrap_or_default())
        })?;
        self.presentation
            .update(|state| state.sync_plan(&plan_id, slides))?;
        self.announce(app);
        Ok(())
    }

    /// Pushes the saved projector settings at the live presentation window.
    ///
    /// Saving Settings has to change what the congregation actually sees —
    /// background colour, text size, typeface and screens — so this is the
    /// step that makes a Save real rather than just a database write:
    ///
    /// 1. screens that are on follow the choices made for them;
    /// 2. the windows are told the new look over `presentation://settings`.
    ///
    /// A screen that cannot be changed is logged and skipped; it must never
    /// block saving everything else.
    pub fn apply_presentation_settings(&self, app: &AppHandle) -> Result<(), AppError> {
        let presentation = self.settings()?.presentation;

        if self.display.is_open() {
            if let Err(err) = self.display.open(&presentation) {
                tracing::warn!(error = %err, "could not change the screens");
            }
        }

        self.sharing.changed();
        if let Err(err) = app.emit(crate::events::PRESENTATION_SETTINGS, &presentation) {
            tracing::warn!(error = %err, "could not tell the projector about the new settings");
        }
        Ok(())
    }
}

/// Moves on when the countdown on the screen runs out. One that already had
/// when it was shown stays, so Back does not bounce straight forward again.
fn follow_countdown(app: &AppHandle, shown: crate::models::presentation::PresentationState) {
    use crate::models::presentation::ScreenMode;
    let now = || chrono::Utc::now().timestamp_millis();
    let Some(end) = shown.moves_on_at().filter(|end| *end > now()) else {
        return;
    };
    let Some(id) = shown.current.map(|item| item.id) else {
        return;
    };
    let app = app.clone();
    std::thread::spawn(move || loop {
        // Short sleeps, so a computer that dozed off still gets it right.
        std::thread::sleep(std::time::Duration::from_millis(
            (end - now()).clamp(20, 500) as u64,
        ));
        let state = app.state::<AppState>();
        let live = state.presentation.state();
        if live.shown_at != shown.shown_at || !live.current.is_some_and(|item| item.id == id) {
            return;
        }
        if now() >= end && live.mode == ScreenMode::Normal {
            if let Err(err) = state.present(&app, |live| live.finish_countdown(&id)) {
                tracing::warn!(error = %err, "could not move on from the countdown");
            }
            return;
        }
    });
}
