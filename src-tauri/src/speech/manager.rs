//! Live speech pipeline.
//!
//! Two threads, so sound is never lost while words are being worked out:
//!
//!   listener:    microphone buffer → 16 kHz → utterances, sound level events
//!   transcriber: utterance → words → `speech://transcript`,
//!                `content://detected`

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OpenFlags};
use tauri::{AppHandle, Emitter, Manager};
use tracing::{info, warn};

use crate::audio::{AudioBuffer, Resampler};
use crate::errors::AppError;
use crate::events::{self, DetectionEvent, SpeechLevelEvent};
use crate::models::content::{ContentDetector, DetectedContent, DetectionResult};
use crate::remote::LiveAction;
use crate::scripture::ScriptureReference;
use crate::state::AppState;

use super::notes::Notes;
use super::recognizer::{new_recognizer, SpeechRecognizer};
use super::vad::{Segmenter, SAMPLE_RATE};

/// How often the operator's sound meter moves.
const LEVEL_EVERY: Duration = Duration::from_millis(150);
/// No sound at all for this long means the microphone is not working.
const SILENT_AFTER: Duration = Duration::from_secs(4);
/// Below this there is no signal: even a quiet room is louder.
const NO_SIGNAL: f32 = 0.000_05;
/// A verse begun and then paused can be completed within this time …
const SAME_THOUGHT: Duration = Duration::from_secs(8);
/// … as long as both parts together are shorter than this.
const LONGEST_JOINED: Duration = Duration::from_secs(20);
/// A verse is not suggested again for its words this soon after it came up.
const STILL_KNOWN: Duration = Duration::from_secs(10 * 60);

/// In-memory state the UI can poll.
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechManagerState {
    pub listening: bool,
    /// A voice model was found, so words can be written down.
    pub model_found: bool,
    pub segments_seen: u64,
    pub transcripts_generated: u64,
    pub last_error: Option<String>,
}

/// The recognizer and the folder its model comes from.
struct Voice {
    recognizer: Box<dyn SpeechRecognizer>,
    model_dir: Option<PathBuf>,
}

impl Voice {
    fn load(&mut self) -> Result<(), AppError> {
        if self.recognizer.is_loaded() {
            return Ok(());
        }
        let dir = self.model_dir.as_ref().ok_or_else(|| {
            AppError::SpeechModelNotFound(
                "Selah's voice files are missing. Installing Selah again puts them back.".into(),
            )
        })?;
        let started = Instant::now();
        self.recognizer.load_model(&dir.to_string_lossy())?;
        info!(dir = %dir.display(), ms = started.elapsed().as_millis() as u64, "voice model ready");
        Ok(())
    }
}

/// Runs the listening threads.
pub struct SpeechManager {
    buffer: Arc<AudioBuffer>,
    voice: Arc<Mutex<Voice>>,
    running: Arc<AtomicBool>,
    workers: Mutex<Vec<JoinHandle<()>>>,
    state: Arc<Mutex<SpeechManagerState>>,
    notes: Notes,
    app: AppHandle,
}

impl SpeechManager {
    pub fn new(app: AppHandle, buffer: Arc<AudioBuffer>, model_dir: Option<PathBuf>) -> Self {
        let manager = Self {
            buffer,
            state: Arc::new(Mutex::new(SpeechManagerState {
                model_found: model_dir.is_some(),
                ..Default::default()
            })),
            voice: Arc::new(Mutex::new(Voice {
                recognizer: new_recognizer(),
                model_dir,
            })),
            running: Arc::new(AtomicBool::new(false)),
            workers: Mutex::new(Vec::new()),
            notes: Notes::default(),
            app,
        };
        manager.preload();
        manager
    }

    /// Opens the model in the background, so the first Listen is immediate.
    fn preload(&self) {
        let voice = self.voice.clone();
        thread::spawn(move || {
            if let Ok(mut voice) = voice.lock() {
                if let Err(err) = voice.load() {
                    warn!(error = %err, "voice model not ready");
                }
            }
        });
    }

    /// Switches to another model folder, from the next utterance on.
    pub fn use_model(&self, model_dir: Option<PathBuf>) -> Result<(), AppError> {
        {
            let mut voice = self.lock_voice()?;
            if voice.model_dir == model_dir {
                return Ok(());
            }
            voice.recognizer = new_recognizer();
            voice.model_dir = model_dir.clone();
        }
        if let Ok(mut state) = self.state.lock() {
            state.model_found = model_dir.is_some();
            state.last_error = None;
        }
        self.preload();
        Ok(())
    }

