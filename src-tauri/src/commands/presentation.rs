//! Presentation commands: projection, display window, saved presentations.

use serde::Deserialize;
use tauri::{AppHandle, State};

use crate::errors::{AppError, CommandResult};
use crate::models::presentation::PresentationItem;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectTextRequest {
    pub title: String,
    pub text: String,
    pub display: Option<usize>,
    pub fullscreen: Option<bool>,
}

#[tauri::command]
pub fn get_presentation_state(
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::PresentationState> {
    Ok(state.presentation.state())
}

/// Whether the congregation's screen is up.
#[tauri::command]
pub fn is_presentation_open(state: State<'_, AppState>) -> bool {
    state.display.is_open()
}

/// Projects plain text (announcements, custom text).
#[tauri::command]
pub async fn project_text(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ProjectTextRequest,
) -> CommandResult<crate::models::presentation::PresentationState> {
    if let Some(display) = request.display {
        state.display.set_target(display)?;
    }
    // An explicit fullscreen choice wins; otherwise the saved setting does.
    if let Some(fullscreen) = request.fullscreen {
        if state.display.is_open() {
            state.display.set_fullscreen(fullscreen)?;
        }
    }
    let item = PresentationItem::plain_text(&request.title, &request.text);
    state.project(item, &app)?;
    Ok(state.presentation.state())
}

/// A passage to project, with optional per-passage text sizes.
///
/// The Bible screen sends sizes when the operator nudged them there; `None`
/// means "use the saved projector defaults", which is what every other caller
/// (Live, saved presentations) wants.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPassageRequest {
    pub passage: crate::bible::models::Passage,
    #[serde(default)]
    pub heading_size: Option<u32>,
    #[serde(default)]
    pub text_size: Option<u32>,
}

/// Projects a resolved passage.
#[tauri::command]
pub async fn project_passage(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ProjectPassageRequest,
) -> CommandResult<crate::models::presentation::PresentationState> {
    let passage = request.passage;
    let item = PresentationItem::scripture_sized(
        &passage.reference,
        &passage.translation_id,
        passage.text.clone(),
        clamped_size(request.heading_size),
        clamped_size(request.text_size),
    );
    state.project(item, &app)?;
    Ok(state.presentation.state())
}

/// Keeps a size the operator typed inside the range the projector can draw.
///
/// The same bounds the Settings screen uses, so a stray `0` cannot make the
/// verse invisible.
fn clamped_size(size: Option<u32>) -> Option<u32> {
    size.map(|value| value.clamp(MIN_ITEM_FONT_SIZE, MAX_ITEM_FONT_SIZE))
}

/// Smallest per-item text size the projector will draw.
const MIN_ITEM_FONT_SIZE: u32 = 16;
/// Largest per-item text size the projector will draw.
const MAX_ITEM_FONT_SIZE: u32 = 400;

#[tauri::command]
pub fn clear_presentation(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::PresentationState> {
    state.presentation.update(|live| live.clear())?;
    state.announce(&app);
    Ok(state.presentation.state())
}

#[tauri::command]
pub async fn open_presentation_window(
    app: AppHandle,
    state: State<'_, AppState>,
    display: Option<usize>,
    fullscreen: Option<bool>,
) -> CommandResult<crate::presentation::DisplayInfo> {
    // Saved settings decide the screen and the fullscreen state; an explicit
    // argument from the caller (Settings' "Show the screen" button) wins.
    let saved = state
        .settings
        .lock()
        .map(|s| s.presentation.clone())
        .unwrap_or_default();
    let target = display.or(saved.display_index);
    if let Some(index) = target {
        state.display.set_target(index)?;
    }
    let fullscreen = fullscreen.unwrap_or(saved.fullscreen);

    let opened = state.display.open(&app, fullscreen)?;

    // Tell the freshly opened window how projected content should look, so it
    // does not paint one frame of black-on-white defaults first.
    state.apply_presentation_settings(&app)?;
    Ok(opened)
}

#[tauri::command]
pub fn close_presentation_window(state: State<'_, AppState>) -> CommandResult<()> {
    state.display.close()
}

#[tauri::command]
pub fn set_presentation_display(
    state: State<'_, AppState>,
    display: usize,
) -> CommandResult<crate::presentation::DisplayInfo> {
    state.display.set_target(display)?;
    let displays = state.display.list_displays()?;
    displays
        .into_iter()
        .find(|d| d.index == display)
        .ok_or_else(|| AppError::DisplayNotFound(format!("no display with index {display}")))
}

#[tauri::command]
pub fn set_fullscreen(state: State<'_, AppState>, fullscreen: bool) -> CommandResult<()> {
    state.display.set_fullscreen(fullscreen)
}

#[tauri::command]
pub fn list_displays(
    state: State<'_, AppState>,
) -> CommandResult<Vec<crate::presentation::DisplayInfo>> {
    state.display.list_displays()
}

// ---------------------------------------------------------------
// Saved presentations
// ---------------------------------------------------------------

#[tauri::command]
pub fn list_presentations(
    state: State<'_, AppState>,
) -> CommandResult<Vec<crate::models::presentation::Presentation>> {
    state.with_conn(|conn| crate::bible::repository::PresentationRepository::new(conn).list())
}

#[tauri::command]
pub fn get_presentation(
    id: String,
    state: State<'_, AppState>,
) -> CommandResult<Option<crate::models::presentation::Presentation>> {
    state.with_conn(|conn| crate::bible::repository::PresentationRepository::new(conn).get(&id))
}

#[tauri::command]
pub fn create_presentation(
    name: String,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::Presentation> {
    state
        .with_conn(|conn| crate::bible::repository::PresentationRepository::new(conn).create(&name))
}

#[tauri::command]
pub fn delete_presentation(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    state.with_conn(|conn| {
        crate::bible::repository::PresentationRepository::new(conn).delete(&id)
    })?;
    state.refresh_live_plan(&app)
}

#[tauri::command]
pub fn rename_presentation(
    id: String,
    name: String,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::InvalidConfiguration(
            "a plan needs a name".to_string(),
        ));
    }
    state.with_conn(|conn| {
        crate::bible::repository::PresentationRepository::new(conn).rename(&id, name)
    })
}

