//! Song domain types.
//!
//! A song is a title plus an ordered list of sections (verse, chorus, bridge…).
//! Selah presents one section at a time, exactly the way it presents one verse
//! of Scripture at a time, so a long song never has to be squeezed onto a
//! single screen.

use serde::{Deserialize, Serialize};

use crate::errors::AppError;

/// One section of a song.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSection {
    pub id: String,
    /// Optional label drawn above the words ("Verse 1", "Chorus").
    pub label: Option<String>,
    pub text: String,
    /// The same words in a second language.
    #[serde(default)]
    pub second: Option<String>,
    /// 1-based order within the song.
    pub position: i64,
}

/// A song in the library, with its sections in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    #[serde(default)]
    pub copyright: Option<String>,
    /// The song's number in SongSelect, reported to CCLI.
    #[serde(default)]
    pub ccli_number: Option<String>,
    /// 1-based section positions in the order they are sung, repeats included.
    /// Empty means straight through.
    #[serde(default)]
    pub order: Vec<u32>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<SongSection>,
}

/// What a caller supplies to create or replace a song.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongInput {
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub copyright: Option<String>,
    #[serde(default)]
    pub ccli_number: Option<String>,
    #[serde(default)]
    pub order: Vec<u32>,
    #[serde(default)]
    pub sections: Vec<SongSectionInput>,
}

/// A section supplied by the caller (no id — the store assigns one).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSectionInput {
    #[serde(default)]
    pub label: Option<String>,
    pub text: String,
    #[serde(default)]
    pub second: Option<String>,
}

impl From<&Song> for SongInput {
    fn from(song: &Song) -> Self {
        Self {
            title: song.title.clone(),
            author: song.author.clone(),
            copyright: song.copyright.clone(),
            ccli_number: song.ccli_number.clone(),
            order: song.order.clone(),
            sections: song
                .sections
                .iter()
                .map(|section| SongSectionInput {
                    label: section.label.clone(),
                    text: section.text.clone(),
                    second: section.second.clone(),
                })
                .collect(),
        }
    }
}

impl SongInput {
    /// Trims the input and rejects anything that would present badly.
    ///
    /// Blank sections are dropped rather than rejected: an operator who leaves
    /// an empty section row is tidying up, not making a mistake. A song with no
    /// words left, however, is a real error.
    pub fn normalized(self) -> Result<Self, AppError> {
        let title = self.title.trim().to_string();
        if title.is_empty() {
            return Err(AppError::InvalidConfiguration(
                "a song needs a title".to_string(),
            ));
        }

        let trimmed = |value: Option<String>| {
            value
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };

        // Where each section ends up once the blank ones are gone, so the order
        // keeps pointing at the same words.
        let mut kept = 0;
        let new_position: Vec<Option<u32>> = self
            .sections
            .iter()
            .map(|section| {
                (!section.text.trim().is_empty()).then(|| {
                    kept += 1;
                    kept
                })
            })
            .collect();
        let order: Vec<u32> = self
            .order
            .iter()
            .filter_map(|at| *new_position.get(at.checked_sub(1)? as usize)?)
            .collect();
        // Straight through is the same as no order, and keeps following edits.
        let order = if order.iter().copied().eq(1..=kept) {
            Vec::new()
        } else {
            order
        };

        let sections = self
            .sections
            .into_iter()
            .filter_map(|section| {
                let text = section.text.trim().to_string();
                if text.is_empty() {
                    return None;
                }
                Some(SongSectionInput {
                    label: section
                        .label
                        .map(|l| l.trim().to_string())
                        .filter(|l| !l.is_empty()),
                    text,
                    second: trimmed(section.second),
                })
            })
            .collect::<Vec<_>>();

        if sections.is_empty() {
            return Err(AppError::InvalidConfiguration(
                "a song needs at least one section with words".to_string(),
            ));
        }

        Ok(Self {
            title,
            author: trimmed(self.author),
            copyright: trimmed(self.copyright),
            ccli_number: trimmed(self.ccli_number),
            order,
            sections,
        })
    }
}

