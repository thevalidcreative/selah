//! Sharing songs and plans with other computers through a folder they can all
//! see: a network drive, or one kept in step by Dropbox, OneDrive and the like.
//!
//! Every song and plan is a small file there. Now and then each computer
//! compares the files with its own library and brings the two together. Nothing
//! is ever lost: when the same song was changed in two places, both versions
//! are kept, and a file that has gone missing is written again, because a
//! folder that is still being downloaded looks just like one.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::errors::AppError;
use crate::events::LIBRARY_CHANGED;
use crate::models::settings::LibrarySettings;
use crate::songs::{SongInput, SongRepository};
use crate::state::AppState;

/// How often the folder is compared with the library.
const LOOK_AGAIN: Duration = Duration::from_secs(15);
/// The way files are written. A newer one is left alone.
const FORMAT: u32 = 1;
/// Remembered in place of what an item looked like once it is deleted.
const DELETED: &str = "deleted";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Song,
    Plan,
}

impl Kind {
    /// The name in the database and of the folder.
    fn name(self) -> &'static str {
        match self {
            Self::Song => "songs",
            Self::Plan => "plans",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlanItem {
    id: String,
    #[serde(rename = "type")]
    type_name: String,
    payload: String,
    #[serde(default)]
    theme_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Content {
    Song(SongInput),
    Plan { name: String, items: Vec<PlanItem> },
}

/// One file in the folder.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Shared {
    format: u32,
    updated_at: String,
    /// Absent once it was deleted.
    content: Option<Content>,
}

/// A song or plan on one of the two sides.
#[derive(Debug, Clone)]
struct Version {
    updated_at: String,
    content: Content,
    mark: String,
}

impl Version {
    fn new(updated_at: String, content: Content) -> Self {
        let mark = mark(&content);
        Self {
            updated_at,
            content,
            mark,
        }
    }
}

/// A short fingerprint (FNV-1a), the same on every computer.
fn mark(content: &Content) -> String {
    let text = serde_json::to_string(content).unwrap_or_default();
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

#[derive(Debug, Clone)]
enum InFolder {
    Missing,
    /// Half written, half downloaded or from a newer Selah: left alone.
    Unreadable,
    Deleted,
    There(Version),
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Nothing,
    /// Both are the same already.
    Agree,
    Take,
    Give,
    DeleteHere,
    DeleteThere,
    /// Changed in both places. The newer one wins, the other stays as a copy.
    KeepBoth,
}

fn next_step(here: Option<&Version>, there: &InFolder, agreed: Option<&str>) -> Step {
    match (here, there) {
        (_, InFolder::Unreadable) => Step::Nothing,
        (None, InFolder::Missing | InFolder::Deleted) => Step::Nothing,
        (None, InFolder::There(there)) if agreed == Some(&there.mark) => Step::DeleteThere,
        (None, InFolder::There(_)) => Step::Take,
        (Some(_), InFolder::Missing) => Step::Give,
        (Some(here), InFolder::Deleted) if agreed == Some(&here.mark) => Step::DeleteHere,
        // An edit counts for more than a deletion somewhere else.
        (Some(_), InFolder::Deleted) => Step::Give,
        (Some(here), InFolder::There(there)) => {
            if here.mark == there.mark {
                Step::Agree
            } else if agreed == Some(&here.mark) {
                Step::Take
            } else if agreed == Some(&there.mark) {
                Step::Give
            } else {
                Step::KeepBoth
            }
        }
    }
}

/// Files already read, so a large library is not read over the network again
/// and again.
type Known = HashMap<PathBuf, (SystemTime, u64, InFolder)>;

/// Brings the library and the folder together. Returns whether anything in the
/// library changed.
fn bring_together(conn: &Connection, folder: &Path, known: &mut Known) -> Result<bool, AppError> {
    if !folder.is_dir() {
        return Err(AppError::InvalidConfiguration(
            "the shared folder cannot be reached right now".to_string(),
        ));
    }
    let mut changed = false;
    for kind in [Kind::Song, Kind::Plan] {
        let place = folder.join(kind.name());
        std::fs::create_dir_all(&place).map_err(|err| failed("could not be written to", &err))?;
        let mut there = read_folder(&place, known)?;
        let here = read_library(conn, kind)?;
        let agreed = read_agreed(conn, kind)?;

        let ids: BTreeSet<&String> = here.keys().chain(there.keys()).collect();
        let ids: Vec<String> = ids.into_iter().cloned().collect();
        for id in ids {
            let file = place.join(format!("{id}.json"));
            let mine = here.get(&id);
            let theirs = there.remove(&id).unwrap_or(InFolder::Missing);
            let step = next_step(mine, &theirs, agreed.get(&id).map(String::as_str));
            match (step, mine, theirs) {
                (Step::Agree, Some(mine), _) => {
                    if agreed.get(&id) != Some(&mine.mark) {
                        agree(conn, kind, &id, &mine.mark)?;
                    }
                }
                (Step::Give, Some(mine), _) => {
                    write_file(&file, Some(mine))?;
                    agree(conn, kind, &id, &mine.mark)?;
                }
                (Step::Take, _, InFolder::There(theirs)) => {
                    write_library(conn, &id, &theirs)?;
                    agree(conn, kind, &id, &theirs.mark)?;
                    changed = true;
                }
                (Step::DeleteThere, _, _) => {
                    write_file(&file, None)?;
                    agree(conn, kind, &id, DELETED)?;
                }
                (Step::DeleteHere, _, _) => {
                    match kind {
                        Kind::Song => SongRepository::new(conn).delete(&id)?,
                        Kind::Plan => {
                            crate::bible::repository::PresentationRepository::new(conn)
                                .delete(&id)?;
                        }
                    }
                    agree(conn, kind, &id, DELETED)?;
                    changed = true;
                }
                (Step::KeepBoth, Some(mine), InFolder::There(theirs)) => {
                    let mine_wins = later(&mine.updated_at, &theirs.updated_at);
                    let older = if mine_wins { &theirs } else { mine };
                    // The copy is shared like anything else, the next time.
                    write_library(conn, &uuid::Uuid::new_v4().to_string(), &copy_of(older))?;
                    if mine_wins {
                        write_file(&file, Some(mine))?;
                        agree(conn, kind, &id, &mine.mark)?;
                    } else {
                        write_library(conn, &id, &theirs)?;
                        agree(conn, kind, &id, &theirs.mark)?;
                    }
                    changed = true;
                }
                _ => {}
            }
        }
    }
    Ok(changed)
}

fn later(a: &str, b: &str) -> bool {
    let time = |text| chrono::DateTime::parse_from_rfc3339(text).ok();
    time(a) >= time(b)
}

/// The losing side of a double change, under a name that tells it apart.
fn copy_of(version: &Version) -> Version {
    let renamed = |name: &str| format!("{name} (other version)");
    let content = match version.content.clone() {
        Content::Song(song) => Content::Song(SongInput {
            title: renamed(&song.title),
            ..song
        }),
        Content::Plan { name, items } => Content::Plan {
            name: renamed(&name),
            items: items
                .into_iter()
                .map(|item| PlanItem {
                    id: uuid::Uuid::new_v4().to_string(),
                    ..item
                })
                .collect(),
        },
    };
    Version::new(version.updated_at.clone(), content)
}

fn failed(what: &str, err: &std::io::Error) -> AppError {
    AppError::InvalidConfiguration(format!("the shared folder {what}: {err}"))
}

/// Everything in one of the folders, by id.
fn read_folder(place: &Path, known: &mut Known) -> Result<BTreeMap<String, InFolder>, AppError> {
    let mut found = BTreeMap::new();
    let files = std::fs::read_dir(place).map_err(|err| failed("could not be read", &err))?;
    for file in files {
        // A list that breaks off must not pass for a folder with less in it.
        let file = file.map_err(|err| failed("could not be read", &err))?;
        let path = file.path();
        let id = path.file_stem().and_then(|name| name.to_str());
        // "… (conflicted copy).json" and other files that are not ours.
        let Some(id) = id.filter(|id| uuid::Uuid::try_parse(id).is_ok()) else {
            continue;
        };
        if path.extension() != Some("json".as_ref()) {
            continue;
        }
        let stamp = file
            .metadata()
            .and_then(|about| Ok((about.modified()?, about.len())));
        let content = match stamp {
            Ok((modified, length)) => match known.get(&path) {
                Some((m, l, content)) if (*m, *l) == (modified, length) => content.clone(),
                _ => {
                    let content = read_file(&path);
                    // Some drives count in whole seconds, so a file that is
                    // still warm may change again and look the same.
                    if modified.elapsed().is_ok_and(|age| age > LOOK_AGAIN) {
                        known.insert(path.clone(), (modified, length, content.clone()));
                    }
                    content
                }
            },
            Err(_) => InFolder::Unreadable,
        };
        found.insert(id.to_string(), content);
    }
    Ok(found)
}

fn read_file(path: &Path) -> InFolder {
    let shared = std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Shared>(&bytes).ok());
    match shared {
        Some(shared) if shared.format <= FORMAT => match shared.content {
            Some(content) => InFolder::There(Version::new(shared.updated_at, content)),
            None => InFolder::Deleted,
        },
        _ => InFolder::Unreadable,
    }
}

/// Writes beside the file first, so nobody ever reads half of one.
fn write_file(path: &Path, version: Option<&Version>) -> Result<(), AppError> {
    let shared = Shared {
        format: FORMAT,
        updated_at: version.map_or_else(
            || chrono::Utc::now().to_rfc3339(),
            |version| version.updated_at.clone(),
        ),
        content: version.map(|version| version.content.clone()),
    };
    let text =
        serde_json::to_string_pretty(&shared).map_err(|err| AppError::Internal(err.to_string()))?;
    let partial = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&partial, text)
        .and_then(|()| std::fs::rename(&partial, path))
        .map_err(|err| {
            let _ = std::fs::remove_file(&partial);
            failed("could not be written to", &err)
        })
}

fn read_agreed(conn: &Connection, kind: Kind) -> Result<HashMap<String, String>, AppError> {
    let mut stmt = conn.prepare("SELECT id, agreed FROM shared_items WHERE kind = ?1")?;
    let rows = stmt.query_map([kind.name()], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect::<Result<_, _>>().map_err(Into::into)
}

fn agree(conn: &Connection, kind: Kind, id: &str, mark: &str) -> Result<(), AppError> {
    conn.execute(
        "INSERT OR REPLACE INTO shared_items (kind, id, agreed) VALUES (?1, ?2, ?3)",
        params![kind.name(), id, mark],
    )?;
    Ok(())
}

/// Every song or plan in the library, by id.
fn read_library(conn: &Connection, kind: Kind) -> Result<BTreeMap<String, Version>, AppError> {
    let mut found = BTreeMap::new();
    match kind {
        Kind::Song => {
            let songs = SongRepository::new(conn);
            for song in songs.list()? {
                let Some(song) = songs.get(&song.id)? else {
                    continue;
                };
                let version = Version::new(song.updated_at.clone(), Content::Song((&song).into()));
                found.insert(song.id, version);
            }
        }
        Kind::Plan => {
            let plans = crate::bible::repository::PresentationRepository::new(conn);
            for plan in plans.list()? {
                let Some(plan) = plans.get(&plan.id)? else {
                    continue;
                };
                let items = plan
                    .items
                    .into_iter()
                    .map(|item| PlanItem {
                        id: item.id,
                        type_name: item.type_name,
                        payload: item.payload,
                        theme_id: item.theme_id,
                    })
                    .collect();
                let content = Content::Plan {
                    name: plan.name,
                    items,
                };
                found.insert(plan.id, Version::new(plan.updated_at, content));
            }
        }
    }
    Ok(found)
}

fn write_library(conn: &Connection, id: &str, version: &Version) -> Result<(), AppError> {
    let when = &version.updated_at;
    match &version.content {
        Content::Song(song) => SongRepository::new(conn).put(id, song, when),
        Content::Plan { name, items } => {
            let tx = conn.unchecked_transaction()?;
            tx.execute(
                "INSERT INTO presentations (id, name, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?3)
                 ON CONFLICT (id) DO UPDATE SET name = ?2, updated_at = ?3",
                params![id, name, when],
            )?;
            tx.execute(
                "DELETE FROM presentation_items WHERE presentation_id = ?1",
                [id],
            )?;
            for (index, item) in items.iter().enumerate() {
                tx.execute(
                    "INSERT INTO presentation_items
                         (id, presentation_id, type, position, payload, theme_id)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        item.id,
                        id,
                        item.type_name,
                        index as i64 + 1,
                        item.payload,
                        item.theme_id
                    ],
                )?;
            }
            tx.commit()?;
            Ok(())
        }
    }
}

/// Forgets the last agreement when another folder is chosen: what is missing
/// from the new one was not deleted there.
fn follow_folder(conn: &Connection, folder: &Path) -> Result<(), AppError> {
    const FOLDER: &str = "shared_folder";
    let folder = folder.to_string_lossy();
    let before: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [FOLDER], |r| {
            r.get(0)
        })
        .optional()?;
    if before.as_deref() != Some(&*folder) {
        conn.execute("DELETE FROM shared_items", [])?;
        crate::bible::repository::SettingsRepository::new(conn).set(FOLDER, &folder)?;
    }
    Ok(())
}

