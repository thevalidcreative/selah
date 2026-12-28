//! Song commands: library management and section-by-section projection.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use super::backup::chosen_path;
use crate::errors::CommandResult;
use crate::models::presentation::PresentationState;
use crate::songs::{Song, SongInput, SongRepository};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSongRequest {
    /// Absent when creating, present when replacing an existing song.
    #[serde(default)]
    pub id: Option<String>,
    pub song: SongInput,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSongRequest {
    pub song_id: String,
    /// 1-based section to start from. The remaining sections wait in the
    /// queue, so the operator can walk the song with Next/Back.
    #[serde(default)]
    pub section: Option<usize>,
}

#[tauri::command]
pub fn list_songs(state: State<'_, AppState>) -> CommandResult<Vec<Song>> {
    state.with_conn(|conn| SongRepository::new(conn).list())
}

#[tauri::command]
pub fn get_song(id: String, state: State<'_, AppState>) -> CommandResult<Option<Song>> {
    state.with_conn(|conn| SongRepository::new(conn).get(&id))
}

/// Creates a song, or replaces one when `id` is supplied.
#[tauri::command]
pub fn save_song(
    request: SaveSongRequest,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<Song> {
    let input = request.song.normalized()?;
    let song = state.with_conn(|conn| {
        let repo = SongRepository::new(conn);
        match request.id.as_deref() {
            Some(id) => repo.update(id, &input),
            None => repo.create(&input),
        }
    })?;
    state.refresh_live_plan(&app)?;
    Ok(song)
}

#[tauri::command]
pub fn delete_song(id: String, app: AppHandle, state: State<'_, AppState>) -> CommandResult<()> {
    state.with_conn(|conn| SongRepository::new(conn).delete(&id))?;
    state.refresh_live_plan(&app)
}

/// What came of importing songs.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SongImport {
    pub added: Vec<String>,
    /// Songs left alone because the library already has them.
    pub already_there: Vec<String>,
    /// Files that could not be read, each with the reason.
    pub failed: Vec<String>,
}

/// Asks for song files and adds them. `None` means the operator cancelled.
#[tauri::command]
pub async fn import_songs(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<Option<SongImport>> {
    let files = app
        .dialog()
        .file()
        .set_title("Choose songs to bring in")
        // OpenSong files have no extension, so every file has to be choosable.
        .add_filter("Every file", &["*"])
        .add_filter(
            "Song files",
            &[
                "txt", "usr", "xml", "cho", "crd", "chopro", "chordpro", "pro",
            ],
        )
        .blocking_pick_files();
    let Some(files) = files else {
        return Ok(None);
    };

    let mut result = SongImport::default();
    for file in files {
        let Some(path) = chosen_path(Some(file))? else {
            continue;
        };
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let song = std::fs::read(&path)
            .map_err(|_| "it could not be opened".to_string())
            .and_then(|bytes| crate::songs::import::parse(&name, &bytes));
        match song {
            Ok(song) => {
                let title = song.title.clone();
                if state.with_conn(|conn| SongRepository::new(conn).add_new(&song))? {
                    result.added.push(title);
                } else {
                    result.already_there.push(title);
                }
            }
            Err(reason) => result.failed.push(format!("{name}: {reason}")),
        }
    }
    Ok(Some(result))
}

/// Shows a song on the projector, starting at `section`.
///
/// Each section becomes its own projectable item, which is what lets a song be
/// presented verse by verse the same way Scripture is.
#[tauri::command]
pub async fn project_song(
    request: ProjectSongRequest,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<PresentationState> {
    let mut slides =
        state.with_conn(|conn| crate::plan::song_slides(conn, &request.song_id, "This song"))?;
    // The section chosen in the editor, wherever the song first sings it.
    let start = match request.section {
        Some(section) => state.with_conn(|conn| {
            let song = SongRepository::new(conn).get(&request.song_id)?;
            Ok(song
                .and_then(|song| {
                    let wanted = &song.sections.get(section.checked_sub(1)?)?.id;
                    song.sung().iter().position(|sung| &sung.id == wanted)
                })
                .unwrap_or(0))
        })?,
        None => 0,
    };
    let rest = slides.split_off(start);
    state.present(&app, |live| live.show_aside(rest))?;
    Ok(state.presentation.state())
}
