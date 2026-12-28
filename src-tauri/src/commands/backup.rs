//! Backup and restore commands.

use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::backup;
use crate::errors::{AppError, CommandResult};
use crate::state::AppState;

pub(super) fn chosen_path(
    file: Option<tauri_plugin_dialog::FilePath>,
) -> Result<Option<std::path::PathBuf>, AppError> {
    file.map(|file| {
        file.into_path()
            .map_err(|e| AppError::InvalidConfiguration(format!("that place cannot be used: {e}")))
    })
    .transpose()
}

/// Asks where to save, then writes a backup. `None` means the operator
/// cancelled.
#[tauri::command]
pub async fn backup_library(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<Option<String>> {
    let name = format!(
        "Selah backup {}.{}",
        chrono::Local::now().format("%Y-%m-%d"),
        backup::EXTENSION
    );
    let file = app
        .dialog()
        .file()
        .set_title("Save a backup")
        .set_file_name(name)
        .add_filter("Selah backup", &[backup::EXTENSION])
        .blocking_save_file();
    let Some(path) = chosen_path(file)? else {
        return Ok(None);
    };
    state.with_conn(|conn| backup::create(conn, &path))?;
    tracing::info!(path = %path.display(), "library backed up");
    Ok(Some(path.display().to_string()))
}

/// How sharing songs and plans with other computers is going.
#[tauri::command]
pub fn get_shared_library(state: State<'_, AppState>) -> crate::shared::SharedState {
    state.shared.state()
}

/// Asks for a folder. `None` means the operator cancelled.
#[tauri::command]
pub async fn choose_shared_folder(app: AppHandle) -> CommandResult<Option<String>> {
    let folder = app
        .dialog()
        .file()
        .set_title("Choose a folder every computer can see")
        .blocking_pick_folder();
    Ok(chosen_path(folder)?.map(|path| path.display().to_string()))
}

/// Asks for a backup and checks it, without changing anything yet.
#[tauri::command]
pub async fn choose_backup(app: AppHandle) -> CommandResult<Option<String>> {
    let file = app
        .dialog()
        .file()
        .set_title("Choose a backup")
        .add_filter("Selah backup", &[backup::EXTENSION])
        .blocking_pick_file();
    let Some(path) = chosen_path(file)? else {
        return Ok(None);
    };
    backup::check(&path)?;
    Ok(Some(path.display().to_string()))
}

/// Replaces the library with a backup and restarts Selah, so every screen and
/// setting is read again from the restored library.
#[tauri::command]
pub async fn restore_library(
    path: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    {
        let db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("database lock poisoned".to_string()))?;
        let mut conn = db
            .inner
            .lock()
            .map_err(|_| AppError::Internal("database lock poisoned".to_string()))?;
        let safety = backup::restore(
            &mut conn,
            std::path::Path::new(&path),
            &state.paths.data_dir.join("backups"),
        )?;
        tracing::info!(from = %path, safety = %safety.display(), "library restored");
    }
    app.restart();
}
