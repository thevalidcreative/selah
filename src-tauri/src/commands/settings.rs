//! Settings commands: read/write persisted settings and setup state.

use serde::{Deserialize, Serialize};
use tauri::{Manager, State};

use crate::errors::CommandResult;
use crate::models::settings::{AppSettings, SETUP_COMPLETE_KEY};
use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupState {
    pub completed: bool,
    pub has_translations: bool,
    pub has_model: bool,
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> CommandResult<AppSettings> {
    state
        .settings
        .lock()
        .map(|s| s.clone())
        .map_err(|_| crate::errors::AppError::Internal("settings lock poisoned".to_string()))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsRequest {
    pub settings: AppSettings,
}

/// Whether Selah's pages can be opened, and where.
#[tauri::command]
pub fn get_sharing(state: State<'_, AppState>) -> crate::sharing::SharingState {
    state.sharing.state()
}

/// Starts hearing MIDI devices before the choice is saved, to teach buttons.
#[tauri::command]
pub fn open_midi(state: State<'_, AppState>) {
    state.midi.open();
}

/// Async because it may open and close windows.
#[tauri::command]
pub async fn update_settings(
    request: UpdateSettingsRequest,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<AppSettings> {
    // Repair anything that would present badly (a truncated colour, an
    // unreadable text size) before it is stored, so the projector can never be
    // put into a state the operator cannot see their way out of.
    let (presentation, repaired) = request.settings.presentation.sanitized();
    if repaired {
        tracing::warn!("presentation settings were out of range; safe values used");
    }

    let next = AppSettings {
        presentation,
        sharing: request.settings.sharing.clone().sanitized(),
        ..request.settings.clone()
    };

    // The logo and backgrounds are files like any other: the projector window
    // may only read them once they have been granted, exactly like the media
    // folder. One that is gone must not block saving everything else.
    for file in next.presentation.files() {
        if let Err(err) = crate::media::grant_file(&app, std::path::Path::new(file)) {
            tracing::warn!(error = %err, "a file used by the screen could not be opened");
        }
    }

    // A different voice model takes over from the next utterance on.
    let model_dir = crate::speech::model::find(
        next.speech.model_path.as_deref(),
        &state.paths.moonshine_models_dir,
        app.path().resource_dir().ok().as_deref(),
    );
    state.speech.use_model(model_dir)?;

    {
        let mut settings = state
            .settings
            .lock()
            .map_err(|_| crate::errors::AppError::Internal("settings lock poisoned".to_string()))?;
        *settings = next.clone();
    }
    state.save_settings()?;

    // Make the save visible: change the screens that are on, tell their windows
    // about the new look, and open or close the pages for other devices.
    state.apply_presentation_settings(&app)?;
    state.sharing.apply(&next.sharing);
    state.midi.apply(&next.midi);
    state.shared.apply(&next.library);
    // Another second Bible changes the slides that are still to come.
    state.refresh_live_plan(&app)?;

    Ok(next)
}

#[tauri::command]
pub fn get_setup_state(state: State<'_, AppState>) -> CommandResult<SetupState> {
    let completed = state.with_conn(|conn| {
        Ok(crate::bible::repository::SettingsRepository::new(conn)
            .get(SETUP_COMPLETE_KEY)?
            .as_deref()
            == Some("1"))
    })?;

    let has_translations = state.with_conn(|conn| {
        Ok(!crate::bible::repository::BibleRepository::new(conn)
            .list_translations()?
            .is_empty())
    })?;

    let has_model = state.speech.state().model_found;

    Ok(SetupState {
        completed,
        has_translations,
        has_model,
    })
}

#[tauri::command]
pub fn complete_setup(state: State<'_, AppState>) -> CommandResult<()> {
    state.with_conn(|conn| {
        crate::bible::repository::SettingsRepository::new(conn).set(SETUP_COMPLETE_KEY, "1")
    })
}
