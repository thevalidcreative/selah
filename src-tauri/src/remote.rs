//! Changing slides from something other than the operator's mouse and
//! keyboard: a spoken command, a button box or a MIDI pedal.

use tauri::{AppHandle, Manager};

use crate::commands::presentation as live;
use crate::errors::AppError;
use crate::models::presentation::ScreenMode;
use crate::state::AppState;

/// The same actions the keys on the Live page have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveAction {
    Next,
    Previous,
    Black,
    Logo,
    Clear,
}

impl LiveAction {
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "next" => Self::Next,
            "previous" => Self::Previous,
            "black" => Self::Black,
            "logo" => Self::Logo,
            "clear" => Self::Clear,
            _ => return None,
        })
    }

    /// The command that ends `text`, spoken as a sentence of its own, such as
    /// "Next slide, please." A preacher who says "in the next verse we see"
    /// is not giving one.
    pub fn spoken(text: &str) -> Option<Self> {
        let last = text.split(['.', '!', '?']).map(str::trim);
        let last = last.filter(|sentence| !sentence.is_empty()).last()?;
        let words: Vec<String> = last
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !matches!(*word, "" | "please" | "the" | "a" | "one"))
            .map(str::to_string)
            .collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let (which, thing) = match words.as_slice() {
            [which, thing] => (which, thing),
            ["go" | "move" | "skip" | "on", "to", which, thing] => (which, thing),
            ["go", "back", "to", which, thing] => (which, thing),
            ["go", "back", "slide" | "verse"] => return Some(Self::Previous),
            _ => return None,
        };
        if !matches!(*thing, "slide" | "verse") {
            return None;
        }
        match *which {
            "next" => Some(Self::Next),
            "previous" | "last" => Some(Self::Previous),
            _ => None,
        }
    }

    /// Carries the action out, as the matching key on the Live page would.
    pub async fn run(self, app: AppHandle) -> Result<(), AppError> {
        let state = || app.state::<AppState>();
        let wanted = match self {
            Self::Next => {
                live::show_next_item(app.clone(), state()).await?;
                return Ok(());
            }
            Self::Previous => {
                live::show_previous_item(app.clone(), state()).await?;
                return Ok(());
            }
            Self::Black => ScreenMode::Black,
            Self::Logo => ScreenMode::Logo,
            Self::Clear => ScreenMode::Clear,
        };
        // Pressing Black while the screen is black brings the slide back.
        let mode = if state().presentation.state().mode == wanted {
            ScreenMode::Normal
        } else {
            wanted
        };
        live::set_screen_mode(mode, app.clone(), state()).await?;
        Ok(())
    }

    /// Carries the action out from a thread that has other things to do.
    pub fn start(self, app: &AppHandle) {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(err) = self.run(app).await {
                tracing::warn!(error = %err, action = ?self, "a remote action failed");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_sentence_of_its_own_is_a_command() {
        for (said, action) in [
            ("Next slide.", LiveAction::Next),
            ("Next slide, please!", LiveAction::Next),
            ("He loved them to the end. Next verse.", LiveAction::Next),
            ("Go to the next slide", LiveAction::Next),
            ("Previous slide.", LiveAction::Previous),
            ("Go back one slide.", LiveAction::Previous),
        ] {
            assert_eq!(LiveAction::spoken(said), Some(action), "{said}");
        }
        for said in [
            "",
            "In the next verse we see that he wept.",
            "The next verse says it all.",
            "Next Sunday.",
            "Next slide. And now let us pray.",
            "Look at the last verse.",
        ] {
            assert_eq!(LiveAction::spoken(said), None, "{said}");
        }
    }
}
