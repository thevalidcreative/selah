//! Presentation engine.
//!
//! Holds what is on the projector and what comes next. Content itself (Bible
//! passages, media, text) comes from other modules; how the state moves lives
//! in [`super::state`].

use std::sync::Mutex;

use crate::errors::AppError;
use crate::models::presentation::PresentationState;

pub struct PresentationEngine {
    state: Mutex<PresentationState>,
}

impl Default for PresentationEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PresentationEngine {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(PresentationState::empty()),
        }
    }

    /// Changes the state and returns what `change` reports.
    pub fn update<T>(
        &self,
        change: impl FnOnce(&mut PresentationState) -> T,
    ) -> Result<T, AppError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| AppError::Internal("presentation state lock poisoned".to_string()))?;
        Ok(change(&mut state))
    }

    pub fn state(&self) -> PresentationState {
        self.state.lock().map(|g| g.clone()).unwrap_or_else(|_| {
            tracing::warn!("presentation state lock poisoned; returning empty state");
            PresentationState::empty()
        })
    }
}
