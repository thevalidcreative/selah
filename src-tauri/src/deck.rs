//! Bringing in slides made in other programs.
//!
//! A PDF is drawn page by page by the operator window, which keeps the pictures
//! in Selah's own folder. A PowerPoint file is first turned into a PDF by
//! PowerPoint or LibreOffice, whichever this computer has. With neither, the
//! words are read out of the file so there is still something to show.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use roxmltree::{Document, Node};
use serde::{Deserialize, Serialize};

use crate::errors::AppError;

/// Kinds of file that can be brought in.
pub const EXTENSIONS: &[&str] = &["pptx", "ppt", "odp", "pdf"];

/// Longest another program may take before Selah stops waiting for it.
const CONVERT_LIMIT: Duration = Duration::from_secs(180);

/// The words of one slide.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideWords {
    #[serde(default)]
    pub heading: Option<String>,
    pub text: String,
}

/// Turns a presentation into a PDF inside `folder`, or `None` when nothing on
/// this computer can.
pub fn to_pdf(file: &Path, folder: &Path) -> Option<PathBuf> {
    let pdf = folder.join("source.pdf");
    if cfg!(windows) && run(&mut powerpoint(file, &pdf)) && pdf.is_file() {
        return Some(pdf);
    }

    let written = folder.join(file.with_extension("pdf").file_name()?);
    let profile = folder.join("office");
    let converted = office_programs().iter().any(|program| {
        let mut command = Command::new(program);
        command
            // A profile of its own, so it works while the program is open.
            .arg(format!("-env:UserInstallation={}", file_url(&profile)))
            .args(["--headless", "--convert-to", "pdf", "--outdir"])
            .arg(folder)
            .arg(file);
        run(&mut command) && written.is_file()
    });
    let _ = std::fs::remove_dir_all(&profile);
    if !converted {
        return None;
    }
    std::fs::rename(&written, &pdf).ok()?;
    Some(pdf)
}

/// Asks an installed PowerPoint for the PDF. The paths travel as environment
/// variables, so a file name can never be read as a command.
fn powerpoint(file: &Path, pdf: &Path) -> Command {
    const SCRIPT: &str = "$ErrorActionPreference = 'Stop'; \
        $app = New-Object -ComObject PowerPoint.Application; \
        try { \
          $deck = $app.Presentations.Open($env:SELAH_DECK, -1, 0, 0); \
          $deck.SaveAs($env:SELAH_PDF, 32); $deck.Close() \
        } finally { if ($app.Presentations.Count -eq 0) { $app.Quit() } }";
    let mut command = Command::new("powershell");
    command
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("SELAH_DECK", file)
        .env("SELAH_PDF", pdf);
    command
}

/// Where LibreOffice is usually installed, most likely first.
fn office_programs() -> Vec<PathBuf> {
    let mut programs = vec![PathBuf::from("soffice"), PathBuf::from("libreoffice")];
    if cfg!(target_os = "macos") {
        programs.push("/Applications/LibreOffice.app/Contents/MacOS/soffice".into());
    } else if cfg!(windows) {
        for variable in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = std::env::var_os(variable) {
                programs.push(Path::new(&base).join("LibreOffice/program/soffice.exe"));
            }
        }
    }
    programs
}

fn file_url(path: &Path) -> String {
    tauri::Url::from_file_path(path)
        .map(|url| url.to_string())
        .unwrap_or_default()
}