    /// Starts listening to the shared buffer, filled at `input_rate`.
    pub fn start(&self, input_rate: u32) -> Result<(), AppError> {
        if self.is_listening() {
            return Ok(());
        }
        // Listening without being able to write words down helps nobody, so
        // a model that does not open is an error here.
        self.lock_voice()?.load()?;
        let resampler = Resampler::new(input_rate, SAMPLE_RATE)?;
        self.buffer.clear();
        self.notes.begin(chrono::Local::now());
        self.running.store(true, Ordering::SeqCst);

        let (utterances, inbox) = mpsc::channel::<Vec<f32>>();
        let listener = {
            let (running, buffer, app) =
                (self.running.clone(), self.buffer.clone(), self.app.clone());
            move || listen(&running, &buffer, resampler, &app, &utterances)
        };
        let transcriber = {
            let (voice, state) = (self.voice.clone(), self.state.clone());
            let (notes, app) = (self.notes.clone(), self.app.clone());
            move || transcribe(&inbox, &voice, &state, &notes, &app)
        };
        let failed = |e| AppError::Internal(format!("failed to start listening: {e}"));
        let handles = vec![
            thread::Builder::new()
                .name("selah-listener".into())
                .spawn(listener)
                .map_err(failed)?,
            thread::Builder::new()
                .name("selah-transcriber".into())
                .spawn(transcriber)
                .map_err(failed)?,
        ];
        if let Ok(mut workers) = self.workers.lock() {
            *workers = handles;
        }

        if let Ok(mut state) = self.state.lock() {
            state.listening = true;
            state.last_error = None;
        }
        info!(input_rate, "listening started");
        let _ = self.app.emit(events::SPEECH_STARTED, ());
        Ok(())
    }

    /// Stops listening once what was already said has been written down.
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        let workers = self
            .workers
            .lock()
            .map(|mut w| std::mem::take(&mut *w))
            .unwrap_or_default();
        for worker in workers {
            let _ = worker.join();
        }
        if let Ok(mut state) = self.state.lock() {
            state.listening = false;
        }
        info!("listening stopped");
        let _ = self.app.emit(events::SPEECH_STOPPED, ());
    }

    pub fn is_listening(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn state(&self) -> SpeechManagerState {
        self.state.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// What was said since listening began.
    pub fn notes(&self) -> &Notes {
        &self.notes
    }

    fn lock_voice(&self) -> Result<std::sync::MutexGuard<'_, Voice>, AppError> {
        self.voice
            .lock()
            .map_err(|_| AppError::Internal("recognizer lock poisoned".to_string()))
    }
}

impl Drop for SpeechManager {
    fn drop(&mut self) {
        if self.is_listening() {
            self.stop();
        }
    }
}

/// Cuts the microphone's sound into utterances until told to stop.
fn listen(
    running: &AtomicBool,
    buffer: &AudioBuffer,
    mut resampler: Resampler,
    app: &AppHandle,
    utterances: &mpsc::Sender<Vec<f32>>,
) {
    let mut segmenter = Segmenter::default();
    let mut level = 0.0f32;
    let mut reported = Instant::now();
    let mut last_sound = Instant::now();

    while running.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(30));
        let chunk = buffer.drain();
        level = chunk.iter().fold(level, |max, s| max.max(s.abs()));
        if level > NO_SIGNAL {
            last_sound = Instant::now();
        }
        for utterance in segmenter.push(&resampler.process(&chunk)) {
            let _ = utterances.send(utterance);
        }
        if reported.elapsed() >= LEVEL_EVERY {
            let _ = app.emit(
                events::SPEECH_LEVEL,
                SpeechLevelEvent {
                    level: level.min(1.0),
                    speaking: segmenter.speaking(),
                    silent: last_sound.elapsed() >= SILENT_AFTER,
                },
            );
            level = 0.0;
            reported = Instant::now();
        }
    }
    if let Some(utterance) = segmenter.finish() {
        let _ = utterances.send(utterance);
    }
}

/// What was said last, kept while a verse may still be completed.
struct Heard {
    text: String,
    sound: Vec<f32>,
    at: Instant,
}

