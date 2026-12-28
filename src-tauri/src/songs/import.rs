//! Reading songs written by other programs.
//!
//! Understood: plain text, SongSelect (`.txt` and `.usr`), OpenLyrics, OpenSong
//! and ChordPro. Chords are left out; the words, credits and the order the
//! song is sung in are kept.

use roxmltree::{Document, Node};

use super::models::{SongInput, SongSectionInput};

/// Reads one song file. The error is a sentence for the operator.
pub fn parse(file_name: &str, bytes: &[u8]) -> Result<SongInput, String> {
    let text = decode(bytes).replace("\r\n", "\n").replace('\r', "\n");
    let (stem, extension) = match file_name.rsplit_once('.') {
        Some((stem, extension)) => (stem, extension.to_lowercase()),
        None => (file_name, String::new()),
    };

    let song = if text.trim_start().starts_with('<') {
        xml(&text)?
    } else if text.contains("Type=SongSelect") {
        song_select_usr(&text)
    } else if ["cho", "crd", "chopro", "chordpro", "pro"].contains(&extension.as_str())
        || text.contains("{title:")
        || text.contains("{t:")
    {
        chord_pro(&text)
    } else if text.contains('\0') || text.contains('\u{fffd}') {
        return Err("this is not a song file Selah can read".to_string());
    } else {
        plain(&text, stem)
    };

    SongInput {
        title: if song.title.trim().is_empty() {
            stem.to_string()
        } else {
            song.title
        },
        ..song
    }
    .normalized()
    .map_err(|_| "there are no words in it".to_string())
}

