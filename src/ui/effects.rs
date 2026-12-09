//! The desktop panel's look: an aurora drifting slowly behind it, Liquid
//! Glass bars over the aurora, the search field's flowing border, magnetic
//! buttons and a switch whose selection flows like a liquid. Phones keep the
//! system's look. Everything moves on the platform's compositor (animated
//! values), not in the engine, and keeps still with Reduce Motion.

use nsh_base::theme;
use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_core::{GlassEffect, TransformKind};

use super::widgets::token;

// --- The aurora ----------------------------------------------------------------

/// How strongly the aurora's colors show: subtle, so that text over it
/// reads as on a plain background.
const AURORA_ALPHA: f32 = 0.2;
/// Where along the radial gradient a glow has faded out.
const FADED_AT: f32 = 0.68;

/// One soft field of color of the aurora: a radial gradient fading out,
/// drifting back and forth between its place and `drift` away from it.
struct Glow {
    token: &'static str,
    size: f32,
    left: f32,
    top: f32,
    drift: (f32, f32),
    period_ms: f32,
}

const GLOWS: [Glow; 3] = [
    Glow {
        token: "aurora-1",
        size: 360.0,
        left: -120.0,
        top: -160.0,
        drift: (90.0, 60.0),
        period_ms: 17_000.0,
    },
    Glow {
        token: "aurora-2",
        size: 320.0,
        left: 180.0,
        top: -120.0,
        drift: (-80.0, 90.0),
        period_ms: 21_000.0,
    },
    Glow {
        token: "aurora-3",
        size: 300.0,
        left: 40.0,
        top: 260.0,
        drift: (70.0, -110.0),
        period_ms: 25_000.0,
    },
];

/// The aurora behind the panel's content: it takes no room and no presses.
pub fn aurora() -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .pointer_events(PointerEvents::None)
        .child(GLOWS.iter().map(glow).collect::<Vec<_>>())
}

fn glow(glow: &Glow) -> impl IntoElement {
    let x = animated_value(0.0);
    let y = animated_value(0.0);
    if !reduce_motion() {
        let timing = KeyframeTiming::new(glow.period_ms)
            .easing(Easing::EASE)
            .infinite()
            .direction(PlaybackDirection::Alternate)
            // Drifting this slowly needs few frames.
            .frame_rate(30.0);
        drop(x.keyframes([Keyframe::new(0.0), Keyframe::new(glow.drift.0)], timing));
        drop(y.keyframes([Keyframe::new(0.0), Keyframe::new(glow.drift.1)], timing));
    }
    let token = glow.token;
    view()
        .absolute()
        .left(px(glow.left))
        .top(px(glow.top))
        .size(px(glow.size))
        .rounded_full()
        // The gradient runs to the square's corner: gone before the disc's
        // edge (at 1/√2 of it), so that no rim shows.
        .bg_radial()
        .gradient_from(move || token_color(token).opacity(AURORA_ALPHA))
        .gradient_via(move || token_color(token).opacity(0.0))
        .gradient_via_position(Percentage(FADED_AT))
        .gradient_to(move || token_color(token).opacity(0.0))
        .bind_translate_x(&x)
        .bind_translate_y(&y)
}

fn token_color(name: &str) -> AdaptiveColor {
    token(name, || theme().primary)
}

// --- Liquid Glass ----------------------------------------------------------------

/// `surface` as a bar of Liquid Glass over the aurora: Apple's own glass on
/// macOS 26, a frosted blur elsewhere, under a light tint that keeps its
/// text readable.
pub fn glass<S: Styled>(surface: S) -> S {
    // Apple's glass shows through a thin tint; a blur alone needs more.
    let tint = if os() == Os::MacOs { 0.3 } else { 0.62 };
    surface
        .glass_effect(GlassEffect::Regular)
        .backdrop_blur(px(24.0))
        .bg(move || theme().background.opacity(tint))
}

// --- The search field's flowing border ---------------------------------------------