/// Turns utterances into words and looks for verses, until the listener ends.
fn transcribe(
    inbox: &mpsc::Receiver<Vec<f32>>,
    voice: &Mutex<Voice>,
    state: &Mutex<SpeechManagerState>,
    notes: &Notes,
    app: &AppHandle,
) {
    let mut previous: Option<Heard> = None;
    let mut quotes = Quotes::default();
    for mut sound in inbox {
        if let Ok(mut s) = state.lock() {
            s.segments_seen += 1;
        }
        // "John chapter three … verse sixteen": a few words on their own are
        // easily misheard, so both parts are listened to again as one.
        let last = previous.take();
        let before = last
            .as_ref()
            .filter(|b| b.at.elapsed() < SAME_THOUGHT + length_of(&sound))
            .filter(|b| length_of(&b.sound) + length_of(&sound) < LONGEST_JOINED)
            .filter(|b| is_unfinished(&b.text));
        if let Some(before) = before {
            sound = [before.sound.as_slice(), &sound].concat();
        }

        let result = match voice.lock() {
            Ok(mut voice) => voice.load().and_then(|()| {
                voice
                    .recognizer
                    .transcribe(&evened_out(&sound), SAMPLE_RATE)
            }),
            Err(_) => return,
        };
        let transcript = match result {
            Ok(transcript) => transcript,
            Err(err) => {
                warn!(error = %err, "transcription failed");
                if let Ok(mut s) = state.lock() {
                    s.last_error = Some(err.to_string());
                }
                let _ = app.emit(events::SPEECH_ERROR, err.to_string());
                continue;
            }
        };
        if let Ok(mut s) = state.lock() {
            s.transcripts_generated += 1;
            s.last_error = None;
        }
        let _ = app.emit(events::SPEECH_TRANSCRIPT, &transcript);

        let text = transcript.text.trim().to_string();
        let settings = app
            .state::<AppState>()
            .settings()
            .unwrap_or_default()
            .speech;
        if settings.commands {
            if let Some(action) = LiveAction::spoken(&text) {
                action.start(app);
            }
        }

        let mut results = new_verses(before.map(|b| b.text.as_str()), &text);
        for result in &results {
            if let DetectedContent::Scripture { reference } = &result.content {
                quotes.came_up(*reference);
            }
        }
        if settings.quotes && results.is_empty() {
            // A quotation often runs on over a pause.
            let earlier = last
                .as_ref()
                .filter(|l| before.is_none() && l.at.elapsed() < SAME_THOUGHT + length_of(&sound))
                .map_or("", |l| l.text.as_str());
            results.extend(quotes.find(app, &format!("{earlier} {text}")));
        }
        let labels = results.iter().map(|r| r.content.label()).collect();
        notes.add(chrono::Local::now(), &text, labels, before.is_some());
        // Pages showing captions look again.
        app.state::<AppState>().sharing.changed();
        if !results.is_empty() {
            let _ = app.emit(
                events::CONTENT_DETECTED,
                DetectionEvent {
                    source: format!("{:?}", transcript.source).to_lowercase(),
                    results,
                },
            );
        }
        previous = Some(Heard {
            text,
            sound,
            at: Instant::now(),
        });
    }
}

/// Looks for verses by their words, without holding up the rest of Selah: it
/// reads the library over a connection of its own.
#[derive(Default)]
struct Quotes {
    library: Option<Connection>,
    /// Verses that came up lately, by name or by their words.
    known: Vec<(ScriptureReference, Instant)>,
}

impl Quotes {
    fn came_up(&mut self, reference: ScriptureReference) {
        self.known.retain(|(_, at)| at.elapsed() < STILL_KNOWN);
        self.known.push((reference, Instant::now()));
    }

    fn is_known(&self, verse: &ScriptureReference) -> bool {
        self.known.iter().any(|(known, at)| {
            at.elapsed() < STILL_KNOWN
                && (known.book_id, known.chapter) == (verse.book_id, verse.chapter)
                && known.start_verse.map_or(true, |start| {
                    let end = known.end_verse.unwrap_or(start);
                    verse
                        .start_verse
                        .is_some_and(|v| (start..=end).contains(&v))
                })
        })
    }