/// Text in whichever encoding the other program used.
fn decode(bytes: &[u8]) -> String {
    let utf16 = |bytes: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|pair| unit([pair[0], pair[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => match std::str::from_utf8(bytes) {
            Ok(text) => text.to_string(),
            Err(_) => bytes.iter().map(|byte| windows_1252(*byte)).collect(),
        },
    }
}

/// Older Windows programs write curly quotes and dashes in this range.
fn windows_1252(byte: u8) -> char {
    match byte {
        0x85 => '…',
        0x91 => '‘',
        0x92 => '’',
        0x93 => '“',
        0x94 => '”',
        0x96 => '–',
        0x97 => '—',
        other => other as char,
    }
}

/// Collects sections, noticing when one is sung again.
#[derive(Default)]
struct Builder {
    sections: Vec<SongSectionInput>,
    order: Vec<u32>,
}

impl Builder {
    fn add(&mut self, label: &str, text: &str) {
        let text = text.trim_matches('\n').trim_end();
        let label = if label.is_empty() {
            let verses = self
                .sections
                .iter()
                .filter(|s| s.label.as_deref().is_some_and(|l| l.starts_with("Verse")));
            format!("Verse {}", verses.count() + 1)
        } else {
            label.to_string()
        };
        let again = self.sections.iter().position(|section| {
            section.label.as_deref() == Some(&label)
                && (text.trim().is_empty() || section.text == text)
        });
        match again {
            Some(at) => self.order.push(at as u32 + 1),
            None if text.trim().is_empty() => {}
            None => {
                self.sections.push(SongSectionInput {
                    label: Some(label),
                    text: text.to_string(),
                    second: None,
                });
                self.order.push(self.sections.len() as u32);
            }
        }
    }

    /// Uses an order written as codes or labels, such as `V1 C V2 C`.
    fn set_order(&mut self, codes: &str) {
        let order: Vec<u32> = codes
            .split([' ', ','])
            .filter_map(|code| {
                let wanted = label_for(code)?;
                self.sections
                    .iter()
                    .position(|section| {
                        section
                            .label
                            .as_deref()
                            .is_some_and(|label| label == wanted || label == format!("{wanted} 1"))
                    })
                    .map(|at| at as u32 + 1)
            })
            .collect();
        if !order.is_empty() {
            self.order = order;
        }
    }

    fn into_song(self, title: &str) -> SongInput {
        SongInput {
            title: title.trim().to_string(),
            sections: self.sections,
            order: self.order,
            ..Default::default()
        }
    }
}

/// `v1`, `C`, `[Chorus 2]`, `Verse 1:` … as the label Selah uses, or `None`
/// when the words are not the name of a section.
fn label_for(name: &str) -> Option<String> {
    let name = name
        .trim()
        .trim_start_matches(['[', '('])
        .trim_end_matches([']', ')', ':'])
        .trim()
        .to_lowercase();
    let letters = name
        .trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ' || c == '.')
        .to_string();
    let number: String = name[letters.len()..]
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    let word = match letters.as_str() {
        "v" | "verse" => "Verse",
        "c" | "chorus" | "refrain" => "Chorus",
        "b" | "bridge" => "Bridge",
        "p" | "pre-chorus" | "prechorus" | "pre chorus" => "Pre-Chorus",
        "t" | "tag" => "Tag",
        "e" | "ending" | "outro" | "o" => "Ending",
        "i" | "intro" => "Intro",
        "misc" | "vamp" | "interlude" => "Interlude",
        _ => return None,
    };
    Some(if number.is_empty() {
        word.to_string()
    } else {
        format!("{word} {number}")
    })
}

/// A heading on a line of its own. A single letter there is a word being sung.
fn heading(line: &str) -> Option<String> {
    let bare = line.trim().trim_matches(['[', ']', '(', ')', ':']);
    let bracketed = line.trim().starts_with('[');
    if bare.trim_end_matches(|c: char| c.is_ascii_digit()).len() < 3 && !bracketed {
        return None;
    }
    label_for(line)
}

/// Plain text, including what SongSelect gives: a title, sections separated by
/// blank lines, and the credits at the end.
fn plain(text: &str, file_stem: &str) -> SongInput {
    let mut blocks: Vec<Vec<&str>> = vec![Vec::new()];
    for line in text.lines().map(str::trim_end) {
        if line.trim().is_empty() {
            if !blocks[blocks.len() - 1].is_empty() {
                blocks.push(Vec::new());
            }
        } else {
            let last = blocks.len() - 1;
            blocks[last].push(line);
        }
    }
    blocks.retain(|block| !block.is_empty());

    let mut credits = SongInput::default();
    if let Some(at) = blocks.iter().position(|block| {
        block
            .iter()
            .any(|line| line.trim().to_lowercase().starts_with("ccli song"))
    }) {
        for line in blocks.split_off(at).into_iter().flatten() {
            read_credit(line.trim(), &mut credits);
        }
    }

    // A lone first line is the title, unless it is already a heading.
    let mut title = file_stem.to_string();
    if blocks.len() > 1 && blocks[0].len() == 1 && heading(blocks[0][0]).is_none() {
        title = blocks.remove(0)[0].trim().to_string();
    }

    let mut song = Builder::default();
    let has_headings = blocks.iter().flatten().any(|line| heading(line).is_some());
    if has_headings {
        let mut label = String::new();
        let mut words: Vec<&str> = Vec::new();
        let mut started = false;
        for line in blocks.into_iter().flatten() {
            if let Some(next) = heading(line) {
                if started {
                    song.add(&label, &words.join("\n"));
                }
                label = next;
                words.clear();
            } else {
                words.push(line.trim());
            }
            started = true;
        }
        song.add(&label, &words.join("\n"));
    } else {
        for block in blocks {
            let words: Vec<&str> = block.iter().map(|line| line.trim()).collect();
            song.add("", &words.join("\n"));
        }
    }

    SongInput {
        author: credits.author,
        copyright: credits.copyright,
        ccli_number: credits.ccli_number,
        ..song.into_song(&title)
    }
}

/// One line of the credits SongSelect prints under a song.
fn read_credit(line: &str, credits: &mut SongInput) {
    let lower = line.to_lowercase();
    if lower.starts_with("ccli song") {
        credits.ccli_number = Some(line.chars().filter(char::is_ascii_digit).collect());
    } else if lower.contains('©') || lower.starts_with("copyright") || lower == "public domain" {
        credits.copyright = Some(line.to_string());
    } else if credits.author.is_none()
        && !lower.starts_with("ccli")
        && !lower.starts_with("for use")
        && !lower.starts_with("note:")
        && !lower.contains("all rights")
        && !lower.contains("www.")
    {
        credits.author = Some(line.replace(" | ", ", "));
    }
}

/// SongSelect's own import file: `Key=value` lines, with `/t` between sections
/// and `/n` between lines.
fn song_select_usr(text: &str) -> SongInput {
    let value = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
            .unwrap_or_default()
            .trim()
    };
    let list = |value: &str| value.replace(" | ", ", ").replace('|', ", ");
    let mut song = Builder::default();
    for (label, words) in value("Fields").split("/t").zip(value("Words").split("/t")) {
        let label = label.trim();
        let label = label_for(label).unwrap_or_else(|| label.to_string());
        let lines: Vec<&str> = words.split("/n").map(str::trim).collect();
        song.add(&label, lines.join("\n").trim());
    }
    let number = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("[S A")?.strip_suffix(']'));
    SongInput {
        author: Some(list(value("Author"))),
        copyright: Some(list(value("Copyright"))),
        ccli_number: number.map(str::to_string),
        ..song.into_song(value("Title"))
    }
}

