//! Backing up and restoring the library.
//!
//! A backup is one SQLite file holding songs, plans, Bibles and settings.
//! Pictures and videos stay where they are on disk and are not included.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

use crate::db::connection::MIGRATIONS;
use crate::errors::AppError;

/// File extension used for backups.
pub const EXTENSION: &str = "selah";

/// Writes a consistent copy of the open database to `destination`.
///
/// The copy is written beside the destination first, so a full disk or a
/// pulled USB stick never leaves a broken file under the chosen name.
pub fn create(conn: &Connection, destination: &Path) -> Result<(), AppError> {
    let partial = destination.with_extension("selah-partial");
    let _ = std::fs::remove_file(&partial);
    let written = conn
        .execute("VACUUM INTO ?1", [partial.to_string_lossy().as_ref()])
        .map_err(|e| failed("the backup could not be written", e))
        .and_then(|_| {
            std::fs::rename(&partial, destination)
                .map_err(|e| failed("the backup could not be saved", e))
        });
    if written.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    written
}

/// Checks that `source` is a healthy Selah backup this version can read.
pub fn check(source: &Path) -> Result<(), AppError> {
    let conn = open_read_only(source)?;
    let newest: i64 = conn
        .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .map_err(|_| AppError::InvalidConfiguration("that file is not a Selah backup".into()))?;
    if newest > MIGRATIONS.last().map(|m| m.version).unwrap_or_default() {
        return Err(AppError::InvalidConfiguration(
            "that backup was made by a newer version of Selah — update Selah first".into(),
        ));
    }
    let health: String = conn.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if health != "ok" {
        return Err(AppError::InvalidConfiguration(
            "that backup file is damaged".into(),
        ));
    }
    Ok(())
}

/// Replaces the open database with `source`, first keeping a copy of what was
/// there in `safety_dir`. Returns the path of that copy.
pub fn restore(
    conn: &mut Connection,
    source: &Path,
    safety_dir: &Path,
) -> Result<PathBuf, AppError> {
    check(source)?;

    std::fs::create_dir_all(safety_dir)
        .map_err(|e| failed("the current library could not be kept safe", e))?;
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M%S");
    let safety = safety_dir.join(format!("before-restore-{stamp}.{EXTENSION}"));
    create(conn, &safety)?;

    let from = open_read_only(source)?;
    {
        let copy = rusqlite::backup::Backup::new(&from, conn)?;
        copy.run_to_completion(1000, std::time::Duration::ZERO, None)?;
    }
    crate::db::migrations::run_migrations(conn)?;
    Ok(safety)
}

fn open_read_only(path: &Path) -> Result<Connection, AppError> {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| failed("that file could not be opened", e))
}

fn failed(what: &str, err: impl std::fmt::Display) -> AppError {
    AppError::Internal(format!("{what}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::repository::PresentationRepository;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("selah-backup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn library(dir: &Path, plan: &str) -> Connection {
        let conn = crate::db::open_connection(&dir.join(format!("{plan}.db"))).unwrap();
        crate::db::migrations::run_migrations(&conn).unwrap();
        PresentationRepository::new(&conn).create(plan).unwrap();
        conn
    }

    fn plans(conn: &Connection) -> Vec<String> {
        let list = PresentationRepository::new(conn).list().unwrap();
        list.into_iter().map(|p| p.name).collect()
    }

    #[test]
    fn a_backup_restores_and_keeps_what_was_there() {
        let dir = scratch("round-trip");
        let backup = dir.join("sunday.selah");
        create(&library(&dir, "Sunday"), &backup).unwrap();

        let mut other = library(&dir, "Midweek");
        let safety = restore(&mut other, &backup, &dir.join("safety")).unwrap();
        assert_eq!(plans(&other), ["Sunday"]);
        assert_eq!(plans(&Connection::open(safety).unwrap()), ["Midweek"]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn backing_up_over_an_old_backup_replaces_it() {
        let dir = scratch("replace");
        let backup = dir.join("library.selah");
        create(&library(&dir, "Old"), &backup).unwrap();
        create(&library(&dir, "New"), &backup).unwrap();
        assert_eq!(plans(&Connection::open(&backup).unwrap()), ["New"]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_file_that_is_not_a_backup_changes_nothing() {
        let dir = scratch("not-a-backup");
        let wrong = dir.join("photo.selah");
        std::fs::write(&wrong, b"this is not a database at all").unwrap();
        let mut conn = library(&dir, "Sunday");
        let err = restore(&mut conn, &wrong, &dir.join("safety")).unwrap_err();
        assert!(err.to_string().contains("not a Selah backup"), "got: {err}");
        assert_eq!(plans(&conn), ["Sunday"]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_backup_from_a_newer_version_is_refused() {
        let dir = scratch("newer");
        let conn = library(&dir, "Future");
        conn.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (9999, 'x', 'x')",
            [],
        )
        .unwrap();
        let backup = dir.join("future.selah");
        create(&conn, &backup).unwrap();
        assert!(check(&backup).unwrap_err().to_string().contains("newer"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
