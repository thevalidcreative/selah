//! What was said since listening began, for captions and sermon notes.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, Local};

/// Listening again after a longer break than this starts new notes.
const SAME_SERVICE: i64 = 2 * 60 * 60;
/// A new paragraph with the time begins after this many seconds.
const PARAGRAPH: i64 = 60;

#[derive(Debug, Clone)]
struct Said {
    at: DateTime<Local>,
    text: String,
    /// Verses named or quoted.
    verses: Vec<String>,
}

/// Kept in memory only: nothing said in church is written down for good unless
/// the operator saves it.
#[derive(Debug, Clone, Default)]
pub struct Notes(Arc<Mutex<Vec<Said>>>);

impl Notes {
    fn said(&self) -> MutexGuard<'_, Vec<Said>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn begin(&self, now: DateTime<Local>) {
        let mut said = self.said();
        if said
            .last()
            .is_some_and(|last| (now - last.at).num_seconds() > SAME_SERVICE)
        {
            said.clear();
        }
    }

    /// Adds words. `again` replaces the last ones: they were heard once more
    /// together with what followed.
    pub fn add(&self, now: DateTime<Local>, text: &str, verses: Vec<String>, again: bool) {
        if text.is_empty() {
            return;
        }
        let mut said = self.said();
        let before = if again { said.pop() } else { None };
        let mut all = before.map(|before| before.verses).unwrap_or_default();
        all.extend(verses);
        said.push(Said {
            at: now,
            text: text.to_string(),
            verses: all,
        });
    }

    /// The last few things said within the last `seconds`.
    pub fn latest(&self, now: DateTime<Local>, seconds: i64) -> Vec<String> {
        let said = self.said();
        let recent = said
            .iter()
            .rev()
            .take(4)
            .take_while(|said| (now - said.at).num_seconds() < seconds);
        let mut lines: Vec<String> = recent.map(|said| said.text.clone()).collect();
        lines.reverse();
        lines
    }

    /// Everything as plain text, or `None` when nothing was said.
    pub fn write_up(&self) -> Option<String> {
        let said = self.said();
        let first = said.first()?;
        let mut text = format!("What was said, {}\n", first.at.format("%A %-d %B %Y"));

        let mut verses: Vec<&String> = Vec::new();
        for verse in said.iter().flat_map(|said| &said.verses) {
            if !verses.contains(&verse) {
                verses.push(verse);
            }
        }
        if !verses.is_empty() {
            text.push_str("\nBible verses\n");
            for verse in verses {
                text.push_str(&format!("- {verse}\n"));
            }
        }

        let mut begun: Option<DateTime<Local>> = None;
        for line in said.iter() {
            if begun.is_some_and(|begun| (line.at - begun).num_seconds() < PARAGRAPH) {
                text.push(' ');
            } else {
                text.push_str(if begun.is_some() { "\n\n" } else { "\n" });
                text.push_str(&format!("{}\n", line.at.format("%H:%M")));
                begun = Some(line.at);
            }
            text.push_str(&line.text);
        }
        text.push('\n');
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};

    #[test]
    fn notes_list_the_verses_and_break_into_paragraphs() {
        let start = Local.with_ymd_and_hms(2026, 3, 1, 10, 0, 0).unwrap();
        let after = |seconds| start + Duration::seconds(seconds);
        let notes = Notes::default();
        assert_eq!(notes.write_up(), None);

        notes.add(after(0), "Good morning.", vec![], false);
        notes.add(after(5), "Turn to John 3.", vec!["John 3".into()], false);
        notes.add(
            after(9),
            "Turn to John 3, verse 16.",
            vec!["John 3:16".into()],
            true,
        );
        notes.add(after(70), "Amen.", vec!["John 3:16".into()], false);
        assert_eq!(
            notes.write_up().unwrap(),
            "What was said, Sunday 1 March 2026\n\nBible verses\n- John 3\n- John 3:16\n\n\
             10:00\nGood morning. Turn to John 3, verse 16.\n\n10:01\nAmen.\n"
        );
        assert_eq!(notes.latest(after(75), 10), ["Amen."]);

        notes.begin(after(600));
        assert!(notes.write_up().is_some());
        notes.begin(after(4 * 60 * 60));
        assert_eq!(notes.write_up(), None);
    }
}