/// How long the light takes around the field.
const GLOW_TURN_MS: f32 = 2600.0;
/// The ring's width around the field.
const GLOW_WIDTH: f32 = 1.5;
/// Big enough for the turning gradient to cover a wide field's corners.
const GLOW_SPAN: f32 = 900.0;

/// `field` in a ring a light runs around while `active` (the field has the
/// keyboard). With Reduce Motion the ring glows without turning.
pub fn glow_frame(
    active: impl Fn() -> bool + Copy + 'static,
    radius: f32,
    field: impl IntoElement,
) -> impl IntoElement {
    let turn = animated_value(0.0);
    let shown = animated_value(0.0);
    let still = reduce_motion();
    effect(move || {
        let on = active();
        drop(shown.timing(if on { 1.0 } else { 0.0 }, 180.0, Easing::EASE));
        if on && !still {
            turn.set(0.0);
            let timing = KeyframeTiming::new(GLOW_TURN_MS)
                .easing(Easing::Linear)
                .infinite();
            drop(turn.keyframes([Keyframe::new(0.0), Keyframe::new(360.0)], timing));
        } else {
            // Nothing turns while no one sees it.
            turn.stop();
        }
    });
    view()
        .relative()
        .flex_1()
        .p(px(GLOW_WIDTH))
        .rounded(px(radius + GLOW_WIDTH))
        .overflow_hidden()
        .child(
            view()
                .absolute()
                .left(relative(0.5))
                .top(relative(0.5))
                .ml(px(-GLOW_SPAN / 2.0))
                .mt(px(-GLOW_SPAN / 2.0))
                .size(px(GLOW_SPAN))
                .pointer_events(PointerEvents::None)
                .bind_opacity(&shown)
                .bind_rotate(&turn)
                .bg_conic(Radians(0.0))
                .gradient_from(move || token_color("aurora-2").opacity(0.0))
                .gradient_via(move || theme().primary)
                .gradient_via_position(Percentage(0.8))
                .gradient_to(move || token_color("aurora-3")),
        )
        .child(field)
}

// --- Magnetic buttons ------------------------------------------------------------

/// How much of the pointer's distance from the center the button follows.
const PULL: f32 = 0.28;

/// `button` drawn toward the pointer while it is over it, springing back
/// when it leaves. Where it is pressed does not move: only its picture.
pub fn magnetic(button: impl IntoElement) -> impl IntoElement {
    let x = animated_value(0.0);
    let y = animated_value(0.0);
    let size = signal(Size::<Points>::default());
    let follow = Spring::new(180.0).damping_ratio(0.7);
    let back = Spring::new(320.0).damping_ratio(0.45);
    let still = reduce_motion();
    view()
        .on_layout(move |b: &Bounds<Points>| size.set(b.size))
        .on_mouse_move(move |e: &MouseEvent| {
            if still {
                return;
            }
            let s = size.get_untracked();
            let dx = e.position.x.0 - s.width.0 / 2.0;
            let dy = e.position.y.0 - s.height.0 / 2.0;
            drop(x.spring(dx * PULL, follow));
            drop(y.spring(dy * PULL, follow));
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            drop(x.spring(0.0, back));
            drop(y.spring(0.0, back));
        })
        .child(
            view()
                .bind_translate_x(&x)
                .bind_translate_y(&y)
                .child(button),
        )
}

// --- The liquid switch -------------------------------------------------------------

/// The leading end of a moving selection: quick.
fn leading() -> Spring {
    Spring::new(200.0).damping_ratio(0.72)
}

/// The trailing end: slower, so the selection stretches over both options
/// and gathers again where it lands, as a drop of liquid would.
fn trailing() -> Spring {
    Spring::new(430.0).damping_ratio(0.9)
}

/// The springs of the selection's (left, right) ends moving from option
/// `from` to option `to`: the end on the side it moves to leads.
fn end_springs(from: usize, to: usize) -> (Spring, Spring) {
    if from < to {
        (trailing(), leading())
    } else {
        (leading(), trailing())
    }
}

/// The track's inset around the options.
const TRACK_INSET: f32 = 2.0;