/// Copies a plan, so last week's service can be the start of this week's.
#[tauri::command]
pub fn duplicate_presentation(
    id: String,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::Presentation> {
    state.with_conn(|conn| {
        crate::bible::repository::PresentationRepository::new(conn).duplicate(&id)
    })
}

/// Puts the items of a plan in the given order.
#[tauri::command]
pub fn reorder_presentation_items(
    presentation_id: String,
    item_ids: Vec<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    state.with_conn(|conn| {
        crate::bible::repository::PresentationRepository::new(conn)
            .reorder(&presentation_id, &item_ids)
    })?;
    state.refresh_live_plan(&app)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddItemRequest {
    pub presentation_id: String,
    pub r#type: String,
    pub payload: String,
}

/// Refuses content that could not be shown, so it is not discovered missing in
/// the middle of a service.
fn check_payload(payload: &str) -> Result<(), AppError> {
    if serde_json::from_str::<crate::plan::PlanReference>(payload).is_ok() {
        return Ok(());
    }
    serde_json::from_str::<crate::models::presentation::ContentPayload>(payload)
        .map_err(|e| AppError::InvalidConfiguration(format!("this item could not be read: {e}")))?
        .check()
}

#[tauri::command]
pub fn add_presentation_item(
    request: AddItemRequest,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    check_payload(&request.payload)?;
    state.with_conn(|conn| {
        crate::bible::repository::PresentationRepository::new(conn).add_item(
            &request.presentation_id,
            &crate::models::presentation::PresentationItemRecord {
                id: uuid::Uuid::new_v4().to_string(),
                presentation_id: request.presentation_id.clone(),
                type_name: request.r#type.clone(),
                position: 0, // ignored; repository appends at the end
                payload: request.payload.clone(),
                theme_id: None,
            },
        )
    })?;
    state.refresh_live_plan(&app)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateItemRequest {
    pub presentation_id: String,
    pub item_id: String,
    /// Kept as the stored `type` (`text`, `scripture`, `announcement`), because
    /// the projector styles items differently by kind.
    pub r#type: String,
    pub payload: String,
}

/// Replaces the content of an item already saved in a presentation.
///
/// This is what makes the Edit button possible: the row keeps its place in the
/// list, only its content changes.
#[tauri::command]
pub fn update_presentation_item(
    request: UpdateItemRequest,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    check_payload(&request.payload)?;

    state.with_conn(|conn| {
        crate::bible::repository::PresentationRepository::new(conn).update_item(
            &request.presentation_id,
            &request.item_id,
            &request.r#type,
            &request.payload,
        )
    })?;
    state.refresh_live_plan(&app)
}

#[tauri::command]
pub fn remove_presentation_item(
    presentation_id: String,
    item_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    state.with_conn(|conn| {
        crate::bible::repository::PresentationRepository::new(conn)
            .remove_item(&presentation_id, &item_id)
    })?;
    state.refresh_live_plan(&app)
}

// ---------------------------------------------------------
// Showing saved content
// ---------------------------------------------------------

/// A service plan opened out into slides, ready to draw.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub id: String,
    pub name: String,
    pub entries: Vec<crate::plan::PlanEntry>,
}

fn load_plan(state: &AppState, id: &str) -> Result<Plan, AppError> {
    state.with_conn(|conn| {
        let plan = crate::bible::repository::PresentationRepository::new(conn)
            .get(id)?
            .ok_or_else(|| AppError::Presentation("this plan no longer exists".to_string()))?;
        Ok(Plan {
            entries: crate::plan::entries(conn, &plan),
            id: plan.id,
            name: plan.name,
        })
    })
}

/// Lets both windows read the media files among `slides`.
fn open_media(app: &AppHandle, slides: &[PresentationItem]) {
    for slide in slides {
        for path in slide.payload.media_paths() {
            if let Err(err) = crate::media::grant_file(app, std::path::Path::new(path)) {
                tracing::warn!(error = %err, "a media file in the plan could not be opened");
            }
        }
    }
}

#[tauri::command]
pub fn get_plan(id: String, app: AppHandle, state: State<'_, AppState>) -> CommandResult<Plan> {
    let plan = load_plan(&state, &id)?;
    open_media(&app, &crate::plan::slides(&plan.entries));
    Ok(plan)
}

/// Shows one slide of a plan, or its first slide when none is named. Next and
/// Back then walk the rest of the plan.
#[tauri::command]
pub async fn show_plan_slide(
    plan_id: String,
    slide_id: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::PresentationState> {
    let slides = crate::plan::slides(&load_plan(&state, &plan_id)?.entries);
    if slides.is_empty() {
        return Err(AppError::Presentation(
            "this plan is empty — add something to it first".to_string(),
        ));
    }
    let index = match slide_id {
        Some(id) => slides
            .iter()
            .position(|slide| slide.id == id)
            .ok_or_else(|| AppError::Presentation("that slide cannot be shown".to_string()))?,
        None => 0,
    };
    open_media(&app, &slides);
    state.present(&app, |live| live.start_plan(&plan_id, slides, index))?;
    Ok(state.presentation.state())
}

/// Shows something straight away without adding it to the plan.
#[tauri::command]
pub async fn show_payload(
    r#type: String,
    payload: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::PresentationState> {
    let record = crate::models::presentation::PresentationItemRecord {
        id: uuid::Uuid::new_v4().to_string(),
        presentation_id: String::new(),
        type_name: r#type,
        position: 0,
        payload,
        theme_id: None,
    };
    let slides = state.with_conn(|conn| crate::plan::expand(conn, &record))?;
    open_media(&app, &slides);
    state.present(&app, |live| live.show_aside(slides))?;
    Ok(state.presentation.state())
}

/// Hides or brings back what is on the projector without losing the place.
#[tauri::command]
pub async fn set_screen_mode(
    mode: crate::models::presentation::ScreenMode,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::PresentationState> {
    state.present(&app, |live| {
        live.mode = mode;
        true
    })?;
    Ok(state.presentation.state())
}

/// Lays a line over the screen, or takes it away when `text` is empty.
#[tauri::command]
pub async fn set_screen_message(
    text: String,
    seconds: Option<u32>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::PresentationState> {
    let text = text.trim().to_string();
    if text.is_empty() {
        // Taking a message away is no reason to turn the screen on.
        state.presentation.update(|live| live.message = None)?;
        state.announce(&app);
    } else {
        let message = crate::models::presentation::ScreenMessage {
            text,
            until_ms: seconds.map(|s| chrono::Utc::now().timestamp_millis() + i64::from(s) * 1000),
        };
        state.present(&app, |live| {
            live.message = Some(message);
            true
        })?;
    }
    Ok(state.presentation.state())
}

/// Sent by the projector when a countdown reaches zero.
#[tauri::command]
pub async fn finish_countdown(
    item_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    state.present(&app, |live| live.finish_countdown(&item_id))?;
    Ok(())
}

/// Chooses how one item of a plan looks; no theme follows Settings.
#[tauri::command]
pub fn set_presentation_item_theme(
    presentation_id: String,
    item_id: String,
    theme_id: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    state.with_conn(|conn| {
        crate::bible::repository::PresentationRepository::new(conn).set_item_theme(
            &presentation_id,
            &item_id,
            theme_id.as_deref(),
        )
    })?;
    state.refresh_live_plan(&app)
}

/// Finds songs, Bible passages and media from one box.
#[tauri::command]
pub fn quick_search(
    query: String,
    state: State<'_, AppState>,
) -> CommandResult<Vec<crate::plan::search::QuickResult>> {
    let translation = state
        .settings
        .lock()
        .ok()
        .and_then(|s| s.general.default_translation_id.clone());
    state.with_conn(|conn| crate::plan::search::quick_search(conn, &query, translation.as_deref()))
}

/// Moves to the next slide.
#[tauri::command]
pub async fn show_next_item(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::PresentationState> {
    state.present(&app, |live| live.show_next())?;
    Ok(state.presentation.state())
}

/// Returns to the previous slide.
#[tauri::command]
pub async fn show_previous_item(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<crate::models::presentation::PresentationState> {
    state.present(&app, |live| live.show_previous())?;
    Ok(state.presentation.state())
}