impl Song {
    /// The sections as they are sung.
    pub fn sung(&self) -> Vec<&SongSection> {
        let ordered: Vec<&SongSection> = self
            .order
            .iter()
            .filter_map(|at| self.sections.get((*at as usize).checked_sub(1)?))
            .collect();
        if ordered.is_empty() {
            self.sections.iter().collect()
        } else {
            ordered
        }
    }

    /// The small print a church has to show: who wrote it, who owns it, and the
    /// licence it is shown under. `None` when nothing is known.
    pub fn credit(&self, licence: Option<&str>) -> Option<String> {
        let mut parts = Vec::new();
        if self.copyright.is_some() || self.ccli_number.is_some() {
            parts.extend(self.author.clone());
        }
        if let Some(copyright) = &self.copyright {
            let marked = ["©", "(c)", "copyright", "public domain"]
                .iter()
                .any(|mark| copyright.to_lowercase().contains(mark));
            parts.push(if marked {
                copyright.clone()
            } else {
                format!("© {copyright}")
            });
        }
        if let Some(number) = &self.ccli_number {
            parts.push(format!("CCLI Song # {number}"));
            if let Some(licence) = licence.map(str::trim).filter(|l| !l.is_empty()) {
                parts.push(format!("CCLI Licence # {licence}"));
            }
        }
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(label: &str, text: &str) -> SongSectionInput {
        SongSectionInput {
            label: Some(label.to_string()),
            text: text.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn normalizing_trims_and_drops_blank_sections() {
        let input = SongInput {
            title: "  Amazing Grace  ".to_string(),
            author: Some("  John Newton ".to_string()),
            sections: vec![
                section("Verse 1", "  Amazing grace  "),
                // Dropped: a section with no words is not worth presenting.
                section("", "   "),
                SongSectionInput {
                    // Kept, but the whitespace-only label is dropped.
                    label: Some("   ".to_string()),
                    text: "  My chains are gone  ".to_string(),
                    ..Default::default()
                },
            ],
            // The chorus is third as typed; the blank second section goes, and
            // 9 never existed.
            order: vec![1, 3, 1, 2, 9],
            ..Default::default()
        }
        .normalized()
        .expect("should normalise");

        assert_eq!(input.title, "Amazing Grace");
        assert_eq!(input.author.as_deref(), Some("John Newton"));
        assert_eq!(input.sections.len(), 2);
        assert_eq!(input.sections[0].text, "Amazing grace");
        assert_eq!(input.sections[1].label, None);
        assert_eq!(input.sections[1].text, "My chains are gone");
        assert_eq!(input.order, [1, 2, 1]);
    }

    #[test]
    fn a_song_without_a_title_is_rejected() {
        let err = SongInput {
            title: "   ".to_string(),
            author: None,
            sections: vec![section("Verse 1", "words")],
            ..Default::default()
        }
        .normalized()
        .unwrap_err();
        assert!(err.to_string().contains("title"));
    }

    #[test]
    fn a_song_without_words_is_rejected() {
        let err = SongInput {
            title: "Untitled".to_string(),
            author: None,
            sections: vec![section("Verse 1", "  ")],
            ..Default::default()
        }
        .normalized()
        .unwrap_err();
        assert!(err.to_string().contains("section"));
    }

    #[test]
    fn credit_shows_what_is_known_and_nothing_else() {
        let mut song = Song {
            id: "1".into(),
            title: "Song".into(),
            author: Some("A Writer".into()),
            copyright: None,
            ccli_number: None,
            order: vec![],
            created_at: String::new(),
            updated_at: String::new(),
            sections: vec![],
        };
        assert_eq!(song.credit(Some("99")), None);
        song.copyright = Some("2001 A Publisher".into());
        assert_eq!(
            song.credit(Some("99")).unwrap(),
            "A Writer · © 2001 A Publisher"
        );
        song.copyright = Some("Public Domain".into());
        song.ccli_number = Some("123".into());
        assert_eq!(
            song.credit(Some("99")).unwrap(),
            "A Writer · Public Domain · CCLI Song # 123 · CCLI Licence # 99"
        );
    }
}