    fn find(&mut self, app: &AppHandle, text: &str) -> Option<DetectionResult> {
        if self.library.is_none() {
            let path = &app.state::<AppState>().paths.db_path;
            self.library = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|err| warn!(error = %err, "quoted verses cannot be looked up"))
                .ok();
        }
        let verse = crate::bible::quotes::find_quote(self.library.as_ref()?, text)
            .map_err(|err| warn!(error = %err, "quoted verse not looked up"))
            .ok()??;
        if self.is_known(&verse) {
            return None;
        }
        self.came_up(verse);
        Some(DetectionResult {
            content: DetectedContent::Scripture { reference: verse },
            confidence: None,
            quoted: true,
        })
    }
}

fn length_of(sound: &[f32]) -> Duration {
    Duration::from_millis(sound.len() as u64 * 1000 / u64::from(SAMPLE_RATE))
}

fn verses(text: &str) -> Vec<DetectionResult> {
    ContentDetector
        .detect(text)
        .into_iter()
        .filter(|r| r.content.is_scripture())
        .collect()
}

/// Whether `text` stops partway through naming a verse, so that a chapter or
/// verse said next would complete it.
fn is_unfinished(text: &str) -> bool {
    let so_far = verses(text);
    [" verse 1", " 1 verse 1", " 1"].iter().any(|next| {
        verses(&format!("{text}{next}"))
            .iter()
            .any(|v| so_far.iter().all(|s| s.content != v.content))
    })
}

/// Verses named in `text`, without those already found in its first part.
fn new_verses(first_part: Option<&str>, text: &str) -> Vec<DetectionResult> {
    let known = first_part.map(verses).unwrap_or_default();
    verses(text)
        .into_iter()
        .filter(|v| known.iter().all(|k| k.content != v.content))
        .collect()
}

/// The sound at the loudness the model was trained on.
fn evened_out(sound: &[f32]) -> Vec<f32> {
    let peak = sound.iter().fold(0.0f32, |max, s| max.max(s.abs()));
    let gain = if peak > 0.0 {
        (0.5 / peak).clamp(1.0, 100.0)
    } else {
        1.0
    };
    sound.iter().map(|s| s * gain).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(first_part: Option<&str>, text: &str) -> Vec<String> {
        new_verses(first_part, text)
            .iter()
            .map(|r| r.content.label())
            .collect()
    }

    #[test]
    fn a_reference_left_hanging_is_recognized() {
        for text in [
            "Turn to John chapter 3.",
            "Turn with me to the book of Romans",
            "Look at John chapter 3, verse",
            "Psalm 23",
        ] {
            assert!(is_unfinished(text), "{text}");
        }
        for text in [
            "",
            "Turn to John chapter 3, verse 16.",
            "Psalm 23 is a song of trust.",
            "He never leaves us.",
        ] {
            assert!(!is_unfinished(text), "{text}");
        }
    }

    #[test]
    fn only_what_the_second_part_adds_is_suggested() {
        let first = Some("Turn to John chapter 3.");
        assert_eq!(
            named(first, "Turn to John chapter 3, verse 16."),
            ["John 3:16"]
        );
        assert!(named(first, "Turn to John chapter 3. Amen.").is_empty());
    }

    #[test]
    fn verses_are_found_as_the_voice_model_writes_them() {
        for (text, verse) in [
            (
                "In Philippians 4.13 we read, I can do all things.",
                "Philippians 4:13",
            ),
            ("Open to second Timothy, one seven.", "2 Timothy 1:7"),
            (
                "Paul writes in 1 Corinthians 13:4, \"That love is patient.\"",
                "1 Corinthians 13:4",
            ),
            (
                "Now go to Hebrews 11 verse 1. Faith is the substance",
                "Hebrews 11:1",
            ),
            (
                "Let us read from Romans chapter 8, verses 28 to 30.",
                "Romans 8:28-30",
            ),
            ("that is Psalm 23.", "Psalms 23"),
        ] {
            assert_eq!(named(None, text), [verse], "{text}");
        }
    }

    #[test]
    fn a_quiet_recording_is_made_louder_and_a_loud_one_left_alone() {
        assert!((evened_out(&[0.01, -0.02])[1] + 0.5).abs() < 1e-6);
        assert_eq!(evened_out(&[0.9, -0.6]), [0.9, -0.6]);
        assert_eq!(evened_out(&[0.0]), [0.0]);
    }
}