/// How sharing is going, for Settings.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedState {
    /// When the two sides last agreed, in milliseconds since 1970.
    pub up_to_date_at: Option<i64>,
    pub problem: Option<String>,
}

/// Keeps the library and the shared folder together in the background.
pub struct SharedLibrary {
    folder: Sender<Option<PathBuf>>,
    state: Arc<Mutex<SharedState>>,
}

impl SharedLibrary {
    pub fn new(app: AppHandle, database: PathBuf) -> Self {
        let state = Arc::<Mutex<SharedState>>::default();
        let (folder, chosen) = channel();
        let shown = state.clone();
        std::thread::spawn(move || keep_together(&app, &database, &chosen, &shown));
        Self { folder, state }
    }

    pub fn apply(&self, settings: &LibrarySettings) {
        let _ = self.folder.send(settings.folder.clone().map(PathBuf::from));
    }

    pub fn state(&self) -> SharedState {
        lock(&self.state).clone()
    }
}

fn lock(state: &Mutex<SharedState>) -> std::sync::MutexGuard<'_, SharedState> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn keep_together(
    app: &AppHandle,
    database: &Path,
    chosen: &Receiver<Option<PathBuf>>,
    shown: &Mutex<SharedState>,
) {
    let mut folder: Option<PathBuf> = None;
    let mut known = Known::new();
    // A connection of its own: a slow network drive must not hold up a service.
    let mut library: Option<Connection> = None;
    loop {
        let news = match &folder {
            Some(_) => chosen.recv_timeout(LOOK_AGAIN),
            None => chosen.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match news {
            Ok(next) if next != folder => {
                folder = next;
                known.clear();
                *lock(shown) = SharedState::default();
            }
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let Some(folder) = &folder else {
            library = None;
            continue;
        };
        if library.is_none() {
            library = crate::db::open_connection(database)
                .map_err(|err| tracing::warn!(error = %err, "the shared library is off"))
                .ok();
        }
        let Some(conn) = &library else {
            continue;
        };
        let result =
            follow_folder(conn, folder).and_then(|()| bring_together(conn, folder, &mut known));
        let mut state = lock(shown);
        match result {
            Ok(changed) => {
                state.up_to_date_at = Some(chrono::Utc::now().timestamp_millis());
                state.problem = None;
                drop(state);
                if changed {
                    tracing::info!("songs or plans came in from the shared folder");
                    if let Err(err) = app.state::<AppState>().refresh_live_plan(app) {
                        tracing::warn!(error = %err, "the running plan was not refreshed");
                    }
                    let _ = app.emit(LIBRARY_CHANGED, ());
                }
            }
            Err(err) => {
                let problem = match err {
                    AppError::InvalidConfiguration(problem) => problem,
                    err => err.to_string(),
                };
                if state.problem.as_ref() != Some(&problem) {
                    tracing::warn!(error = %problem, "the shared folder was not read");
                }
                state.problem = Some(problem);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::repository::PresentationRepository;
    use crate::models::presentation::PresentationItemRecord;
    use crate::songs::SongSectionInput;

    /// A computer with a library of its own.
    struct Computer {
        conn: Connection,
        known: Known,
    }

    impl Computer {
        fn new() -> Self {
            let conn = Connection::open_in_memory().unwrap();
            conn.pragma_update(None, "foreign_keys", "ON").unwrap();
            crate::db::migrations::run_migrations(&conn).unwrap();
            Self {
                conn,
                known: Known::new(),
            }
        }

        fn meet(&mut self, folder: &Path) -> bool {
            bring_together(&self.conn, folder, &mut self.known).unwrap()
        }

        fn songs(&self) -> Vec<(String, String)> {
            let songs = SongRepository::new(&self.conn);
            let list = songs.list().unwrap();
            let words = |id: &str| songs.get(id).unwrap().unwrap().sections[0].text.clone();
            list.iter()
                .map(|song| (song.title.clone(), words(&song.id)))
                .collect()
        }

        fn write(&self, id: &str, words: &str) {
            SongRepository::new(&self.conn)
                .update(id, &song(words))
                .unwrap();
        }
    }

    fn song(words: &str) -> SongInput {
        SongInput {
            title: "Song".into(),
            sections: vec![SongSectionInput {
                text: words.into(),
                second: Some("deux".into()),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("selah-shared-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn has(songs: &[(&str, &str)]) -> Vec<(String, String)> {
        songs
            .iter()
            .map(|(title, words)| (title.to_string(), words.to_string()))
            .collect()
    }

    #[test]
    fn songs_and_plans_reach_the_other_computer() {
        let dir = folder("reach");
        let (mut a, mut b) = (Computer::new(), Computer::new());
        let id = SongRepository::new(&a.conn)
            .create(&song("one"))
            .unwrap()
            .id;
        let plans = PresentationRepository::new(&a.conn);
        let plan = plans.create("Sunday").unwrap().id;
        for item in ["first", "second"] {
            plans
                .add_item(
                    &plan,
                    &PresentationItemRecord {
                        id: uuid::Uuid::new_v4().to_string(),
                        presentation_id: plan.clone(),
                        type_name: "text".into(),
                        position: 0,
                        payload: item.into(),
                        theme_id: None,
                    },
                )
                .unwrap();
        }
        assert!(!a.meet(&dir));
        assert!(b.meet(&dir));
        assert_eq!(b.songs(), has(&[("Song", "one")]));
        let there = PresentationRepository::new(&b.conn)
            .get(&plan)
            .unwrap()
            .unwrap();
        let items: Vec<_> = there
            .items
            .iter()
            .map(|item| item.payload.as_str())
            .collect();
        assert_eq!(
            (there.name.as_str(), items),
            ("Sunday", vec!["first", "second"])
        );

        // Changes go both ways, and a quiet round changes nothing.
        b.write(&id, "two");
        assert!(!b.meet(&dir));
        assert!(a.meet(&dir));
        assert_eq!(a.songs(), has(&[("Song", "two")]));
        assert!(!a.meet(&dir) && !b.meet(&dir));

        // So does deleting.
        SongRepository::new(&a.conn).delete(&id).unwrap();
        a.meet(&dir);
        assert!(b.meet(&dir));
        assert!(b.songs().is_empty());
        assert!(!a.meet(&dir) && !b.meet(&dir));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_song_changed_in_two_places_is_kept_twice() {
        let dir = folder("both");
        let (mut a, mut b) = (Computer::new(), Computer::new());
        let id = SongRepository::new(&a.conn)
            .create(&song("one"))
            .unwrap()
            .id;
        a.meet(&dir);
        b.meet(&dir);
        a.write(&id, "from a");
        std::thread::sleep(Duration::from_millis(5));
        b.write(&id, "from b");
        a.meet(&dir);
        b.meet(&dir);
        b.meet(&dir);
        a.meet(&dir);
        let both = has(&[("Song", "from b"), ("Song (other version)", "from a")]);
        assert_eq!(a.songs(), both);
        assert_eq!(b.songs(), both);
        assert!(!a.meet(&dir) && !b.meet(&dir));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn an_edit_wins_over_a_deletion() {
        let dir = folder("edit");
        let (mut a, mut b) = (Computer::new(), Computer::new());
        let id = SongRepository::new(&a.conn)
            .create(&song("one"))
            .unwrap()
            .id;
        a.meet(&dir);
        b.meet(&dir);
        SongRepository::new(&a.conn).delete(&id).unwrap();
        b.write(&id, "better");
        a.meet(&dir);
        b.meet(&dir);
        a.meet(&dir);
        assert_eq!(a.songs(), has(&[("Song", "better")]));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_folder_in_trouble_never_deletes_anything() {
        let dir = folder("trouble");
        let mut a = Computer::new();
        let id = SongRepository::new(&a.conn)
            .create(&song("one"))
            .unwrap()
            .id;
        a.meet(&dir);
        let file = dir.join("songs").join(format!("{id}.json"));
        let good = std::fs::read(&file).unwrap();

        // Half downloaded: neither side is touched.
        std::fs::write(&file, &good[..good.len() / 2]).unwrap();
        assert!(!a.meet(&dir));
        assert_eq!(std::fs::read(&file).unwrap().len(), good.len() / 2);

        // Gone: written again.
        std::fs::remove_file(&file).unwrap();
        assert!(!a.meet(&dir));
        assert!(file.exists());

        // The drive is not there.
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(bring_together(&a.conn, &dir, &mut a.known).is_err());
        assert!(!dir.exists());
        assert_eq!(a.songs(), has(&[("Song", "one")]));
    }
}
