//! Speech subsystem.
//!
//! Layout:
//!   microphone buffer → `vad` cuts it into utterances → `recognizer`
//!   (moonshine) turns them into words → `manager` runs it all live.

pub mod manager;
pub mod mock;
pub mod model;
pub mod notes;
pub mod recognizer;
pub mod transcript;
pub mod vad;

#[cfg(feature = "moonshine")]
pub mod moonshine;

pub use manager::{SpeechManager, SpeechManagerState};
pub use recognizer::SpeechRecognizer;
pub use transcript::{Transcript, TranscriptSegment, TranscriptSource};
