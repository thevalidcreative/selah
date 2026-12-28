//! Bringing PowerPoint and PDF files into a plan.

use base64::Engine;
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use super::backup::chosen_path;
use crate::deck::{self, SlideWords};
use crate::errors::{AppError, CommandResult};
use crate::state::AppState;

/// A chosen file, ready for the operator window to finish.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChosenDeck {
    pub id: String,
    pub title: String,
    /// The pages to draw, or `None` when only the words could be read.
    pub pdf: Option<String>,
    pub words: Vec<SlideWords>,
}

/// The folder of one imported deck. Ids come from the window, so only a real
/// id is ever turned into a path.
fn deck_folder(state: &AppState, id: &str) -> Result<PathBuf, AppError> {
    let id = uuid::Uuid::parse_str(id)
        .map_err(|_| AppError::Presentation("that import no longer exists".to_string()))?;
    Ok(state.paths.media_dir.join("slides").join(id.to_string()))
}

fn not_kept(err: std::io::Error) -> AppError {
    AppError::Presentation(format!(
        "the slides could not be kept on this computer: {err}"
    ))
}

/// Asks for a PowerPoint or PDF file. `None` means the operator cancelled.
#[tauri::command]
pub async fn choose_deck(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<Option<ChosenDeck>> {
    let file = app
        .dialog()
        .file()
        .set_title("Choose a PowerPoint or PDF")
        .add_filter("Slides", deck::EXTENSIONS)
        .blocking_pick_file();
    let Some(file) = chosen_path(file)? else {
        return Ok(None);
    };
    let title = file
        .file_stem()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "Slides".to_string());
    let is = |extension: &str| {
        file.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(extension))
    };

    let id = uuid::Uuid::new_v4().to_string();
    let folder = deck_folder(&state, &id)?;
    std::fs::create_dir_all(&folder).map_err(not_kept)?;

    let pdf = if is("pdf") {
        Some(file.clone())
    } else {
        deck::to_pdf(&file, &folder)
    };
    let mut words = Vec::new();
    if let Some(pdf) = &pdf {
        crate::media::grant_file(&app, pdf)?;
    } else {
        let _ = std::fs::remove_dir_all(&folder);
        if !is("pptx") {
            return Err(AppError::Presentation(
                "this computer has no program that can open that file; save it as a PDF and \
                 choose that instead"
                    .to_string(),
            ));
        }
        words = deck::read_words(&file)?;
        if words.is_empty() {
            return Err(AppError::Presentation(
                "there are no words in that file; save it as a PDF to bring in its pictures"
                    .to_string(),
            ));
        }
    }
    Ok(Some(ChosenDeck {
        id,
        title,
        pdf: pdf.map(|path| path.to_string_lossy().to_string()),
        words,
    }))
}

/// Keeps the picture of one page and returns where it is.
#[tauri::command]
pub async fn save_deck_page(
    id: String,
    page: u32,
    image: String,
    state: State<'_, AppState>,
) -> CommandResult<String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(image)
        .map_err(|_| AppError::Presentation(format!("page {page} could not be drawn")))?;
    let file = deck_folder(&state, &id)?.join(format!("{page:03}.jpg"));
    std::fs::write(&file, bytes).map_err(not_kept)?;
    Ok(file.to_string_lossy().to_string())
}

/// Tidies up after an import. `keep` is false when it did not work out.
#[tauri::command]
pub async fn finish_deck(id: String, keep: bool, state: State<'_, AppState>) -> CommandResult<()> {
    let folder = deck_folder(&state, &id)?;
    let _ = if keep {
        std::fs::remove_file(folder.join("source.pdf"))
    } else {
        std::fs::remove_dir_all(&folder)
    };
    Ok(())
}
