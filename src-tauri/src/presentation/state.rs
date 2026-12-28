//! Presentation state manipulators.
//!
//! The state struct itself lives in `models::presentation` so it can be
//! serialized and shared; the state-transition logic lives here.

use crate::models::presentation::{
    ContentPayload, PresentationItem, PresentationState, ScreenMode,
};

impl PresentationState {
    pub fn empty() -> Self {
        Self {
            current: None,
            queue: Vec::new(),
            history: Vec::new(),
            mode: ScreenMode::Normal,
            plan_id: None,
            plan_slides: Vec::new(),
            shown_at: 0,
            message: None,
            stage: Default::default(),
            countdown_starts: Default::default(),
        }
    }

    /// Notes when the current item went up. `again` is true when it was already
    /// on the screen and chosen once more, which starts a countdown afresh.
    fn mark_shown(&mut self, again: bool) {
        self.mark_shown_at(chrono::Utc::now().timestamp_millis(), again);
    }

    fn mark_shown_at(&mut self, now: i64, again: bool) {
        self.shown_at = now;
        let Some(item) = &self.current else {
            return;
        };
        if let ContentPayload::Countdown {
            seconds: Some(seconds),
            until: None,
            ..
        } = &item.payload
        {
            let started = self.countdown_starts.get(&item.id).copied();
            match started {
                Some(start) if !again && now < start + i64::from(*seconds) * 1000 => {
                    self.shown_at = start;
                }
                _ => {
                    self.countdown_starts.insert(item.id.clone(), now);
                }
            }
        }
    }

    /// When the countdown on the screen reaches zero, if it then moves on by
    /// itself.
    pub fn moves_on_at(&self) -> Option<i64> {
        let ContentPayload::Countdown {
            seconds,
            until,
            then_next: true,
            ..
        } = &self.current.as_ref()?.payload
        else {
            return None;
        };
        match until {
            Some(time) => time_of_day(time, self.shown_at),
            None => Some(self.shown_at + i64::from(seconds.unwrap_or(0)) * 1000),
        }
    }

    /// Moves on from a countdown that has reached zero. Does nothing if the
    /// operator has already moved on or has covered the screen.
    pub fn finish_countdown(&mut self, item_id: &str) -> bool {
        let finished = self.mode == ScreenMode::Normal
            && self.current.as_ref().is_some_and(|item| {
                item.id == item_id
                    && matches!(
                        item.payload,
                        ContentPayload::Countdown {
                            then_next: true,
                            ..
                        }
                    )
            });
        finished && self.show_next()
    }

    /// Sets the current (projected) item, pushing the previous one onto the
    /// history stack. Showing something always brings the screen back.
    pub fn set_current(&mut self, item: PresentationItem) {
        if let Some(previous) = self.current.take() {
            self.history.push(previous);
        }
        self.current = Some(item);
        self.mode = ScreenMode::Normal;
        self.mark_shown(false);
    }

    pub fn clear(&mut self) {
        if let Some(previous) = self.current.take() {
            self.history.push(previous);
        }
    }

    /// Shows the next queued item, if any.
    pub fn show_next(&mut self) -> bool {
        if self.queue.is_empty() {
            return false;
        }
        let next = self.queue.remove(0);
        self.set_current(next);
        true
    }

    /// Goes back to the most recent item in history, if any.
    pub fn show_previous(&mut self) -> bool {
        let Some(previous) = self.history.pop() else {
            return false;
        };
        // The currently projected item, when present, moves to the front of
        // the queue so it can be returned to with Next.
        if let Some(current) = self.current.take() {
            self.queue.insert(0, current);
        }
        self.current = Some(previous);
        self.mode = ScreenMode::Normal;
        self.mark_shown(false);
        true
    }

