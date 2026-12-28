//! Service plans: turning saved plan items into slides.
//!
//! A plan is a row in `presentations`; its items are JSON payloads. Most items
//! are one slide. Songs and Bible passages are stored as *references*, so a
//! plan always shows the current words, and open out into one slide per section
//! or verse here.

pub mod search;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::bible::repository::BibleRepository;
use crate::errors::AppError;
use crate::models::presentation::{
    ContentPayload, Presentation, PresentationItem, PresentationItemRecord,
};
use crate::scripture::ScriptureReference;
use crate::songs::SongRepository;

/// A plan item that points at library content instead of copying it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PlanReference {
    SongRef {
        song_id: String,
        title: String,
    },
    PassageRef {
        translation_id: String,
        book_id: i32,
        chapter: u16,
        #[serde(default)]
        start_verse: Option<u16>,
        #[serde(default)]
        end_verse: Option<u16>,
        /// Shown in the plan if the passage can no longer be found.
        reference: String,
    },
}

/// One plan item with the slides it opens out into.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanEntry {
    pub item_id: String,
    pub type_name: String,
    pub title: String,
    pub slides: Vec<PresentationItem>,
    /// Why this item cannot be shown, in words for the operator.
    pub problem: Option<String>,
}

/// The slides of a stored item.
///
/// Slide ids are `<item id>#<number>`, so they stay the same when the plan is
/// read again and the live position survives an edit.
pub fn expand(
    conn: &Connection,
    record: &PresentationItemRecord,
) -> Result<Vec<PresentationItem>, AppError> {
    let mut slides = match serde_json::from_str::<PlanReference>(&record.payload) {
        Ok(PlanReference::SongRef { song_id, title }) => song_slides(conn, &song_id, &title)?,
        Ok(PlanReference::PassageRef {
            translation_id,
            book_id,
            chapter,
            start_verse,
            end_verse,
            ..
        }) => passage_slides(
            conn,
            &translation_id,
            &ScriptureReference {
                book_id,
                chapter,
                start_verse,
                end_verse,
            },
        )?,
        Err(_) => vec![record.to_item()?],
    };
    for (index, slide) in slides.iter_mut().enumerate() {
        slide.id = format!("{}#{index}", record.id);
    }
    Ok(slides)
}

/// Every section of a song, in order.
pub fn song_slides(
    conn: &Connection,
    song_id: &str,
    title: &str,
) -> Result<Vec<PresentationItem>, AppError> {
    let song = SongRepository::new(conn)
        .get(song_id)?
        .ok_or_else(|| AppError::Presentation(format!("“{title}” is no longer in your songs")))?;
    if song.sections.is_empty() {
        return Err(AppError::Presentation(format!(
            "“{}” has no words yet",
            song.title
        )));
    }
    let total = song.sections.len() as u32;
    Ok(song
        .sections
        .into_iter()
        .enumerate()
        .map(|(index, section)| {
            PresentationItem::song_section(
                &song.title,
                section.label,
                section.text,
                index as u32 + 1,
                total,
            )
        })
        .collect())
}

/// One slide per verse, so long passages stay readable.
fn passage_slides(
    conn: &Connection,
    translation_id: &str,
    reference: &ScriptureReference,
) -> Result<Vec<PresentationItem>, AppError> {
    let repo = BibleRepository::new(conn);
    let label = repo
        .get_translation(translation_id)?
        .map(|t| t.abbreviation.unwrap_or(t.name))
        .unwrap_or_else(|| translation_id.to_uppercase());
    let passage = crate::scripture::resolver::resolve_passage(&repo, translation_id, reference)?;
    Ok(passage
        .verses
        .into_iter()
        .map(|verse| PresentationItem::scripture(&verse.label(), &label, verse.text))
        .collect())
}

/// Opens out a whole plan. An item that cannot be shown is reported in place
/// rather than hiding the rest of the service.
pub fn entries(conn: &Connection, plan: &Presentation) -> Vec<PlanEntry> {
    plan.items
        .iter()
        .map(|record| {
            let (slides, mut problem) = match expand(conn, record) {
                Ok(slides) => (slides, None),
                Err(err) => (Vec::new(), Some(plain_message(&err))),
            };
            if let Some(ContentPayload::Media { path, .. }) = slides.first().map(|s| &s.payload) {
                if !std::path::Path::new(path).is_file() {
                    problem = Some("this file has been moved or deleted".to_string());
                }
            }
            PlanEntry {
                item_id: record.id.clone(),
                type_name: record.type_name.clone(),
                title: entry_title(record, &slides),
                slides,
                problem,
            }
        })
        .collect()
}

/// Every slide of a plan that can be shown, in order.
pub fn slides(entries: &[PlanEntry]) -> Vec<PresentationItem> {
    entries
        .iter()
        .filter(|entry| entry.problem.is_none())
        .flat_map(|entry| entry.slides.iter().cloned())
        .collect()
}

fn plain_message(err: &AppError) -> String {
    match err {
        AppError::Presentation(message) => message.clone(),
        AppError::ScriptureNotFound { reference, .. } => {
            format!("{reference} is not in this Bible")
        }
        AppError::BibleTranslationNotFound(id) => {
            format!("the {} Bible is no longer installed", id.to_uppercase())
        }
        other => other.to_string(),
    }
}

