//! Song commands: library management and section-by-section projection.

use serde::Deserialize;
use tauri::{AppHandle, State};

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
    let start = request.section.unwrap_or(1).clamp(1, slides.len()) - 1;
    let rest = slides.split_off(start);
    state.present(&app, |live| live.show_aside(rest))?;
    Ok(state.presentation.state())
}