/// ChordPro: words with `[chords]` in them and `{directives}` around them.
fn chord_pro(text: &str) -> SongInput {
    let mut song = Builder::default();
    let mut title = String::new();
    let mut credits = SongInput::default();
    let mut label = String::new();
    let mut words: Vec<String> = Vec::new();

    for line in text.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        }
        let directive = line.strip_prefix('{').and_then(|l| l.strip_suffix('}'));
        let Some(directive) = directive else {
            let line = without_chords(line);
            if !line.is_empty() {
                words.push(line);
            } else if label.is_empty() && !words.is_empty() {
                song.add("", &words.join("\n"));
                words.clear();
            }
            continue;
        };
        let (name, value) = directive.split_once(':').unwrap_or((directive, ""));
        let value = value.trim();
        let starts = match name.trim().to_lowercase().as_str() {
            "title" | "t" => {
                title = value.to_string();
                None
            }
            "artist" | "composer" | "lyricist" => {
                credits.author = credits.author.or_else(|| Some(value.to_string()));
                None
            }
            "copyright" => {
                credits.copyright = Some(value.to_string());
                None
            }
            "ccli" => {
                credits.ccli_number = Some(value.to_string());
                None
            }
            "start_of_chorus" | "soc" | "chorus" => {
                Some(label_for(value).unwrap_or_else(|| "Chorus".to_string()))
            }
            "start_of_bridge" | "sob" => {
                Some(label_for(value).unwrap_or_else(|| "Bridge".to_string()))
            }
            "start_of_verse" | "sov" => Some(label_for(value).unwrap_or_default()),
            "end_of_chorus" | "eoc" | "end_of_bridge" | "eob" | "end_of_verse" | "eov" => {
                Some(String::new())
            }
            "comment" | "c" => heading(value),
            _ => None,
        };
        if let Some(next) = starts {
            if !words.is_empty() {
                song.add(&label, &words.join("\n"));
                words.clear();
            }
            label = next;
            if name.trim().eq_ignore_ascii_case("chorus") {
                song.add(&label, "");
                label.clear();
            }
        }
    }
    if !words.is_empty() {
        song.add(&label, &words.join("\n"));
    }
    SongInput {
        author: credits.author,
        copyright: credits.copyright,
        ccli_number: credits.ccli_number,
        ..song.into_song(&title)
    }
}

fn without_chords(line: &str) -> String {
    let mut words = String::new();
    let mut in_chord = false;
    for c in line.chars() {
        match c {
            '[' => in_chord = true,
            ']' => in_chord = false,
            c if !in_chord => words.push(c),
            _ => {}
        }
    }
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn xml(text: &str) -> Result<SongInput, String> {
    let document = Document::parse(text).map_err(|_| "the file is damaged".to_string())?;
    let root = document.root_element();
    if root.tag_name().name() != "song" {
        return Err("this is not a song file Selah can read".to_string());
    }
    Ok(match child(root, "properties") {
        Some(properties) => open_lyrics(root, properties),
        None => open_song(root),
    })
}

fn child<'a>(node: Node<'a, 'a>, name: &str) -> Option<Node<'a, 'a>> {
    node.children().find(|n| n.tag_name().name() == name)
}

fn child_text(node: Node<'_, '_>, name: &str) -> Option<String> {
    node.children()
        .find(|n| n.tag_name().name() == name)
        .and_then(|n| n.text())
        .map(str::to_string)
}

