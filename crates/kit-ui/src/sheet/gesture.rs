//! Swipe-down gesture as a pure state machine: no DOM, no web-sys, so every
//! threshold is unit-tested. `sheet/drag.rs` turns DOM events into [`Input`]s
//! and applies the [`Effect`]s.

mod release;

use release::{DRAG_START, Samples, follow_offset, release_target};
pub(crate) use release::{Ms, Px};

/// Where a press started.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Origin {
    Handle,
    Header,
    Body,
}

/// Whether a drag may run right now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Gate {
    Enabled,
    KeyboardUp,
    Exiting,
}

/// Body scroll position at a move.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BodyScroll {
    AtTop,
    Scrolled,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Input {
    Down {
        origin: Origin,
        x: Px,
        y: Px,
        panel_height: Px,
    },
    Move {
        x: Px,
        y: Px,
        t: Ms,
        body: BodyScroll,
    },
    Up {
        t: Ms,
    },
    Cancel,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) enum DragState {
    #[default]
    Idle,
    /// Pressed; not yet moved [`DRAG_START`].
    Pending {
        origin: Origin,
        start: (Px, Px),
        panel_height: Px,
    },
    /// The body owns the gesture until it is scrolled to the top.
    BodyScroll { start_y: Px, panel_height: Px },
    Dragging {
        start_y: Px,
        offset: Px,
        panel_height: Px,
        samples: Samples,
    },
    /// Dropped for good, or settled; ignore the rest of this gesture.
    Spent,
}

impl DragState {
    /// The browser may still scroll or tap: the sheet is not following.
    pub(crate) const fn owns_pointer(&self) -> bool {
        matches!(self, Self::Dragging { .. })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Target {
    SnapBack,
    Dismiss,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Effect {
    None,
    /// Move the panel by this offset.
    Follow(Px),
    SnapBack,
    Dismiss,
    /// Let the browser scroll or tap.
    Release,
}

/// Starts following. `y` is where the drag starts (offset 0 there); `finger`
/// is where the finger is now, the first velocity sample.
fn start_drag(y: Px, finger: Px, panel_height: Px, t: Ms) -> (DragState, Effect) {
    let mut samples = Samples::default();
    samples.push(t, finger);
    let dy = finger.0 - y.0;
    let offset = follow_offset(dy);
    (
        DragState::Dragging {
            start_y: y,
            offset,
            panel_height,
            samples,
        },
        Effect::Follow(offset),
    )
}

fn settle(target: Target) -> (DragState, Effect) {
    let effect = match target {
        Target::SnapBack => Effect::SnapBack,
        Target::Dismiss => Effect::Dismiss,
    };
    (DragState::Spent, effect)
}

pub(crate) fn step(state: DragState, input: Input, gate: Gate) -> (DragState, Effect) {
    if gate == Gate::Exiting {
        return (state, Effect::None);
    }
    match input {
        Input::Down { .. } if gate == Gate::KeyboardUp => (DragState::Idle, Effect::Release),
        Input::Down {
            origin,
            x,
            y,
            panel_height,
        } => (
            DragState::Pending {
                origin,
                start: (x, y),
                panel_height,
            },
            Effect::None,
        ),
        _ => step_active(state, input, gate),
    }
}

fn step_active(state: DragState, input: Input, gate: Gate) -> (DragState, Effect) {
    match (state, input) {
        (DragState::Idle | DragState::Spent, Input::Up { .. } | Input::Cancel) => {
            (DragState::Idle, Effect::None)
        }
        (state @ (DragState::Idle | DragState::Spent), _) => (state, Effect::None),
        (DragState::Pending { .. } | DragState::BodyScroll { .. }, _)
            if gate == Gate::KeyboardUp =>
        {
            (DragState::Idle, Effect::Release)
        }
        (DragState::Pending { .. }, Input::Cancel | Input::Up { .. }) => {
            (DragState::Idle, Effect::Release)
        }
        (
            DragState::Pending {
                origin,
                start,
                panel_height,
            },
            Input::Move { x, y, t, body },
        ) => pending_move(origin, start, panel_height, (x, y), t, body),
        (DragState::BodyScroll { .. }, Input::Up { .. } | Input::Cancel) => {
            (DragState::Idle, Effect::Release)
        }
        (
            DragState::BodyScroll {
                start_y,
                panel_height,
            },
            Input::Move { y, t, body, .. },
        ) => match body {
            // Still scrolling: the body keeps the gesture.
            BodyScroll::Scrolled => (
                DragState::BodyScroll {
                    start_y,
                    panel_height,
                },
                Effect::Release,
            ),
            // At the top: moving up scrolls back into the content...
            BodyScroll::AtTop if y < start_y => (
                DragState::BodyScroll {
                    start_y: y,
                    panel_height,
                },
                Effect::Release,
            ),
            // ...moving down hands off to the sheet from offset 0.
            BodyScroll::AtTop => start_drag(y, y, panel_height, t),
        },
        (DragState::Dragging { .. }, _) if gate == Gate::KeyboardUp => settle(Target::SnapBack),
        (DragState::Dragging { .. }, Input::Cancel) => settle(Target::SnapBack),
        (
            DragState::Dragging {
                offset,
                panel_height,
                samples,
                ..
            },
            Input::Up { t },
        ) => settle(release_target(offset, samples.velocity(t), panel_height)),
        (
            DragState::Dragging {
                start_y,
                panel_height,
                mut samples,
                ..
            },
            Input::Move { y, t, .. },
        ) => {
            samples.push(t, y);
            let offset = follow_offset(y.0 - start_y.0);
            (
                DragState::Dragging {
                    start_y,
                    offset,
                    panel_height,
                    samples,
                },
                Effect::Follow(offset),
            )
        }
        (state, _) => (state, Effect::None),
    }
}

fn pending_move(
    origin: Origin,
    start: (Px, Px),
    panel_height: Px,
    (x, y): (Px, Px),
    t: Ms,
    body: BodyScroll,
) -> (DragState, Effect) {
    let pending = DragState::Pending {
        origin,
        start,
        panel_height,
    };
    let (dx, dy) = (x.0 - start.0.0, y.0 - start.1.0);
    if dx.hypot(dy) < DRAG_START.0 {
        return (pending, Effect::None);
    }
    if dx.abs() > dy.abs() {
        return (DragState::Spent, Effect::Release);
    }
    match origin {
        Origin::Body if dy < 0.0 => (DragState::Spent, Effect::Release),
        Origin::Body if body == BodyScroll::Scrolled => (
            DragState::BodyScroll {
                start_y: y,
                panel_height,
            },
            Effect::Release,
        ),
        Origin::Handle | Origin::Header | Origin::Body => start_drag(start.1, y, panel_height, t),
    }
}

#[cfg(test)]
mod tests;
