//! MIDI pedals and pads that change slides.
//!
//! Every MIDI device that is plugged in is listened to, so there is nothing to
//! choose: a button is taught what it does by pressing it once in Settings.

use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use midir::{Ignore, MidiInput, MidiInputConnection};
use tauri::{AppHandle, Emitter};

use crate::events::MIDI_HEARD;
use crate::models::settings::MidiSettings;
use crate::remote::LiveAction;

/// How often newly plugged-in devices are looked for.
const LOOK_AGAIN: Duration = Duration::from_secs(3);

pub struct Midi {
    settings: Arc<Mutex<MidiSettings>>,
    /// Tells the listening thread whether to be on.
    switch: Sender<bool>,
}

impl Midi {
    pub fn new(app: AppHandle) -> Self {
        let settings = Arc::<Mutex<MidiSettings>>::default();
        let (switch, switched) = channel();
        let heard = {
            let settings = settings.clone();
            move |message: &[u8]| {
                let Some(signal) = signal(message) else {
                    return;
                };
                let _ = app.emit(MIDI_HEARD, &signal);
                let settings = settings.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(action) = action_for(&settings, &signal) {
                    action.start(&app);
                }
            }
        };
        std::thread::spawn(move || listen(&switched, &heard));
        Self { settings, switch }
    }

    pub fn apply(&self, settings: &MidiSettings) {
        *self.settings.lock().unwrap_or_else(PoisonError::into_inner) = settings.clone();
        let _ = self.switch.send(settings.on);
    }

    /// Listens before the choice is saved, so buttons can be taught.
    pub fn open(&self) {
        let _ = self.switch.send(true);
    }
}

fn listen<F>(switched: &Receiver<bool>, heard: &F)
where
    F: Fn(&[u8]) + Clone + Send + 'static,
{
    let mut open: HashMap<String, MidiInputConnection<()>> = HashMap::new();
    let mut on = false;
    loop {
        // Asleep for good until it is turned on.
        let news = if on {
            switched.recv_timeout(LOOK_AGAIN)
        } else {
            switched.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match news {
            Ok(wanted) => on = wanted,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if !on {
            open.clear();
        } else if let Err(err) = follow_devices(&mut open, heard) {
            tracing::debug!(error = %err, "MIDI devices could not be read");
        }
    }
}

/// Opens devices that were plugged in and lets go of those that are gone.
fn follow_devices<F>(
    open: &mut HashMap<String, MidiInputConnection<()>>,
    heard: &F,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: Fn(&[u8]) + Clone + Send + 'static,
{
    let input = MidiInput::new("Selah")?;
    let ports = input.ports();
    let ids: Vec<String> = ports.iter().map(|port| port.id()).collect();
    open.retain(|id, _| ids.contains(id));
    for port in ports {
        let id = port.id();
        if open.contains_key(&id) {
            continue;
        }
        let mut input = MidiInput::new("Selah")?;
        // Clock ticks and the like would only keep it busy.
        input.ignore(Ignore::All);
        let heard = heard.clone();
        match input.connect(
            &port,
            "selah-buttons",
            move |_, message, _| heard(message),
            (),
        ) {
            Ok(connection) => {
                tracing::info!("a MIDI device is connected");
                open.insert(id, connection);
            }
            // Another program can be holding it; it is tried again.
            Err(err) => tracing::debug!(error = %err, "a MIDI device could not be opened"),
        }
    }
    Ok(())
}

/// A name for the button that was pressed, or `None` when one was let go.
fn signal(message: &[u8]) -> Option<String> {
    let (status, number) = (*message.first()?, *message.get(1)?);
    let value = message.get(2).copied().unwrap_or(0);
    let kind = match status & 0xF0 {
        0x90 if value > 0 => "Note",
        // A pedal sends a high value when pressed and a low one after.
        0xB0 if value >= 64 => "Control",
        0xC0 => "Program",
        _ => return None,
    };
    Some(format!("{kind} {number}, channel {}", (status & 0x0F) + 1))
}

fn action_for(settings: &MidiSettings, signal: &str) -> Option<LiveAction> {
    if !settings.on {
        return None;
    }
    let taught = settings
        .buttons
        .iter()
        .find(|(_, taught)| *taught == signal);
    LiveAction::named(taught?.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_counts_once() {
        assert_eq!(
            signal(&[0x90, 60, 100]).as_deref(),
            Some("Note 60, channel 1")
        );
        assert_eq!(
            signal(&[0xB1, 64, 127]).as_deref(),
            Some("Control 64, channel 2")
        );
        assert_eq!(signal(&[0xC0, 5]).as_deref(), Some("Program 5, channel 1"));
        // Letting go, in the two ways devices say it, and noise.
        for message in [
            &[0x90, 60, 0][..],
            &[0x80, 60, 64],
            &[0xB1, 64, 0],
            &[0xF8],
            &[],
        ] {
            assert_eq!(signal(message), None, "{message:?}");
        }
    }

    #[test]
    fn a_taught_button_does_its_action_only_while_on() {
        let mut settings = MidiSettings {
            on: true,
            buttons: [("next".to_string(), "Note 60, channel 1".to_string())].into(),
        };
        let pressed = |settings: &MidiSettings| action_for(settings, "Note 60, channel 1");
        assert_eq!(pressed(&settings), Some(LiveAction::Next));
        assert_eq!(action_for(&settings, "Note 61, channel 1"), None);
        settings.on = false;
        assert_eq!(pressed(&settings), None);
    }
}
