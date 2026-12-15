use super::*;

const HEIGHT: Px = Px(400.0);
const TOP: BodyScroll = BodyScroll::AtTop;

fn down(origin: Origin) -> Input {
    Input::Down {
        origin,
        x: Px(100.0),
        y: Px(100.0),
        panel_height: HEIGHT,
    }
}

fn mv(dy: f64, t: f64) -> Input {
    mv_at(0.0, dy, t, TOP)
}

fn mv_at(dx: f64, dy: f64, t: f64, body: BodyScroll) -> Input {
    Input::Move {
        x: Px(100.0 + dx),
        y: Px(100.0 + dy),
        t: Ms(t),
        body,
    }
}

/// Runs `inputs` from `Idle` with `gate` and returns the final state and
/// every effect.
fn run(inputs: &[Input], gate: Gate) -> (DragState, Vec<Effect>) {
    let mut state = DragState::Idle;
    let mut effects = Vec::new();
    for input in inputs {
        let (next, effect) = step(state, *input, gate);
        state = next;
        effects.push(effect);
    }
    (state, effects)
}

fn last(inputs: &[Input]) -> Effect {
    run(inputs, Gate::Enabled).1.pop().unwrap()
}

#[test]
fn under_8px_is_a_tap_and_releases() {
    let (state, effects) = run(
        &[
            down(Origin::Handle),
            mv(7.0, 10.0),
            Input::Up { t: Ms(20.0) },
        ],
        Gate::Enabled,
    );
    assert!(matches!(state, DragState::Idle));
    assert_eq!(effects, [Effect::None, Effect::None, Effect::Release]);
}

#[test]
fn a_header_button_press_moving_7px_stays_a_tap() {
    let (_, effects) = run(
        &[
            down(Origin::Header),
            mv_at(3.0, 6.0, 10.0, TOP),
            Input::Up { t: Ms(30.0) },
        ],
        Gate::Enabled,
    );
    assert_eq!(effects[1], Effect::None);
    assert_eq!(effects[2], Effect::Release);
}

#[test]
fn horizontal_first_move_drops_the_gesture_for_good() {
    let (state, effects) = run(
        &[
            down(Origin::Header),
            mv_at(12.0, 3.0, 10.0, TOP),
            mv(40.0, 20.0),
            Input::Up { t: Ms(30.0) },
        ],
        Gate::Enabled,
    );
    assert_eq!(effects[1], Effect::Release);
    assert_eq!(effects[2], Effect::None);
    assert_eq!(effects[3], Effect::None);
    assert_eq!(state, DragState::Idle);
}

#[test]
fn every_origin_follows_1_to_1_downward() {
    for origin in [Origin::Handle, Origin::Header, Origin::Body] {
        let (state, effects) = run(
            &[down(origin), mv(10.0, 10.0), mv(60.0, 30.0)],
            Gate::Enabled,
        );
        assert_eq!(effects[1], Effect::Follow(Px(10.0)), "{origin:?}");
        assert_eq!(effects[2], Effect::Follow(Px(60.0)), "{origin:?}");
        assert!(state.owns_pointer());
    }
}

#[test]
fn upward_drag_is_resisted_and_capped() {
    let (_, effects) = run(
        &[
            down(Origin::Handle),
            mv(-10.0, 10.0),
            mv(-50.0, 20.0),
            mv(-400.0, 30.0),
        ],
        Gate::Enabled,
    );
    assert_eq!(effects[1], Effect::Follow(Px(-2.0)));
    assert_eq!(effects[2], Effect::Follow(Px(-10.0)));
    assert_eq!(effects[3], Effect::Follow(Px(-24.0)));
}

#[test]
fn distance_dismiss_at_30_percent_and_snap_just_below() {
    let release = |dy: f64| {
        last(&[
            down(Origin::Handle),
            mv(10.0, 10.0),
            mv(dy - 5.0, 600.0),
            mv(dy, 900.0),
            Input::Up { t: Ms(1200.0) },
        ])
    };
    assert_eq!(release(120.0), Effect::Dismiss);
    assert_eq!(release(119.0), Effect::SnapBack);
}