    /// Shows slide `index` of a plan; Next and Back then walk the whole plan.
    pub fn start_plan(
        &mut self,
        plan_id: &str,
        mut slides: Vec<PresentationItem>,
        index: usize,
    ) -> bool {
        if index >= slides.len() {
            return false;
        }
        self.plan_id = Some(plan_id.to_string());
        self.plan_slides = slides.iter().map(|slide| slide.id.clone()).collect();
        self.queue = slides.split_off(index + 1);
        let before = self.current.take().map(|item| item.id);
        self.current = slides.pop();
        self.history = slides;
        self.mode = ScreenMode::Normal;
        self.mark_shown(before.is_some() && before == self.current.as_ref().map(|c| c.id.clone()));
        true
    }

    /// Shows something that is not in the plan. Next steps through the rest of
    /// it, then carries on with the plan where it left off.
    pub fn show_aside(&mut self, items: Vec<PresentationItem>) -> bool {
        self.take_asides();
        let mut items = items.into_iter();
        let Some(first) = items.next() else {
            return false;
        };
        self.set_current(first);
        self.queue.splice(0..0, items);
        true
    }

    /// Follows an edit to the plan being run without touching the screen.
    ///
    /// The place in the service is the last plan slide shown. If that slide was
    /// removed, the closest one before it that still exists is used.
    pub fn sync_plan(&mut self, plan_id: &str, slides: Vec<PresentationItem>) {
        if self.plan_id.as_deref() != Some(plan_id) {
            return;
        }
        let position_in_old = |id: &str| self.plan_slides.iter().position(|s| s == id);
        let on_screen = self.current.as_ref().and_then(|c| position_in_old(&c.id));
        let anchor = on_screen.or_else(|| {
            self.history
                .iter()
                .rev()
                .find_map(|item| position_in_old(&item.id))
        });
        let last_shown = anchor.and_then(|at| {
            self.plan_slides[..=at]
                .iter()
                .rev()
                .find_map(|id| slides.iter().position(|slide| &slide.id == id))
        });

        let asides = self.take_asides();
        let next = last_shown.map_or(0, |at| at + 1);
        self.plan_slides = slides.iter().map(|slide| slide.id.clone()).collect();

        // A new look is not a new slide, so it applies straight away.
        if let Some(current) = &mut self.current {
            if let Some(same) = slides.iter().find(|slide| slide.id == current.id) {
                current.theme_id = same.theme_id.clone();
            }
        }

        let mut before = slides;
        let after = before.split_off(next);
        // The slide on the screen is not also something to go back to.
        if let (Some(last), Some(current)) = (before.last(), &self.current) {
            if last.id == current.id {
                before.pop();
            }
        }
        self.history = before;
        self.queue = asides.into_iter().chain(after).collect();
    }

    /// Removes and returns queued items that do not belong to the plan.
    fn take_asides(&mut self) -> Vec<PresentationItem> {
        let (planned, asides) = std::mem::take(&mut self.queue)
            .into_iter()
            .partition(|item| self.plan_slides.contains(&item.id));
        self.queue = planned;
        asides
    }

    pub fn current(&self) -> Option<&PresentationItem> {
        self.current.as_ref()
    }
}

