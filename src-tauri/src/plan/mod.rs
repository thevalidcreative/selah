//! Service plans: turning saved plan items into slides.
//!
//! A plan is a row in `presentations`; its items are JSON payloads. Most items
//! are one slide. Songs and Bible passages are stored as *references*, so a
//! plan always shows the current words, and open out into one slide per section
//! or verse here.

pub mod search;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::bible::models::Verse;
use crate::bible::repository::{BibleRepository, SettingsRepository};
use crate::deck::SlideWords;
use crate::errors::AppError;
use crate::models::presentation::{
    ContentPayload, Presentation, PresentationItem, PresentationItemRecord,
};
use crate::models::settings::{AppSettings, SETTINGS_KEY};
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
    /// Pictures of the pages of an imported PowerPoint or PDF.
    Deck {
        title: String,
        #[serde(default)]
        files: Vec<String>,
        /// The words instead, when the pages could not be drawn.
        #[serde(default)]
        words: Vec<SlideWords>,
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
    /// The theme chosen for this item. Absent follows Settings.
    pub theme_id: Option<String>,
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
        Ok(PlanReference::Deck {
            title,
            files,
            words,
        }) => files
            .into_iter()
            .map(|file| PresentationItem::media(&title, file, Some("image".to_string()), None))
            .chain(
                words
                    .into_iter()
                    .map(|slide| PresentationItem::words(&title, slide.heading, slide.text)),
            )
            .collect(),
        Err(_) => vec![record.to_item()?],
    };
    for (index, slide) in slides.iter_mut().enumerate() {
        slide.id = format!("{}#{index}", record.id);
        slide.theme_id = record.theme_id.clone();
    }
    Ok(slides)
}

/// Every section of a song as it is sung. The first carries the credit line.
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
    let licence = SettingsRepository::new(conn)
        .get_json::<AppSettings>(SETTINGS_KEY)
        .ok()
        .flatten()
        .and_then(|settings| settings.general.ccli_licence);
    let sung = song.sung();
    let total = sung.len() as u32;
    let mut slides: Vec<PresentationItem> = sung
        .into_iter()
        .enumerate()
        .map(|(index, section)| {
            PresentationItem::song_section(
                &song.title,
                section.label.clone(),
                section.text.clone(),
                index as u32 + 1,
                total,
            )
            .with_second(section.second.clone())
        })
        .collect();
    if let Some(ContentPayload::Song { credit, .. }) = slides.first_mut().map(|s| &mut s.payload) {
        *credit = song.credit(licence.as_deref());
    }
    Ok(slides)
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
        .map(|verse| {
            let second = second_words(conn, std::slice::from_ref(&verse));
            PresentationItem::scripture(&verse.label(), &label, verse.text).with_second(second)
        })
        .collect())
}

