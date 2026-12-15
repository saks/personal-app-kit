//! Release math for swipe-down: units, thresholds, recent samples and their
//! velocity, the follow offset and the release decision. Pure, no DOM.

use std::collections::VecDeque;

use super::Target;

/// A CSS pixel distance or position.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug, Default)]
pub(crate) struct Px(pub f64);

/// A timestamp or duration in milliseconds.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug, Default)]
pub(crate) struct Ms(pub f64);

/// Movement before a press counts as a drag.
pub(crate) const DRAG_START: Px = Px(8.0);
/// Upward drag past open follows at this share of the finger distance...
pub(crate) const UP_RESISTANCE: f64 = 0.2;
/// ...and never further than this.
pub(crate) const MAX_UP: Px = Px(24.0);
/// Release dismisses at this share of the panel height.
pub(crate) const DISMISS_SHARE: f64 = 0.3;
/// ...or at this downward speed...
pub(crate) const FLING_VELOCITY: f64 = 0.5;
/// ...once the sheet moved at least this far.
pub(crate) const FLING_MIN: Px = Px(24.0);
/// Velocity is measured over this window before release.
pub(crate) const VELOCITY_WINDOW: Ms = Ms(100.0);
/// Samples kept for the velocity window.
pub(super) const SAMPLE_CAP: usize = 8;

/// Recent `(time, y)` samples, oldest first. The ring is capped at
/// `SAMPLE_CAP` entries; the `VecDeque` grows only until it is full.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Samples(VecDeque<(Ms, Px)>);

impl Samples {
    pub(super) fn push(&mut self, t: Ms, y: Px) {
        if self.0.len() == SAMPLE_CAP {
            self.0.pop_front();
        }
        self.0.push_back((t, y));
    }

    /// Downward speed in px/ms over the samples within `VELOCITY_WINDOW`
    /// before `now`. 0 without two samples apart in time.
    pub(super) fn velocity(&self, now: Ms) -> f64 {
        let first = self
            .0
            .iter()
            .find(|(t, _)| now.0 - t.0 <= VELOCITY_WINDOW.0);
        match (first, self.0.back()) {
            (Some((t0, y0)), Some((t1, y1))) if t1.0 > t0.0 => (y1.0 - y0.0) / (t1.0 - t0.0),
            _ => 0.0,
        }
    }
}

/// Where the sheet settles when released at `offset` with `velocity`.
pub(crate) fn release_target(offset: Px, velocity: f64, panel_height: Px) -> Target {
    let far = panel_height.0 > 0.0 && offset.0 >= DISMISS_SHARE * panel_height.0;
    let flung = velocity >= FLING_VELOCITY && offset >= FLING_MIN;
    if far || flung {
        Target::Dismiss
    } else {
        Target::SnapBack
    }
}

/// Panel offset for a finger `dy` px below the drag start: 1:1 downward,
/// resisted upward.
pub(super) fn follow_offset(dy: f64) -> Px {
    if dy >= 0.0 {
        Px(dy)
    } else {
        Px((dy * UP_RESISTANCE).max(-MAX_UP.0))
    }
}

#[cfg(test)]
mod tests;