fn open_lyrics(root: Node<'_, '_>, properties: Node<'_, '_>) -> SongInput {
    let all = |name: &str| -> Vec<String> {
        properties
            .descendants()
            .filter(|n| n.tag_name().name() == name)
            .filter_map(|n| n.text())
            .map(|t| t.trim().to_string())
            .collect()
    };
    let verses: Vec<_> = root
        .descendants()
        .filter(|n| n.tag_name().name() == "verse" && n.attribute("name").is_some())
        .collect();
    // A song can carry its translations; the first language is the one sung.
    let language = verses.first().and_then(|v| v.attribute("lang"));
    let mut song = Builder::default();
    for verse in verses.iter().filter(|v| v.attribute("lang") == language) {
        let name = verse.attribute("name").unwrap_or_default();
        let lines: Vec<String> = verse
            .children()
            .filter(|n| n.tag_name().name() == "lines")
            .map(|lines| {
                let mut words = String::new();
                for node in lines.descendants() {
                    if node.tag_name().name() == "br" {
                        words.push('\n');
                    } else if node.is_text()
                        && !node.ancestors().any(|a| a.tag_name().name() == "comment")
                    {
                        // Line breaks in the file itself are only layout.
                        words.push_str(&node.text().unwrap_or_default().replace('\n', " "));
                    }
                }
                let tidy: Vec<String> = words
                    .lines()
                    .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
                    .collect();
                tidy.join("\n")
            })
            .collect();
        song.add(
            &label_for(name).unwrap_or_else(|| name.to_string()),
            &lines.join("\n"),
        );
    }
    song.set_order(all("verseOrder").first().map_or("", String::as_str));
    SongInput {
        author: Some(all("author").join(", ")),
        copyright: all("copyright").into_iter().next(),
        ccli_number: all("ccliNo").into_iter().next(),
        ..song.into_song(all("title").first().map_or("", String::as_str))
    }
}