/// `HH:MM` on the day of `shown_at`, in milliseconds since 1970. Shown at 23:50
/// for midnight, that is tomorrow. Mirrors `countdownEnd` in the interface.
fn time_of_day(time: &str, shown_at: i64) -> Option<i64> {
    use chrono::TimeZone;
    let time = chrono::NaiveTime::parse_from_str(time, "%H:%M").ok()?;
    let shown = chrono::Local.timestamp_millis_opt(shown_at).single()?;
    let on = |date: chrono::NaiveDate| {
        chrono::Local
            .from_local_datetime(&date.and_time(time))
            .earliest()
            .map(|end| end.timestamp_millis())
    };
    let end = on(shown.date_naive())?;
    if shown_at - end > 12 * 60 * 60 * 1000 {
        return on(shown.date_naive().succ_opt()?);
    }
    Some(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::presentation::ContentPayload;

    fn item(title: &str) -> PresentationItem {
        PresentationItem {
            id: title.to_string(),
            content_type: crate::models::presentation::ContentType::Text,
            title: title.to_string(),
            payload: ContentPayload::Text {
                heading: Some(title.to_string()),
                text: title.to_string(),
            },
            theme_id: None,
        }
    }

    #[test]
    fn set_current_keeps_history() {
        let mut state = PresentationState::empty();
        state.set_current(item("first"));
        state.set_current(item("second"));
        assert_eq!(state.current().unwrap().title, "second");
        assert_eq!(state.history.len(), 1);
    }

    #[test]
    fn next_and_previous_roundtrip() {
        let mut state = PresentationState::empty();
        state.set_current(item("a"));
        state.set_current(item("b"));
        state.queue.push(item("c"));

        assert!(state.show_next());
        assert_eq!(state.current().unwrap().title, "c");
        assert!(state.show_previous());
        assert_eq!(state.current().unwrap().title, "b");
    }

    #[test]
    fn clear_moves_to_history() {
        let mut state = PresentationState::empty();
        state.set_current(item("a"));
        state.clear();
        assert!(state.current().is_none());
        assert_eq!(state.history.len(), 1);
    }

    fn plan(ids: &[&str]) -> Vec<PresentationItem> {
        ids.iter().map(|id| item(id)).collect()
    }

    fn ids(items: &[PresentationItem]) -> Vec<&str> {
        items.iter().map(|i| i.id.as_str()).collect()
    }

    fn running(ids: &[&str], index: usize) -> PresentationState {
        let mut state = PresentationState::empty();
        assert!(state.start_plan("p", plan(ids), index));
        state
    }

    #[test]
    fn jumping_into_a_plan_keeps_both_directions() {
        let mut state = running(&["a", "b", "c", "d"], 2);
        assert_eq!(state.current().unwrap().id, "c");
        assert_eq!(ids(&state.queue), ["d"]);
        assert!(state.show_previous());
        assert_eq!(state.current().unwrap().id, "b");
        assert_eq!(ids(&state.queue), ["c", "d"]);
    }

    #[test]
    fn something_shown_on_the_spot_returns_to_the_plan() {
        let mut state = running(&["a", "b"], 0);
        state.show_aside(plan(&["x1", "x2"]));
        assert_eq!(state.current().unwrap().id, "x1");
        state.show_next();
        assert_eq!(state.current().unwrap().id, "x2");
        state.show_next();
        assert_eq!(state.current().unwrap().id, "b");
    }

    #[test]
    fn a_new_aside_replaces_the_rest_of_the_old_one() {
        let mut state = running(&["a", "b"], 0);
        state.show_aside(plan(&["x1", "x2"]));
        state.show_aside(plan(&["y1"]));
        assert_eq!(ids(&state.queue), ["b"]);
    }

    #[test]
    fn hiding_the_screen_keeps_the_place_and_next_brings_it_back() {
        let mut state = running(&["a", "b"], 0);
        state.mode = ScreenMode::Black;
        assert_eq!(state.current().unwrap().id, "a");
        state.show_next();
        assert_eq!(state.current().unwrap().id, "b");
        assert_eq!(state.mode, ScreenMode::Normal);
    }

    #[test]
    fn reordering_a_live_plan_moves_what_comes_next() {
        let mut state = running(&["a", "b", "c"], 0);
        state.sync_plan("p", plan(&["a", "c", "b"]));
        assert_eq!(state.current().unwrap().id, "a");
        assert_eq!(ids(&state.queue), ["c", "b"]);
        assert!(state.history.is_empty());
    }

    #[test]
    fn removing_the_slide_on_screen_carries_on_after_it() {
        let mut state = running(&["a", "b", "c"], 1);
        state.sync_plan("p", plan(&["a", "c"]));
        assert_eq!(state.current().unwrap().id, "b");
        assert_eq!(ids(&state.queue), ["c"]);
        assert_eq!(ids(&state.history), ["a"]);
    }

    #[test]
    fn editing_the_plan_during_an_aside_keeps_the_place() {
        let mut state = running(&["a", "b", "c"], 1);
        state.show_aside(plan(&["x1", "x2"]));
        state.sync_plan("p", plan(&["a", "b", "new", "c"]));
        assert_eq!(state.current().unwrap().id, "x1");
        assert_eq!(ids(&state.queue), ["x2", "new", "c"]);
        assert_eq!(ids(&state.history), ["a", "b"]);
    }

    #[test]
    fn editing_another_plan_changes_nothing() {
        let mut state = running(&["a", "b"], 0);
        let before = state.clone();
        state.sync_plan("other", plan(&["z"]));
        assert_eq!(state, before);
    }

    fn countdown(id: &str, then_next: bool) -> PresentationItem {
        PresentationItem {
            id: id.to_string(),
            payload: ContentPayload::Countdown {
                heading: None,
                seconds: Some(60),
                until: None,
                then_next,
            },
            ..item(id)
        }
    }

    #[test]
    fn going_back_to_a_running_countdown_does_not_restart_it() {
        let mut state = PresentationState::empty();
        state.current = Some(countdown("c", false));
        state.mark_shown_at(1_000, false);
        state.mark_shown_at(31_000, false);
        assert_eq!(state.shown_at, 1_000);
        // Chosen again while it is on the screen: a fresh start.
        state.mark_shown_at(40_000, true);
        assert_eq!(state.shown_at, 40_000);
        // Long finished, as at the next service.
        state.mark_shown_at(900_000, false);
        assert_eq!(state.shown_at, 900_000);
    }

    #[test]
    fn a_finished_countdown_only_moves_on_when_it_should() {
        let mut slides = plan(&["x", "after"]);
        slides[0] = countdown("c", true);
        let mut state = PresentationState::empty();
        state.start_plan("p", slides.clone(), 0);
        assert!(!state.finish_countdown("another"));
        state.mode = ScreenMode::Black;
        assert!(!state.finish_countdown("c"));
        state.mode = ScreenMode::Normal;
        assert!(state.finish_countdown("c"));
        assert_eq!(state.current().unwrap().id, "after");
        assert!(!state.finish_countdown("c"));

        slides[0] = countdown("c", false);
        state.start_plan("p", slides, 0);
        assert!(!state.finish_countdown("c"));
    }

    #[test]
    fn a_new_theme_reaches_the_slide_on_the_screen() {
        let mut state = running(&["a", "b"], 0);
        let mut slides = plan(&["a", "b"]);
        slides[0].theme_id = Some("t".into());
        state.sync_plan("p", slides);
        assert_eq!(state.current().unwrap().theme_id.as_deref(), Some("t"));
    }

    #[test]
    fn a_countdown_knows_when_it_moves_on() {
        let countdown = |until: Option<&str>, then_next| {
            let mut state = PresentationState::empty();
            state.current = Some(PresentationItem {
                payload: ContentPayload::Countdown {
                    heading: None,
                    seconds: Some(60),
                    until: until.map(str::to_string),
                    then_next,
                },
                ..item("c")
            });
            state
        };
        let mut state = countdown(None, true);
        state.shown_at = 5_000;
        assert_eq!(state.moves_on_at(), Some(65_000));
        assert_eq!(countdown(None, false).moves_on_at(), None);

        use chrono::TimeZone;
        let at = |day, hour, minute| {
            chrono::Local
                .with_ymd_and_hms(2026, 3, day, hour, minute, 0)
                .unwrap()
                .timestamp_millis()
        };
        let mut state = countdown(Some("00:05"), true);
        state.shown_at = at(10, 23, 50);
        assert_eq!(state.moves_on_at(), Some(at(11, 0, 5)));
        let mut state = countdown(Some("10:30"), true);
        state.shown_at = at(10, 10, 0);
        assert_eq!(state.moves_on_at(), Some(at(10, 10, 30)));
    }
}