#[test]
fn fling_dismisses_only_with_at_least_24px() {
    // 40 px in 50 ms = 0.8 px/ms.
    let fling = |dy: f64| {
        last(&[
            down(Origin::Handle),
            mv(9.0, 0.0),
            mv(dy - 40.0 + 9.0, 100.0),
            mv(dy, 150.0),
            Input::Up { t: Ms(150.0) },
        ])
    };
    assert_eq!(fling(40.0), Effect::Dismiss);
    assert_eq!(fling(24.0), Effect::Dismiss);
    assert_eq!(fling(23.0), Effect::SnapBack);
}

#[test]
fn velocity_uses_only_the_last_100ms() {
    // Slow drag ending in a fast flick: dismisses.
    assert_eq!(
        last(&[
            down(Origin::Handle),
            mv(10.0, 0.0),
            mv(20.0, 500.0),
            mv(30.0, 1000.0),
            mv(60.0, 1030.0),
            Input::Up { t: Ms(1030.0) },
        ]),
        Effect::Dismiss
    );
    // Fast drag ending in a pause: snaps back.
    assert_eq!(
        last(&[
            down(Origin::Handle),
            mv(10.0, 0.0),
            mv(60.0, 40.0),
            mv(61.0, 300.0),
            Input::Up { t: Ms(320.0) },
        ]),
        Effect::SnapBack
    );
}

#[test]
fn samples_ring_keeps_the_latest_samples() {
    let mut samples = Samples::default();
    for i in 0..12 {
        samples.push(Ms(f64::from(i) * 10.0), Px(f64::from(i)));
    }
    assert_eq!(samples.0.len(), SAMPLE_CAP);
    assert_eq!(samples.0.front(), Some(&(Ms(40.0), Px(4.0))));
}

#[test]
fn body_move_while_not_at_top_stays_body_scroll() {
    let (state, effects) = run(
        &[
            down(Origin::Body),
            mv_at(0.0, 20.0, 10.0, BodyScroll::Scrolled),
            mv_at(0.0, 60.0, 20.0, BodyScroll::Scrolled),
        ],
        Gate::Enabled,
    );
    assert!(matches!(state, DragState::BodyScroll { .. }));
    assert_eq!(effects[1..], [Effect::Release, Effect::Release]);
}

#[test]
fn body_handoff_starts_the_offset_at_zero() {
    let (state, effects) = run(
        &[
            down(Origin::Body),
            mv_at(0.0, 20.0, 10.0, BodyScroll::Scrolled),
            mv_at(0.0, 50.0, 20.0, TOP),
            mv_at(0.0, 80.0, 30.0, TOP),
        ],
        Gate::Enabled,
    );
    assert_eq!(effects[2], Effect::Follow(Px(0.0)));
    assert_eq!(effects[3], Effect::Follow(Px(30.0)));
    assert!(state.owns_pointer());
}

#[test]
fn an_upward_body_drag_never_drags() {
    let (state, effects) = run(
        &[
            down(Origin::Body),
            mv(-20.0, 10.0),
            mv(-60.0, 20.0),
            Input::Up { t: Ms(30.0) },
        ],
        Gate::Enabled,
    );
    assert_eq!(state, DragState::Idle);
    assert_eq!(effects[1..], [Effect::Release, Effect::None, Effect::None]);
    // Owned by the body (not at top), then pulled back up: still the body.
    let (state, effects) = run(
        &[
            down(Origin::Body),
            mv_at(0.0, 20.0, 10.0, BodyScroll::Scrolled),
            mv_at(0.0, -10.0, 20.0, BodyScroll::Scrolled),
        ],
        Gate::Enabled,
    );
    assert_eq!(effects[2], Effect::Release);
    assert!(matches!(state, DragState::BodyScroll { .. }));
    // Reached the top, pulled back up (content scrolls again), then down:
    // the offset stays relative to the handoff point.
    let (_, effects) = run(
        &[
            down(Origin::Body),
            mv_at(0.0, 20.0, 10.0, BodyScroll::Scrolled),
            mv_at(0.0, 40.0, 20.0, TOP),
            mv_at(0.0, 30.0, 30.0, TOP),
            mv_at(0.0, 45.0, 40.0, TOP),
        ],
        Gate::Enabled,
    );
    assert_eq!(effects[2], Effect::Follow(Px(0.0)));
    assert_eq!(effects[3], Effect::Follow(Px(-2.0)));
    assert_eq!(effects[4], Effect::Follow(Px(5.0)));
}

