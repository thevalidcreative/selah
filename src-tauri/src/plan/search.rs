//! Quick search: one box that finds songs, Bible passages and media.

use rusqlite::Connection;
use serde::Serialize;

use super::PlanReference;
use crate::bible::repository::{BibleRepository, MediaRepository};
use crate::errors::AppError;
use crate::models::presentation::ContentPayload;
use crate::scripture::ScriptureReference;

/// Results shown per group; the box is for jumping, not browsing.
const PER_GROUP: usize = 6;

/// One thing the operator can show or add to the plan.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickResult {
    /// `song`, `scripture`, `image`, `video` or `audio`.
    pub kind: String,
    pub title: String,
    pub detail: String,
    /// The plan item to store, and its payload as JSON.
    pub type_name: String,
    pub payload: String,
}

/// Finds everything matching `query`, best guesses first.
pub fn quick_search(
    conn: &Connection,
    query: &str,
    default_translation: Option<&str>,
) -> Result<Vec<QuickResult>, AppError> {
    let query = query.trim();
    if query.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let mut results = Vec::new();

    let reference = find_passage(conn, query, default_translation)?;
    let is_reference = reference.is_some();
    results.extend(reference);
    results.extend(find_songs(conn, query)?);
    results.extend(find_media(conn, query)?);
    if !is_reference {
        results.extend(find_verses(conn, query, default_translation)?);
    }
    Ok(results)
}

fn to_json<T: Serialize>(value: &T) -> Result<String, AppError> {
    serde_json::to_string(value).map_err(|e| AppError::Internal(e.to_string()))
}

/// Shortens text to one line for a result row.
fn one_line(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= 90 {
        return flat;
    }
    format!("{}…", flat.chars().take(90).collect::<String>())
}

/// The translation to read from: the saved choice, else the flagged default,
/// else any that is installed.
fn usable_translation(
    repo: &BibleRepository<'_>,
    preferred: Option<&str>,
) -> Result<Option<(String, String)>, AppError> {
    let installed = repo.list_translations()?;
    let chosen = installed
        .iter()
        .find(|t| Some(t.id.as_str()) == preferred)
        .or_else(|| installed.iter().find(|t| t.is_default))
        .or_else(|| installed.first());
    Ok(chosen.map(|t| {
        (
            t.id.clone(),
            t.abbreviation.clone().unwrap_or_else(|| t.name.clone()),
        )
    }))
}

/// Reads the query as a reference, e.g. `john 3:16-18` or `ps 23 kjv`.
fn find_passage(
    conn: &Connection,
    query: &str,
    preferred: Option<&str>,
) -> Result<Option<QuickResult>, AppError> {
    let repo = BibleRepository::new(conn);

    // A trailing translation name picks that Bible for this one passage.
    let last = query.rsplit(' ').next().unwrap_or_default();
    let named = repo.list_translations()?.into_iter().find(|t| {
        t.id.eq_ignore_ascii_case(last)
            || t.abbreviation
                .as_deref()
                .is_some_and(|a| a.eq_ignore_ascii_case(last))
    });
    let text = match &named {
        Some(_) => query[..query.len() - last.len()].trim(),
        None => query,
    };
    let Some(reference) = crate::scripture::parser::parse_reference(text) else {
        return Ok(None);
    };
    let preferred = named.as_ref().map(|t| t.id.as_str()).or(preferred);
    let Some((translation_id, label)) = usable_translation(&repo, preferred)? else {
        return Ok(None);
    };
    match repo.get_passage(&translation_id, &reference) {
        Ok(passage) => {
            let payload = passage_payload(&translation_id, &reference);
            Ok(Some(QuickResult {
                kind: "scripture".into(),
                title: format!("{} ({label})", reference.display()),
                detail: one_line(&passage.verses[0].text),
                type_name: "scripture".into(),
                payload: to_json(&payload)?,
            }))
        }
        Err(AppError::ScriptureNotFound { .. }) => Ok(None),
        Err(err) => Err(err),
    }
}

fn passage_payload(translation_id: &str, reference: &ScriptureReference) -> PlanReference {
    PlanReference::PassageRef {
        translation_id: translation_id.to_string(),
        book_id: reference.book_id,
        chapter: reference.chapter,
        start_verse: reference.start_verse,
        end_verse: reference.end_verse,
        reference: reference.display(),
    }
}