/// The same verses from the second Bible chosen in Settings, if there is one
/// and it has them.
pub fn second_words(conn: &Connection, verses: &[Verse]) -> Option<String> {
    let second = SettingsRepository::new(conn)
        .get_json::<AppSettings>(SETTINGS_KEY)
        .ok()??
        .presentation
        .second_translation_id?;
    let repo = BibleRepository::new(conn);
    let words: Vec<String> = verses
        .iter()
        .filter(|verse| verse.translation_id != second)
        .filter_map(|verse| {
            let reference = ScriptureReference::new(verse.book_id, verse.chapter as u16);
            let found = repo
                .get_verse(&second, &reference, verse.verse as u16)
                .ok()??;
            Some(found.text)
        })
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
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
            let missing = slides
                .iter()
                .flat_map(|slide| slide.payload.media_paths())
                .any(|path| !std::path::Path::new(path).is_file());
            if missing {
                problem = Some("a file in this has been moved or deleted".to_string());
            }
            PlanEntry {
                item_id: record.id.clone(),
                type_name: record.type_name.clone(),
                title: entry_title(record, &slides),
                slides,
                theme_id: record.theme_id.clone(),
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
        Ok(PlanReference::Deck { title, .. }) => title,
        Err(_) => slides
            .first()
            .map(|slide| slide.title.clone())
            .unwrap_or_else(|| "Unreadable item".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::models::TranslationInfo;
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
            second: Some(format!("{text} (2)")),
        };
        SongRepository::new(conn)
            .create(&SongInput {
                title: "Amazing Grace".into(),
                author: None,
                sections: vec![
                    section("Verse 1", "Amazing grace"),
                    section("Verse 2", "'Twas grace that taught"),
                ],
                ..Default::default()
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
            theme_id: None,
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
    fn a_second_language_goes_under_the_first() {
        let conn = db();
        let repo = BibleRepository::new(&conn);
        repo.upsert_translation(&TranslationInfo {
            id: "two".into(),
            name: "Another".into(),
            language: "xx".into(),
            abbreviation: None,
            is_default: false,
        })
        .unwrap();
        repo.insert_verse(&Verse {
            translation_id: "two".into(),
            book_id: 43,
            chapter: 3,
            verse: 16,
            text: "Other words".into(),
        })
        .unwrap();
        let mut settings = AppSettings::default();
        settings.presentation.second_translation_id = Some("two".into());
        SettingsRepository::new(&conn)
            .set_json(SETTINGS_KEY, &settings)
            .unwrap();

        let second = |slides: Vec<PresentationItem>| -> Vec<Option<String>> {
            slides
                .into_iter()
                .map(|slide| match slide.payload {
                    ContentPayload::Scripture { second, .. }
                    | ContentPayload::Song { second, .. } => second,
                    other => panic!("no words: {other:?}"),
                })
                .collect()
        };
        let verses = |translation: &str, end| {
            let reference = ScriptureReference {
                book_id: 43,
                chapter: 3,
                start_verse: Some(16),
                end_verse: Some(end),
            };
            second(passage_slides(&conn, translation, &reference).unwrap())
        };
        // Verse 17 is missing from the second Bible.
        assert_eq!(verses("web", 17), [Some("Other words".to_string()), None]);
        // The same Bible twice would be no help.
        assert_eq!(verses("two", 16), [None]);

        let id = song(&conn);
        assert_eq!(
            second(song_slides(&conn, &id, "").unwrap())[0].as_deref(),
            Some("Amazing grace (2)")
        );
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
                theme_id: None,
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

    #[test]
    fn a_song_follows_its_order_and_credits_the_first_slide() {
        let conn = db();
        let id = song(&conn);
        let repo = SongRepository::new(&conn);
        let section = |text: &str| SongSectionInput {
            label: None,
            text: text.into(),
            second: None,
        };
        let input = SongInput {
            title: "Amazing Grace".into(),
            ccli_number: Some("123".into()),
            sections: vec![section("one"), section("two")],
            order: vec![2, 1, 2],
            ..Default::default()
        };
        repo.update(&id, &input).unwrap();

        let slides = song_slides(&conn, &id, "").unwrap();
        let words: Vec<_> = slides
            .iter()
            .map(|slide| match &slide.payload {
                ContentPayload::Song { text, credit, .. } => (text.as_str(), credit.as_deref()),
                other => panic!("not a song: {other:?}"),
            })
            .collect();
        assert_eq!(
            words,
            [
                ("two", Some("CCLI Song # 123")),
                ("one", None),
                ("two", None)
            ]
        );
    }

    #[test]
    fn an_imported_deck_is_one_item_with_a_slide_per_page() {
        let conn = db();
        let mut deck = record(&PlanReference::Deck {
            title: "Sermon".into(),
            files: vec!["/gone/001.jpg".into(), "/gone/002.jpg".into()],
            words: vec![],
        });
        deck.theme_id = Some("t".into());
        let slides = expand(&conn, &deck).unwrap();
        assert_eq!(slides.len(), 2);
        assert_eq!(slides[1].id, "item#1");
        assert_eq!(slides[1].theme_id.as_deref(), Some("t"));
    }

    #[test]
    fn a_picture_missing_from_a_loop_is_reported() {
        let conn = db();
        let repo = PresentationRepository::new(&conn);
        let plan = repo.create("Sunday").unwrap();
        let item = PresentationItemRecord {
            payload: r#"{"kind":"loop","title":"Notices","seconds":8,"slides":[
                {"kind":"text","text":"Hello"},{"kind":"media","path":"/gone.jpg"}]}"#
                .into(),
            ..record(&PlanReference::SongRef {
                song_id: String::new(),
                title: String::new(),
            })
        };
        repo.add_item(&plan.id, &item).unwrap();
        repo.set_item_theme(&plan.id, "item", Some("t")).unwrap();
        let copy = repo.duplicate(&plan.id).unwrap();
        let entries = entries(&conn, &repo.get(&copy.id).unwrap().unwrap());
        assert_eq!(entries[0].title, "Notices");
        assert_eq!(entries[0].theme_id.as_deref(), Some("t"));
        assert!(entries[0].problem.is_some());
    }

    #[test]
    fn empty_countdowns_and_loops_are_refused() {
        let check = |json: &str| {
            serde_json::from_str::<ContentPayload>(json)
                .unwrap()
                .check()
                .is_ok()
        };
        assert!(check(r#"{"kind":"countdown","seconds":300}"#));
        assert!(check(r#"{"kind":"countdown","until":"09:30"}"#));
        assert!(!check(r#"{"kind":"countdown"}"#));
        assert!(!check(r#"{"kind":"countdown","until":"25:00"}"#));
        assert!(!check(
            r#"{"kind":"loop","title":"x","seconds":8,"slides":[]}"#
        ));
        assert!(check(r#"{"kind":"text","heading":"Welcome","text":""}"#));
    }
}