/// A row of options, one of them chosen, its selection a capsule that flows
/// to the option chosen next: its ends spring apart, the leading one first.
pub fn liquid_switch<T: Copy + PartialEq + 'static>(
    options: Vec<(T, &'static str)>,
    value: impl Fn() -> T + Copy + 'static,
    on_change: impl Fn(T) + Copy + 'static,
) -> impl IntoElement {
    // Each option's frame in the track, as laid out.
    let frames = signal(vec![None::<Bounds<Points>>; options.len()]);
    let values: Vec<T> = options.iter().map(|(v, _)| *v).collect();
    // The capsule's two ends and its height, in the track.
    let left = animated_value(0.0);
    let right = animated_value(0.0);
    let height = animated_value(0.0);
    let last = signal(None::<usize>);
    let still = reduce_motion();
    effect(move || {
        let current = value();
        let Some(index) = values.iter().position(|v| *v == current) else {
            return;
        };
        let Some(frame) = frames.with(|f| f.get(index).copied().flatten()) else {
            return;
        };
        let (l, r) = (frame.origin.x.0, frame.origin.x.0 + frame.size.width.0);
        height.set(frame.size.height.0);
        let from = last.get_untracked();
        last.set(Some(index));
        // In place at once: the first time, after a new layout, or still.
        let Some(from) = from.filter(|f| *f != index && !still) else {
            left.set(l);
            right.set(r);
            return;
        };
        let (l_spring, r_spring) = end_springs(from, index);
        drop(left.spring(l, l_spring));
        drop(right.spring(r, r_spring));
    });

    // The capsule: a round cap at each end and the band between their
    // centers, which the caps' halves cover so that no seam shows.
    let height_points = signal(0.0_f32);
    let cap = |at: AnimatedNode| {
        view()
            .absolute()
            .left_0()
            .top(px(TRACK_INSET))
            .w(move || px(height_points.get()))
            .h(move || px(height_points.get()))
            .rounded_full()
            .bg(move || theme().background)
            .bind_translate_x(&at)
    };
    let half = height.mul(0.5);
    let band = view()
        .absolute()
        .left_0()
        .top(px(TRACK_INSET))
        .w(px(1.0))
        .h(move || px(height_points.get()))
        .origin_top_left()
        .bg(move || theme().background)
        .bind_translate_x(&left.add(&half))
        // Never below 0: an end springing past the other would mirror it.
        .bind_transform(
            TransformKind::ScaleX,
            &right
                .sub(&left)
                .sub(&height)
                .interpolate(&[0.0, 10_000.0], &[0.0, 10_000.0]),
        );

    view()
        .relative()
        .flex_row()
        .p(px(TRACK_INSET))
        .gap(px(2.0))
        .rounded_full()
        .bg(move || theme().muted)
        .child(cap(*left.node()))
        .child(band)
        .child(cap(right.sub(&height)))
        .child(
            options
                .into_iter()
                .enumerate()
                .map(move |(i, (option, label))| {
                    let selected = move || value() == option;
                    let measured = move |b: &Bounds<Points>| {
                        height_points.set(b.size.height.0);
                        frames.update(|f| f[i] = Some(*b));
                    };
                    view().on_layout(measured).child(
                        nsh_base::button()
                            .on_press(move || on_change(option))
                            .accessibility_label(label)
                            .px(px(12.0))
                            .py(px(4.0))
                            .rounded_full()
                            .cursor_pointer()
                            .child(
                                text(label)
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(move || {
                                        if selected() {
                                            theme().foreground
                                        } else {
                                            theme().muted_foreground
                                        }
                                    }),
                            ),
                    )
                })
                .collect::<Vec<_>>(),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_on_the_side_the_selection_moves_to_leads() {
        assert!(leading().stiffness > trailing().stiffness);
        let (left, right) = end_springs(0, 1);
        assert_eq!(right, leading(), "moving right");
        assert_eq!(left, trailing());
        let (left, right) = end_springs(1, 0);
        assert_eq!(left, leading(), "moving left");
        assert_eq!(right, trailing());
    }
}