fn entry_title(record: &PresentationItemRecord, slides: &[PresentationItem]) -> String {
    match serde_json::from_str::<PlanReference>(&record.payload) {
        // The song may have been renamed since it was added.
        Ok(PlanReference::SongRef { title, .. }) => match slides.first().map(|s| &s.payload) {
            Some(ContentPayload::Song { title, .. }) => title.clone(),
            _ => title,
        },
        Ok(PlanReference::PassageRef { reference, .. }) => reference,
        Err(_) => slides
            .first()
            .map(|slide| slide.title.clone())
            .unwrap_or_else(|| "Unreadable item".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::models::{TranslationInfo, Verse};
    use crate::bible::repository::PresentationRepository;
    use crate::songs::{SongInput, SongSectionInput};

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        crate::db::migrations::run_migrations(&conn).unwrap();
        let repo = BibleRepository::new(&conn);
        repo.upsert_translation(&TranslationInfo {
            id: "web".into(),
            name: "World English Bible".into(),
            language: "en".into(),
            abbreviation: Some("WEB".into()),
            is_default: true,
        })
        .unwrap();
        for verse in 16..=18 {
            repo.insert_verse(&Verse {
                translation_id: "web".into(),
                book_id: 43,
                chapter: 3,
                verse,
                text: format!("Words of verse {verse}"),
            })
            .unwrap();
        }
        conn
    }

    fn song(conn: &Connection) -> String {
        let section = |label: &str, text: &str| SongSectionInput {
            label: Some(label.into()),
            text: text.into(),
        };
        SongRepository::new(conn)
            .create(&SongInput {
                title: "Amazing Grace".into(),
                author: None,
                sections: vec![
                    section("Verse 1", "Amazing grace"),
                    section("Verse 2", "'Twas grace that taught"),
                ],
            })
            .unwrap()
            .id
    }

    fn record(payload: &PlanReference) -> PresentationItemRecord {
        PresentationItemRecord {
            id: "item".into(),
            presentation_id: "plan".into(),
            type_name: "song".into(),
            position: 1,
            payload: serde_json::to_string(payload).unwrap(),
        }
    }

    #[test]
    fn a_song_opens_into_one_slide_per_section() {
        let conn = db();
        let id = song(&conn);
        let slides = expand(
            &conn,
            &record(&PlanReference::SongRef {
                song_id: id,
                title: "Amazing Grace".into(),
            }),
        )
        .unwrap();
        assert_eq!(
            slides.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            ["item#0", "item#1"]
        );
    }

    #[test]
    fn a_passage_opens_into_one_slide_per_verse() {
        let conn = db();
        let slides = expand(
            &conn,
            &record(&PlanReference::PassageRef {
                translation_id: "web".into(),
                book_id: 43,
                chapter: 3,
                start_verse: Some(16),
                end_verse: Some(18),
                reference: "John 3:16-18".into(),
            }),
        )
        .unwrap();
        assert_eq!(slides.len(), 3);
        assert!(matches!(
            &slides[1].payload,
            ContentPayload::Scripture { reference, translation, .. }
                if reference == "John 3:17" && translation == "WEB"
        ));
    }

    #[test]
    fn a_deleted_song_is_reported_without_hiding_the_rest() {
        let conn = db();
        let repo = PresentationRepository::new(&conn);
        let plan = repo.create("Sunday").unwrap();
        let mut gone = record(&PlanReference::SongRef {
            song_id: "gone".into(),
            title: "Lost Song".into(),
        });
        gone.id = "a".into();
        repo.add_item(&plan.id, &gone).unwrap();
        repo.add_item(
            &plan.id,
            &PresentationItemRecord {
                id: "b".into(),
                presentation_id: plan.id.clone(),
                type_name: "text".into(),
                position: 0,
                payload: r#"{"kind":"text","heading":"Welcome","text":"Hello"}"#.into(),
            },
        )
        .unwrap();

        let entries = entries(&conn, &repo.get(&plan.id).unwrap().unwrap());
        assert!(entries[0].problem.as_deref().unwrap().contains("Lost Song"));
        assert_eq!(entries[1].title, "Welcome");
        assert_eq!(slides(&entries).len(), 1);
    }

    #[test]
    fn a_plan_can_be_copied_and_reordered_without_losing_items() {
        let conn = db();
        let repo = PresentationRepository::new(&conn);
        let plan = repo.create("Sunday").unwrap();
        for id in ["a", "b", "c"] {
            let mut item = record(&PlanReference::SongRef {
                song_id: id.into(),
                title: id.into(),
            });
            item.id = id.into();
            repo.add_item(&plan.id, &item).unwrap();
        }
        let order = |id: &str| -> Vec<String> {
            let plan = repo.get(id).unwrap().unwrap();
            let entries = entries(&conn, &plan);
            entries.into_iter().map(|entry| entry.title).collect()
        };

        let copy = repo.duplicate(&plan.id).unwrap();
        // "b" is left out, as if it was added after the screen was drawn.
        repo.reorder(&plan.id, &["c".into(), "a".into()]).unwrap();
        assert_eq!(order(&plan.id), ["c", "a", "b"]);
        assert_eq!(order(&copy.id), ["a", "b", "c"]);
        assert_eq!(copy.name, "Sunday (copy)");
    }
}
