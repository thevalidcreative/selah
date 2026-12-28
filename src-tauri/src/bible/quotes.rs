//! Finds the verse someone is quoting without naming it.
//!
//! The words are looked up in every installed Bible, then lined up with each
//! verse found, so a few misheard or left-out words do not matter. Common
//! phrases found all over the Bible point nowhere and are left alone.

use std::collections::{HashMap, HashSet};

use rusqlite::{params, Connection};

use super::repository::map_verse;
use crate::errors::AppError;
use crate::scripture::ScriptureReference;

/// Words too common to say anything about which verse it is.
const COMMON: &[&str] = &[
    "a", "about", "all", "also", "am", "an", "and", "any", "are", "as", "at", "be", "because",
    "been", "but", "by", "can", "come", "did", "do", "for", "from", "get", "go", "going", "got",
    "had", "has", "have", "he", "her", "here", "him", "his", "how", "i", "if", "im", "in", "into",
    "is", "it", "its", "just", "know", "like", "me", "my", "no", "not", "now", "of", "on", "one",
    "or", "our", "out", "said", "say", "she", "so", "some", "that", "the", "their", "them", "then",
    "there", "these", "they", "this", "those", "to", "up", "us", "was", "we", "were", "what",
    "when", "which", "who", "will", "with", "would", "you", "your", "yes", "shall", "unto",
];

/// Only this much of the end of what was said is looked at.
const MOST_WORDS: usize = 60;
/// Verses lined up with what was said.
const CANDIDATES: usize = 40;
/// How much has to line up: a common word counts for half.
const ENOUGH: f32 = 5.0;
/// Different telling words the verse has to share with what was said.
const ENOUGH_TELLING: usize = 3;
/// Said the same way in more places than this, it is only a turn of phrase.
const MOST_PLACES: usize = 3;

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(['\'', '’'], "")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn weight(word: &str) -> f32 {
    if COMMON.contains(&word) {
        0.5
    } else {
        1.0
    }
}

/// How well the best matching stretch lines up. (Local alignment: a wrong or
/// missing word costs about as much as a right one adds.)
fn line_up(said: &[String], verse: &[String]) -> f32 {
    let mut best = 0.0f32;
    let mut above = vec![0.0f32; verse.len() + 1];
    for spoken in said {
        let mut row = vec![0.0f32; verse.len() + 1];
        for (at, written) in verse.iter().enumerate() {
            let together = if spoken == written {
                above[at] + weight(spoken)
            } else {
                above[at] - 1.0
            };
            let skipped = above[at + 1] - weight(spoken);
            let left_out = row[at] - weight(written);
            row[at + 1] = together.max(skipped).max(left_out).max(0.0);
            best = best.max(row[at + 1]);
        }
        above = row;
    }
    best
}

/// The verse quoted in `text`, if it is clearly one.
pub fn find_quote(conn: &Connection, text: &str) -> Result<Option<ScriptureReference>, AppError> {
    let mut said = words(text);
    said.drain(..said.len().saturating_sub(MOST_WORDS));
    let telling: HashSet<&str> = said
        .iter()
        .map(String::as_str)
        .filter(|word| weight(word) == 1.0)
        .collect();
    if telling.len() < ENOUGH_TELLING {
        return Ok(None);
    }

    let query: Vec<String> = telling.iter().map(|word| format!("\"{word}\"")).collect();
    let mut stmt = conn.prepare_cached(
        "SELECT verses.translation_id, verses.book_id, verses.chapter, verses.verse, verses.text
         FROM (SELECT rowid, rank FROM verses_fts WHERE verses_fts MATCH ?1
               ORDER BY rank LIMIT ?2) AS found
         JOIN verses ON verses.rowid = found.rowid",
    )?;
    let verses = stmt
        .query_map(params![query.join(" OR "), CANDIDATES as i64], map_verse)?
        .collect::<Result<Vec<_>, _>>()?;

    // The same verse in several Bibles counts once, with its best match.
    let mut places: HashMap<(i32, i32, i32), f32> = HashMap::new();
    for verse in verses {
        let written = words(&verse.text);
        let shared = telling
            .iter()
            .filter(|word| written.iter().any(|w| w == *word));
        if shared.count() < ENOUGH_TELLING {
            continue;
        }
        let score = line_up(&said, &written);
        if score >= ENOUGH {
            let place = places
                .entry((verse.book_id, verse.chapter, verse.verse))
                .or_default();
            *place = place.max(score);
        }
    }
    let best = places.values().copied().fold(0.0, f32::max);
    let mut close: Vec<_> = places
        .into_iter()
        .filter(|(_, score)| *score > best - 1.0)
        .collect();
    if close.len() > MOST_PLACES {
        return Ok(None);
    }
    close.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(close.first().map(|((book, chapter, verse), _)| {
        ScriptureReference::new(*book, *chapter as u16).with_verse(*verse as u16)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The Bibles that come with Selah.
    fn library() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::migrations::run_migrations(&conn).unwrap();
        let bibles = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/bible");
        crate::bible::seed::seed_bundled_translations(&conn, &bibles).unwrap();
        conn
    }

    #[test]
    fn quoted_verses_are_found_and_ordinary_talk_is_not() {
        let conn = library();
        let found = |text: &str| {
            find_quote(&conn, text)
                .unwrap()
                .map(|verse| verse.display())
        };
        for (said, verse) in [
            ("For God so loved the world that he gave his only Son", "John 3:16"),
            ("And the Bible says the Lord is my shepherd, I shall not want.", "Psalms 23:1"),
            ("In the beginning God created the heavens and the earth.", "Genesis 1:1"),
            ("I can do all things through Christ who strengthens me", "Philippians 4:13"),
            ("we know that all things work together for good to them that love God", "Romans 8:28"),
            // Misheard and left-out words.
            ("they that wait upon the lord shall we knew their strength they shall mount up with wings", "Isaiah 40:31"),
            ("your word is a lamp to my feet and a light for my path", "Psalms 119:105"),
        ] {
            assert_eq!(found(said).as_deref(), Some(verse), "{said}");
        }
        for said in [
            "",
            "Good morning everybody, it is so good to see you all here today.",
            "Please turn off your phones and take your seats, we are about to begin.",
            "The youth group will meet on Friday night at seven in the church hall.",
            "I remember when I was a young man my father took me to the river to fish.",
            "Thus says the Lord of hosts, the God of Israel.",
            "Praise the Lord! Praise the Lord, everybody. Hallelujah!",
        ] {
            assert_eq!(found(said), None, "{said}");
        }
    }
}