#[test]
fn keyboard_up_at_down_ignores_the_press() {
    let (state, effects) = run(
        &[
            down(Origin::Handle),
            mv(80.0, 10.0),
            Input::Up { t: Ms(20.0) },
        ],
        Gate::KeyboardUp,
    );
    assert_eq!(state, DragState::Idle);
    assert_eq!(effects, [Effect::Release, Effect::None, Effect::None]);
}

#[test]
fn keyboard_up_mid_drag_snaps_back() {
    let mut state = DragState::Idle;
    for input in [down(Origin::Handle), mv(30.0, 10.0)] {
        state = step(state, input, Gate::Enabled).0;
    }
    assert_eq!(
        step(state, mv(40.0, 20.0), Gate::KeyboardUp),
        (DragState::Spent, Effect::SnapBack)
    );
}

#[test]
fn exiting_ignores_everything() {
    let dragging = run(&[down(Origin::Handle), mv(30.0, 10.0)], Gate::Enabled).0;
    for input in [
        down(Origin::Handle),
        mv(90.0, 20.0),
        Input::Up { t: Ms(30.0) },
        Input::Cancel,
    ] {
        assert_eq!(
            step(dragging.clone(), input, Gate::Exiting),
            (dragging.clone(), Effect::None)
        );
    }
}

#[test]
fn cancel_snaps_back_a_drag_and_releases_a_tap() {
    let dragging = run(&[down(Origin::Handle), mv(30.0, 10.0)], Gate::Enabled).0;
    assert_eq!(
        step(dragging, Input::Cancel, Gate::Enabled),
        (DragState::Spent, Effect::SnapBack)
    );
    let pending = run(&[down(Origin::Handle)], Gate::Enabled).0;
    assert_eq!(
        step(pending, Input::Cancel, Gate::Enabled),
        (DragState::Idle, Effect::Release)
    );
}

#[test]
fn every_origin_goes_through_the_same_release_thresholds() {
    for origin in [Origin::Handle, Origin::Header, Origin::Body] {
        assert_eq!(
            last(&[
                down(origin),
                mv(10.0, 10.0),
                mv(130.0, 800.0),
                Input::Up { t: Ms(1100.0) }
            ]),
            Effect::Dismiss,
            "{origin:?}"
        );
        assert_eq!(
            last(&[
                down(origin),
                mv(10.0, 10.0),
                mv(60.0, 800.0),
                Input::Up { t: Ms(1100.0) }
            ]),
            Effect::SnapBack,
            "{origin:?}"
        );
    }
}

#[test]
fn release_target_rules() {
    assert_eq!(release_target(Px(120.0), 0.0, HEIGHT), Target::Dismiss);
    assert_eq!(release_target(Px(119.9), 0.0, HEIGHT), Target::SnapBack);
    assert_eq!(release_target(Px(24.0), 0.5, HEIGHT), Target::Dismiss);
    assert_eq!(release_target(Px(24.0), 0.49, HEIGHT), Target::SnapBack);
    assert_eq!(release_target(Px(-30.0), -2.0, HEIGHT), Target::SnapBack);
}