/// `%query%` with LIKE's own wildcards escaped.
fn like(query: &str) -> String {
    let escaped = query
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

/// Songs by title or by any words in them; titles first.
fn find_songs(conn: &Connection, query: &str) -> Result<Vec<QuickResult>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT s.id, s.title,
                COALESCE(
                    (SELECT text FROM song_sections
                      WHERE song_id = s.id AND text LIKE ?1 ESCAPE '\\'
                      ORDER BY position LIMIT 1),
                    (SELECT text FROM song_sections
                      WHERE song_id = s.id ORDER BY position LIMIT 1),
                    '')
           FROM songs s
          WHERE s.title LIKE ?1 ESCAPE '\\'
             OR EXISTS (SELECT 1 FROM song_sections
                         WHERE song_id = s.id AND text LIKE ?1 ESCAPE '\\')
          ORDER BY (s.title LIKE ?1 ESCAPE '\\') DESC, s.title COLLATE NOCASE
          LIMIT ?2",
    )?;
    let rows = stmt.query_map(rusqlite::params![like(query), PER_GROUP as i64], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    rows.map(|row| {
        let (song_id, title, text) = row?;
        Ok(QuickResult {
            kind: "song".into(),
            detail: one_line(&text),
            type_name: "song".into(),
            payload: to_json(&PlanReference::SongRef {
                song_id,
                title: title.clone(),
            })?,
            title,
        })
    })
    .collect()
}

/// Media by file name, keeping the part of a video chosen on the Media screen.
fn find_media(conn: &Connection, query: &str) -> Result<Vec<QuickResult>, AppError> {
    let needle = query.to_lowercase();
    MediaRepository::new(conn)
        .list()?
        .into_iter()
        .filter(|item| item.name.to_lowercase().contains(&needle))
        .take(PER_GROUP)
        .map(|item| {
            let clip =
                crate::models::presentation::MediaClip::from_metadata(item.metadata.as_ref());
            Ok(QuickResult {
                title: item.name,
                detail: item.path.clone(),
                type_name: match item.kind.as_str() {
                    "video" => "video".into(),
                    _ => "image".into(),
                },
                payload: to_json(&ContentPayload::Media {
                    path: item.path,
                    media_kind: Some(item.kind.clone()),
                    heading: None,
                    start_ms: clip.and_then(|c| (c.start_ms > 0).then_some(c.start_ms)),
                    end_ms: clip.and_then(|c| c.end_ms),
                    repeat: clip.map(|c| c.repeat),
                })?,
                kind: item.kind,
            })
        })
        .collect()
}

/// Verses containing the words typed.
fn find_verses(
    conn: &Connection,
    query: &str,
    preferred: Option<&str>,
) -> Result<Vec<QuickResult>, AppError> {
    let repo = BibleRepository::new(conn);
    let Some((translation_id, label)) = usable_translation(&repo, preferred)? else {
        return Ok(Vec::new());
    };
    let Some(terms) = crate::commands::bible::search_terms(query) else {
        return Ok(Vec::new());
    };
    repo.search(Some(&translation_id), &terms, PER_GROUP)?
        .into_iter()
        .map(|verse| {
            let reference = ScriptureReference::new(verse.book_id, verse.chapter as u16)
                .with_verse(verse.verse as u16);
            Ok(QuickResult {
                kind: "scripture".into(),
                title: format!("{} ({label})", verse.label()),
                detail: one_line(&verse.text),
                type_name: "scripture".into(),
                payload: to_json(&passage_payload(&translation_id, &reference))?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::models::{TranslationInfo, Verse};
    use crate::songs::{SongInput, SongRepository, SongSectionInput};

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        crate::db::migrations::run_migrations(&conn).unwrap();
        let repo = BibleRepository::new(&conn);
        for id in ["web", "kjv"] {
            repo.upsert_translation(&TranslationInfo {
                id: id.into(),
                name: id.into(),
                language: "en".into(),
                abbreviation: Some(id.to_uppercase()),
                is_default: id == "web",
            })
            .unwrap();
            repo.insert_verse(&Verse {
                translation_id: id.into(),
                book_id: 43,
                chapter: 3,
                verse: 16,
                text: "For God so loved the world".into(),
            })
            .unwrap();
        }
        SongRepository::new(&conn)
            .create(&SongInput {
                title: "Amazing Grace".into(),
                author: None,
                sections: vec![SongSectionInput {
                    label: None,
                    text: "How sweet the sound\n100% true".into(),
                    second: None,
                }],
                ..Default::default()
            })
            .unwrap();
        conn
    }

    fn titles(query: &str) -> Vec<String> {
        quick_search(&db(), query, None)
            .unwrap()
            .into_iter()
            .map(|r| r.title)
            .collect()
    }

    #[test]
    fn finds_a_typed_reference_in_the_default_bible() {
        assert_eq!(titles("john 3:16"), ["John 3:16 (WEB)"]);
    }

    #[test]
    fn a_trailing_translation_picks_that_bible() {
        assert_eq!(titles("john 3:16 kjv"), ["John 3:16 (KJV)"]);
    }

    #[test]
    fn finds_songs_by_title_and_by_words() {
        assert_eq!(titles("amazing"), ["Amazing Grace"]);
        assert_eq!(titles("sweet the"), ["Amazing Grace"]);
    }

    #[test]
    fn like_wildcards_are_plain_characters() {
        assert_eq!(titles("100%"), ["Amazing Grace"]);
        assert!(titles("%%").is_empty());
    }

    #[test]
    fn finds_verses_by_words() {
        assert_eq!(titles("loved the world"), ["John 3:16 (WEB)"]);
    }
}
