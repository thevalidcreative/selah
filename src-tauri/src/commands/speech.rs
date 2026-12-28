//! Speech commands: pipeline status and listening lifecycle.

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::errors::{AppError, CommandResult};
use crate::speech::SpeechManagerState;
use crate::state::AppState;

#[tauri::command]
pub fn get_speech_state(state: State<'_, AppState>) -> CommandResult<SpeechManagerState> {
    Ok(state.speech.state())
}

/// Starts microphone capture AND the recognition worker.
#[tauri::command]
pub async fn start_listening(state: State<'_, AppState>) -> CommandResult<SpeechManagerState> {
    let device_id = state
        .settings
        .lock()
        .map(|s| s.audio.input_device_id.clone())
        .unwrap_or(None);
    let capture = state.audio.start(device_id.as_deref())?;
    if let Err(err) = state.speech.start(capture.sample_rate.unwrap_or(48_000)) {
        // Do not leave the microphone open when nobody is listening to it.
        state.audio.stop();
        return Err(err);
    }
    Ok(state.speech.state())
}

/// Stops the recognition worker and microphone capture.
#[tauri::command]
pub async fn stop_listening(state: State<'_, AppState>) -> CommandResult<SpeechManagerState> {
    state.speech.stop();
    state.audio.stop();
    Ok(state.speech.state())
}

/// Asks where to save what was said, then writes it as plain text. `None`
/// means the operator cancelled.
#[tauri::command]
pub async fn save_sermon_notes(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<Option<String>> {
    let Some(text) = state.speech.notes().write_up() else {
        return Err(AppError::InvalidConfiguration(
            "nothing has been written down yet".to_string(),
        ));
    };
    let name = format!("Sermon {}.txt", chrono::Local::now().format("%Y-%m-%d"));
    let file = app
        .dialog()
        .file()
        .set_title("Save what was said")
        .set_file_name(name)
        .add_filter("Text", &["txt"])
        .blocking_save_file();
    let Some(path) = super::backup::chosen_path(file)? else {
        return Ok(None);
    };
    std::fs::write(&path, text)
        .map_err(|e| AppError::Internal(format!("the notes could not be saved: {e}")))?;
    Ok(Some(path.display().to_string()))
}

/// Starts microphone capture only (no transcription). Useful for VAD or
/// level monitoring in the UI.
#[tauri::command]
pub fn start_audio_pipeline(
    state: State<'_, AppState>,
) -> CommandResult<crate::audio::AudioCaptureState> {
    let device_id = state
        .settings
        .lock()
        .map(|s| s.audio.input_device_id.clone())
        .unwrap_or(None);
    state.audio.start(device_id.as_deref())
}

/// Stops microphone capture.
#[tauri::command]
pub fn stop_audio_pipeline(state: State<'_, AppState>) -> CommandResult<()> {
    state.audio.stop();
    Ok(())
}