/// Runs a program to the end. False when it is missing, fails or takes too long.
fn run(command: &mut Command) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Without this a console window flashes up over the service.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let child = command
        // An AppImage points this at its own libraries.
        .env_remove("LD_LIBRARY_PATH")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return false;
    };
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if started.elapsed() < CONVERT_LIMIT => {
                std::thread::sleep(Duration::from_millis(200));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// Reads the words out of a `.pptx`, one entry per slide that has any.
pub fn read_words(file: &Path) -> Result<Vec<SlideWords>, AppError> {
    let unreadable =
        || AppError::Presentation("this file could not be read; try saving it as a PDF".into());
    let source = std::fs::File::open(file).map_err(|_| unreadable())?;
    let mut archive = zip::ZipArchive::new(source).map_err(|_| unreadable())?;
    let mut part = |name: &str| -> Option<String> {
        let mut text = String::new();
        // A part is a page of text; more than this is not a real one.
        archive
            .by_name(name)
            .ok()?
            .take(20 * 1024 * 1024)
            .read_to_string(&mut text)
            .ok()?;
        Some(text)
    };

    let presentation = part("ppt/presentation.xml").ok_or_else(unreadable)?;
    let links = part("ppt/_rels/presentation.xml.rels").ok_or_else(unreadable)?;
    let presentation = Document::parse(&presentation).map_err(|_| unreadable())?;
    let links = Document::parse(&links).map_err(|_| unreadable())?;

    let names: Vec<String> = presentation
        .descendants()
        .filter(|n| n.tag_name().name() == "sldId")
        .filter_map(|n| {
            let id = n
                .attributes()
                .find(|a| a.name() == "id" && a.namespace().is_some())?
                .value();
            let target = links
                .descendants()
                .find(|link| link.attribute("Id") == Some(id))?
                .attribute("Target")?;
            Some(match target.strip_prefix('/') {
                Some(absolute) => absolute.to_string(),
                None => format!("ppt/{target}"),
            })
        })
        .collect();

    Ok(names
        .iter()
        .filter_map(|name| slide_words(&part(name)?))
        .collect())
}

fn slide_words(xml: &str) -> Option<SlideWords> {
    let document = Document::parse(xml).ok()?;
    if document.root_element().attribute("show") == Some("0") {
        return None;
    }
    let mut heading = None;
    let mut body = Vec::new();
    for words in document
        .descendants()
        .filter(|n| n.tag_name().name() == "txBody")
    {
        let role = words
            .parent()
            .and_then(|shape| {
                shape
                    .descendants()
                    .find(|n| n.tag_name().name() == "ph")
                    .and_then(|ph| ph.attribute("type"))
            })
            .unwrap_or_default();
        let text = paragraphs(words);
        match role {
            _ if text.is_empty() => {}
            "sldNum" | "dt" | "ftr" => {}
            "title" | "ctrTitle" if heading.is_none() => heading = Some(text.replace('\n', " ")),
            _ => body.push(text),
        }
    }
    let text = body.join("\n");
    (heading.is_some() || !text.is_empty()).then_some(SlideWords { heading, text })
}

fn paragraphs(body: Node<'_, '_>) -> String {
    let lines: Vec<String> = body
        .children()
        .filter(|n| n.tag_name().name() == "p")
        .map(|paragraph| {
            paragraph
                .descendants()
                .filter_map(|n| match n.tag_name().name() {
                    "t" => n.text(),
                    "br" => Some("\n"),
                    _ => None,
                })
                .collect::<String>()
        })
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines.join("\n").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slide_gives_its_heading_and_words() {
        let words = slide_words(
            r#"<p:sld xmlns:p="p" xmlns:a="a"><p:cSld><p:spTree>
            <p:sp><p:nvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr>
              <p:txBody><a:p><a:r><a:t>Hello </a:t></a:r><a:r><a:t>all</a:t></a:r></a:p></p:txBody></p:sp>
            <p:sp><p:txBody><a:p><a:r><a:t>One</a:t></a:r><a:br/><a:r><a:t>Two</a:t></a:r></a:p>
              <a:p/><a:p><a:r><a:t>Three</a:t></a:r></a:p></p:txBody></p:sp>
            <p:sp><p:nvSpPr><p:nvPr><p:ph type="sldNum"/></p:nvPr></p:nvSpPr>
              <p:txBody><a:p><a:r><a:t>7</a:t></a:r></a:p></p:txBody></p:sp>
            </p:spTree></p:cSld></p:sld>"#,
        )
        .unwrap();
        assert_eq!(words.heading.as_deref(), Some("Hello all"));
        assert_eq!(words.text, "One\nTwo\nThree");
    }

    #[test]
    fn hidden_and_empty_slides_are_left_out() {
        assert_eq!(slide_words(r#"<sld show="0"><t>x</t></sld>"#), None);
        assert_eq!(slide_words("<sld/>"), None);
    }

    #[test]
    fn a_file_that_is_not_a_presentation_says_so() {
        let file = std::env::temp_dir().join(format!("{}.pptx", uuid::Uuid::new_v4()));
        std::fs::write(&file, "not a zip").unwrap();
        let err = read_words(&file).unwrap_err();
        std::fs::remove_file(&file).unwrap();
        assert!(err.to_string().contains("PDF"));
    }

    #[test]
    fn a_program_that_is_not_installed_is_not_an_error() {
        assert!(!run(&mut Command::new("selah-no-such-program")));
    }
}