fn open_song(root: Node<'_, '_>) -> SongInput {
    let lyrics = child_text(root, "lyrics").unwrap_or_default();
    // Words per section. `[V]` can hold several verses at once, each line
    // starting with the number of the verse it belongs to.
    let mut sections: Vec<(String, Vec<String>)> = Vec::new();
    let mut label = String::new();
    for line in lyrics.lines() {
        if let Some(name) = line
            .trim()
            .strip_prefix('[')
            .and_then(|l| l.strip_suffix(']'))
        {
            label = label_for(name).unwrap_or_else(|| name.to_string());
            sections.push((label.clone(), Vec::new()));
            continue;
        }
        // Chords, comments and page breaks.
        if line.starts_with(['.', ';', '|', '-']) || line.trim().is_empty() {
            continue;
        }
        let first = line.chars().next().filter(char::is_ascii_digit);
        let target = match first {
            Some(number) => format!("{label} {number}"),
            None => label.clone(),
        };
        let words = line.trim_start_matches(|c: char| c.is_ascii_digit());
        // `_` and `|` only line words up with chords.
        let words = words.replace(['_', '|'], "");
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        match sections.iter_mut().rev().find(|(name, _)| *name == target) {
            Some((_, lines)) => lines.push(words),
            None => sections.push((target, vec![words])),
        }
    }
    let mut song = Builder::default();
    for (label, lines) in sections {
        song.add(&label, &lines.join("\n"));
    }
    song.set_order(&child_text(root, "presentation").unwrap_or_default());
    SongInput {
        author: child_text(root, "author"),
        copyright: child_text(root, "copyright"),
        ccli_number: child_text(root, "ccli"),
        ..song.into_song(&child_text(root, "title").unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(song: &SongInput) -> Vec<&str> {
        song.sections
            .iter()
            .filter_map(|s| s.label.as_deref())
            .collect()
    }

    #[test]
    fn song_select_text_keeps_the_credits_out_of_the_words() {
        let song = parse(
            "song.txt",
            "My Song\n\nVerse 1\nLine one\nLine two\n\nChorus\nSing it\n\nVerse 2\nMore words\n\n\
             A Writer | B Writer\nCCLI Song # 1234567\n© 2001 A Publisher\n\
             For use solely with the SongSelect Terms of Use. All rights reserved. www.ccli.com\n\
             CCLI License # 999\n"
                .as_bytes(),
        )
        .unwrap();
        assert_eq!(song.title, "My Song");
        assert_eq!(labels(&song), ["Verse 1", "Chorus", "Verse 2"]);
        assert_eq!(song.sections[0].text, "Line one\nLine two");
        assert_eq!(song.author.as_deref(), Some("A Writer, B Writer"));
        assert_eq!(song.copyright.as_deref(), Some("© 2001 A Publisher"));
        assert_eq!(song.ccli_number.as_deref(), Some("1234567"));
        assert!(song.order.is_empty());
    }

    #[test]
    fn plain_words_become_verses_named_after_the_file() {
        let song = parse("Old Hymn.txt", b"One\nTwo\n\nThree\nFour\n").unwrap();
        assert_eq!(song.title, "Old Hymn");
        assert_eq!(labels(&song), ["Verse 1", "Verse 2"]);
    }

    #[test]
    fn a_repeated_heading_becomes_the_order() {
        let song = parse(
            "x.txt",
            b"T\n\nVerse 1\na\n\nChorus\nb\n\nVerse 2\nc\n\nChorus\n",
        )
        .unwrap();
        assert_eq!(song.sections.len(), 3);
        assert_eq!(song.order, [1, 2, 3, 2]);
    }

    #[test]
    fn a_short_sung_line_is_not_a_heading() {
        let song = parse("x.txt", b"T\n\nO\nI\nCome\n").unwrap();
        assert_eq!(song.sections[0].text, "O\nI\nCome");
    }

    #[test]
    fn usr_files() {
        let song = parse(
            "x.usr",
            b"[File]\nType=SongSelect Import File\n[S A55]\nTitle=My Song\nAuthor=A | B\n\
              Copyright=2001 P\nFields=Verse 1/tChorus 1\nWords=one/ntwo/tthree\n",
        )
        .unwrap();
        assert_eq!(labels(&song), ["Verse 1", "Chorus 1"]);
        assert_eq!(song.sections[0].text, "one\ntwo");
        assert_eq!(song.ccli_number.as_deref(), Some("55"));
        assert_eq!(song.author.as_deref(), Some("A, B"));
    }

    #[test]
    fn chord_pro_leaves_out_the_chords() {
        let song = parse(
            "x.cho",
            b"{title: My Song}\n{artist: A}\n{ccli: 7}\n[G]Sing a [D]new song\n\n\
              {soc}\nHalle[C]lujah\n{eoc}\n\nSecond [G]verse\n{chorus}\n",
        )
        .unwrap();
        assert_eq!(song.title, "My Song");
        assert_eq!(labels(&song), ["Verse 1", "Chorus", "Verse 2"]);
        assert_eq!(song.sections[0].text, "Sing a new song");
        assert_eq!(song.sections[1].text, "Hallelujah");
        assert_eq!(song.order, [1, 2, 3, 2]);
    }

    #[test]
    fn open_lyrics_with_order_and_chords() {
        let song = parse(
            "x.xml",
            r#"<?xml version="1.0"?><song xmlns="http://openlyrics.info/namespace/2009/song">
            <properties><titles><title>My Song</title></titles>
            <authors><author>A</author><author>B</author></authors>
            <copyright>2001 P</copyright><ccliNo>42</ccliNo><verseOrder>v1 c v1</verseOrder>
            </properties><lyrics>
            <verse name="v1" lang="en"><lines><chord name="G"/>One <br/>
              two</lines></verse>
            <verse name="v1" lang="fr"><lines>Un</lines></verse>
            <verse name="c" lang="en"><lines>Three</lines></verse>
            </lyrics></song>"#
                .as_bytes(),
        )
        .unwrap();
        assert_eq!(labels(&song), ["Verse 1", "Chorus"]);
        assert_eq!(song.sections[0].text, "One\ntwo");
        assert_eq!(song.order, [1, 2, 1]);
        assert_eq!(song.author.as_deref(), Some("A, B"));
        assert_eq!(song.ccli_number.as_deref(), Some("42"));
    }

    #[test]
    fn open_song_with_verses_written_together() {
        let song = parse(
            "My Song",
            b"<?xml version=\"1.0\"?><song><title>My Song</title><author>A</author>\
              <presentation>V1 C V2 C</presentation><lyrics>[V]\n.G   D\n1One_ line\n2Two line\n\
              1More one\n[C]\n Sing\n</lyrics></song>",
        )
        .unwrap();
        assert_eq!(labels(&song), ["Verse 1", "Verse 2", "Chorus"]);
        assert_eq!(song.sections[0].text, "One line\nMore one");
        assert_eq!(song.order, [1, 3, 2, 3]);
    }

    #[test]
    fn old_windows_and_utf16_files_are_readable() {
        let song = parse("x.txt", b"T\n\nHe\x92s good\n").unwrap();
        assert_eq!(song.sections[0].text, "He’s good");
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend("T\n\nÉl\n".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(parse("x.txt", &bytes).unwrap().sections[0].text, "Él");
    }

    #[test]
    fn files_that_are_not_songs_are_refused() {
        assert!(parse("x.xml", b"<html><body/></html>").is_err());
        assert!(parse("x.txt", b"").is_err());
        assert!(parse("x.png", b"\x89PNG\0\0\0").is_err());
    }
}
