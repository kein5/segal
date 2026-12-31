//! Intent-based motion for immediate-mode screens.
//!
//! Segal defines the endpoints and evaluates curves at a normalized fraction of one cycle.
//! The screen owns elapsed time, repetition, interruption, drawing and repaint requests.
//! Resolve the preset again when the theme changes. Add new timings and curves here so
//! components can share them.
//!
//! ```
//! use segal_cpui::{MotionPreset, SegalTheme};
//!
//! let theme = SegalTheme::default().with_reduced_motion(true);
//! let entry = theme.motion.preset(MotionPreset::OpenDialog);
//! let halfway = entry.sample(0.5);
//! assert_eq!(halfway.scale, 1.0);
//! assert!(halfway.opacity > 0.0 && halfway.opacity < 1.0);
//! ```

use std::time::Duration;

use crate::SegalMotion;
use crate::cpui::{MotionEffect, Ui};

impl SegalMotion {
    /// Samples of one [MotionCurve::EaseOutQuint] selection slide, in seconds and logical pixels.
    /// Apply the curve once over the whole duration when sampling between these points.
    /// A reduced-motion theme returns the destination at time zero.
    pub fn selection_path(self, distance: f32) -> [(f32, f32); 4] {
        let duration = self.effective_normal();
        if duration <= 0. {
            return [(0., distance); 4];
        }
        [0., 0.25, 0.5, 1.].map(|t| (duration * t, distance * MotionCurve::EaseOutQuint.sample(t)))
    }
}

/// Geometry only. Selection, keyboard focus and hit targets change immediately.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SelectionSlide {
    from: f32,
    to: f32,
    start: Option<Duration>,
}

impl SelectionSlide {
    fn position(&self, motion: SegalMotion, now: Duration) -> f32 {
        let Some(start) = self.start else { return self.to };
        let elapsed = now.saturating_sub(start).as_secs_f32();
        let progress = MotionCurve::EaseOutQuint.sample(elapsed / motion.effective_normal());
        self.from + (self.to - self.from) * progress
    }

    fn update(&mut self, motion: SegalMotion, now: Duration, target: f32, changed: bool) -> f32 {
        if changed && target != self.to && motion.effective_normal() > 0. {
            self.from = self.position(motion, now);
            self.start = Some(now);
        } else if self.to != target || motion.effective_normal() <= 0. {
            // A resize, scroll or reorder moved the same item.
            self.start = None;
        }
        self.to = target;
        if let Some(start) = self.start
            && now.saturating_sub(start).as_secs_f32() >= motion.effective_normal()
        {
            self.start = None;
        }
        self.position(motion, now)
    }

    pub(crate) fn offset(&mut self, ui: &mut Ui<'_>, mut motion: SegalMotion, target: f32, changed: bool) -> f32 {
        motion.reduced |= !ui.theme().motion_enabled(MotionEffect::Feedback);
        let position = self.update(motion, ui.elapsed(), target, changed);
        if self.start.is_some() {
            ui.request_repaint();
        }
        position - target
    }
}

/// What a screen wants to communicate. See the README for usage and cautions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionPreset {
    /// Reveal content in place.
    Enter,
    /// Introduce a new foreground element.
    EnterForeground,
    /// Remove content from view.
    Exit,
    /// Acknowledge a press.
    ConfirmPress,
    /// Draw attention to a target.
    DrawAttention,
    /// Bring a notification into view.
    ShowNotification,
    /// Establish a dialog above its owner.
    OpenDialog,
    /// Announce a new arrival.
    AnnounceArrival,
}

impl MotionPreset {
    /// All the presets, in the order of the README.
    pub const ALL: [Self; 8] = [
        Self::Enter,
        Self::EnterForeground,
        Self::Exit,
        Self::ConfirmPress,
        Self::DrawAttention,
        Self::ShowNotification,
        Self::OpenDialog,
        Self::AnnounceArrival,
    ];

    /// The purpose of this preset in the catalog.
    pub const fn intent(self) -> &'static str {
        match self {
            Self::Enter => "Reveal content in place",
            Self::EnterForeground => "Introduce a new foreground element",
            Self::Exit => "Remove content from view",
            Self::ConfirmPress => "Acknowledge a press",
            Self::DrawAttention => "Draw attention to a target",
            Self::ShowNotification => "Bring a notification into view",
            Self::OpenDialog => "Establish a dialog above its owner",
            Self::AnnounceArrival => "Announce a new arrival",
        }
    }
}

/// Time is measured in cycles, so changing the duration preserves the spring's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionCurve {
    /// Cubic acceleration.
    EaseIn,
    /// Cubic deceleration.
    EaseOut,
    /// Quintic deceleration for moving a selection directly to its destination.
    EaseOutQuint,
    /// Smooth acceleration and deceleration.
    EaseInOut,
    /// Underdamped unit mass, stiffness 225, damping 12, initial velocity zero.
    ArrivalSpring,
}

impl MotionCurve {
    /// All easing curves in the motion catalog.
    pub const ALL: [Self; 5] = [Self::EaseIn, Self::EaseOut, Self::EaseOutQuint, Self::EaseInOut, Self::ArrivalSpring];

    /// Progress from zero to one. Only the spring can overshoot.
    pub fn sample(self, fraction: f32) -> f32 {
        let t = fraction.clamp(0.0, 1.0);
        match self {
            Self::EaseIn => t * t * t,
            Self::EaseOut => 1.0 - (1.0 - t).powi(3),
            Self::EaseOutQuint => 1.0 - (1.0 - t).powi(5),
            Self::EaseInOut => t * t * (3.0 - 2.0 * t),
            Self::ArrivalSpring => {
                // Step response of x'' + 12x' + 225x = 225. Normalize the small
                // residual at the end so the last frame lands exactly at rest.
                let decay = 12.0_f32 / 2.0;
                let frequency = (225.0 - decay * decay).sqrt();
                let response = |time: f32| {
                    let (sin, cos) = (frequency * time).sin_cos();
                    1.0 - (-decay * time).exp() * (cos + decay / frequency * sin)
                };
                response(t) / response(1.0)
            }
        }
    }
}

/// Visual modifiers relative to the element's resting appearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionValues {
    /// Multiplier for the element's opacity.
    pub opacity: f32,
    /// Uniform scale around the element's center.
    pub scale: f32,
    /// Horizontal offset in logical pixels, positive to the right.
    pub offset_x: f32,
}

impl MotionValues {
    const REST: Self = Self { opacity: 1.0, scale: 1.0, offset_x: 0.0 };
    const HIDDEN: Self = Self { opacity: 0.0, ..Self::REST };
}

/// How the screen uses a cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Playback {
    /// Finish at the target.
    Once,
    /// Reach the target halfway through and return to the start.
    Return,
    /// Start another cycle while the cue is needed.
    Repeat,
}

/// A preset resolved for the current motion preference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionSpec {
    /// Total time for one cycle, including any return trip. Zero means apply immediately.
    pub duration_ms: u32,
    pub curve: MotionCurve,
    pub from: MotionValues,
    pub to: MotionValues,
    pub playback: Playback,
}

impl MotionSpec {
    /// Sample one cycle. The caller passes a fraction in 0..=1 and wraps repeating
    /// cycles itself. Instantaneous cues always yield their final appearance.
    ///
    /// # Examples
    ///
    /// Wrap elapsed time for the repeating attention ring. With reduced motion,
    /// the ring has zero duration and disappears immediately.
    ///
    /// ```
    /// use segal_cpui::{MotionPreset, MotionSpec, MotionValues, SegalTheme};
    ///
    /// fn ring_at(spec: MotionSpec, elapsed_ms: u64) -> MotionValues {
    ///     let cycle_ms = u64::from(spec.duration_ms);
    ///     if cycle_ms == 0 {
    ///         return spec.sample(1.0);
    ///     }
    ///     spec.sample((elapsed_ms % cycle_ms) as f32 / cycle_ms as f32)
    /// }
    ///
    /// let theme = SegalTheme::default();
    /// let ring = theme.motion.preset(MotionPreset::DrawAttention);
    /// assert_eq!(ring_at(ring, u64::from(ring.duration_ms)), ring_at(ring, 0));
    ///
    /// let reduced = theme.with_reduced_motion(true).motion.preset(MotionPreset::DrawAttention);
    /// assert_eq!(ring_at(reduced, 0).opacity, 0.0);
    /// ```
    pub fn sample(self, fraction: f32) -> MotionValues {
        if self.duration_ms == 0 {
            return if self.playback == Playback::Return { self.from } else { self.to };
        }
        let mut t = fraction.clamp(0.0, 1.0);
        if self.playback == Playback::Return {
            t = 1.0 - (2.0 * t - 1.0).abs();
        }
        let progress = self.curve.sample(t);
        let mix = |a: f32, b: f32| a + (b - a) * progress;
        MotionValues {
            opacity: mix(self.from.opacity, self.to.opacity).clamp(0.0, 1.0),
            scale: mix(self.from.scale, self.to.scale),
            offset_x: mix(self.from.offset_x, self.to.offset_x),
        }
    }
}

impl SegalMotion {
    /// Resolve an intent using the same reduced-motion switch as the CPUI theme.
    /// Entries and exits keep a short fade. Press feedback and the ring stop immediately.
    pub fn preset(self, preset: MotionPreset) -> MotionSpec {
        use MotionCurve::*;
        use MotionPreset::*;
        let rest = MotionValues::REST;
        let hidden = MotionValues::HIDDEN;
        let once = |seconds: f32, curve, from, to| MotionSpec {
            duration_ms: (seconds * 1000.0).round() as u32,
            curve,
            from,
            to,
            playback: Playback::Once,
        };
        let enter = once(self.fast, EaseOut, hidden, rest);
        let exit = once(self.fast, EaseIn, rest, hidden);
        if self.reduced {
            return match preset {
                Enter | EnterForeground | ShowNotification | OpenDialog | AnnounceArrival => enter,
                Exit => exit,
                ConfirmPress => once(0.0, EaseOut, rest, rest),
                DrawAttention => once(0.0, EaseOut, hidden, hidden),
            };
        }

        let reveal = |scale| MotionValues { scale, ..hidden };
        match preset {
            Enter => enter,
            EnterForeground => once(self.normal, EaseOut, reveal(0.90), rest),
            Exit => exit,
            ConfirmPress => MotionSpec {
                playback: Playback::Return,
                ..once(self.fast, EaseInOut, rest, MotionValues { scale: 0.96, ..rest })
            },
            DrawAttention => {
                let mut ring = once(5.0 * self.normal, EaseOut, rest, reveal(1.5));
                if ring.duration_ms > 0 {
                    ring.playback = Playback::Repeat;
                }
                ring
            }
            ShowNotification => once(self.normal, EaseOut, MotionValues { offset_x: -24.0, ..hidden }, rest),
            OpenDialog => once(self.normal, EaseOut, reveal(0.96), rest),
            AnnounceArrival => once(2.0 * self.normal, ArrivalSpring, MotionValues { scale: 0.90, ..rest }, rest),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SegalTheme;
    use MotionPreset::*;

    #[test]
    fn selection_moves_directly_to_the_target_in_both_directions() {
        let motion = SegalMotion::default_motion();
        for distance in [-400., -42., 42., 400.] {
            let mut slide = SelectionSlide::default();
            let mut previous = 0.;
            for ms in 0..=200 {
                let position = slide.update(motion, Duration::from_millis(ms), distance, ms == 0);
                let progress = position / distance;
                assert!((previous..=1.).contains(&progress));
                assert!((progress - (1. - (1. - ms as f32 / 200.).powi(5))).abs() < 1e-6);
                previous = progress;
            }
            assert_eq!(previous, 1.);
            assert!(slide.start.is_none());
            let path = motion.selection_path(distance);
            assert_eq!(path[2], (0.1, distance * 31. / 32.));
            assert_eq!(path[3], (0.2, distance));
        }
    }

    #[test]
    fn redirects_start_at_the_visible_position_and_reduced_motion_stops_travel() {
        let mut slide = SelectionSlide::default();
        let mut motion = SegalMotion::default_motion();
        let now = Duration::from_millis(125);
        assert_eq!(slide.update(motion, Duration::ZERO, 40., false), 40.);
        slide.update(motion, Duration::ZERO, 160., true);
        let shown = slide.position(motion, now);
        assert!(shown > 40. && shown < 160.);
        assert_eq!(slide.update(motion, now, 0., true), shown);
        motion.reduced = true;
        assert_eq!(slide.update(motion, now, 0., false), 0.);
        assert_eq!(slide.update(motion, now, 120., true), 120.);
        assert!(slide.start.is_none());
        assert_eq!(motion.selection_path(22.), [(0., 22.); 4]);
    }

    #[test]
    fn easing_curves_follow_cubic_and_smoothstep_at_one_quarter() {
        assert_eq!(MotionCurve::EaseIn.sample(0.25), 1.0 / 64.0);
        assert_eq!(MotionCurve::EaseOut.sample(0.25), 37.0 / 64.0);
        assert_eq!(MotionCurve::EaseInOut.sample(0.25), 10.0 / 64.0);
    }

    #[test]
    fn curves_land_exactly_and_only_the_spring_reverses() {
        use MotionCurve::*;
        for curve in MotionCurve::ALL {
            assert_eq!(curve.sample(-1.0), 0.0);
            assert_eq!(curve.sample(0.0), 0.0);
            assert_eq!(curve.sample(1.0), 1.0);
            assert_eq!(curve.sample(2.0), 1.0);
            let values = (0..=1000).map(|i| curve.sample(i as f32 / 1000.0)).collect::<Vec<_>>();
            if curve == ArrivalSpring {
                assert!(values[230] > 1.2);
                assert!(values[460] < 1.0);
                assert!(values[800..].iter().all(|v| (v - 1.0).abs() < 0.01));
            } else {
                assert!(values.windows(2).all(|pair| pair[0] <= pair[1]), "{curve:?}");
            }
        }
    }

    #[test]
    fn notification_slide_and_fade_ease_out_together() {
        let halfway = SegalMotion::default_motion().preset(ShowNotification).sample(0.5);
        assert_eq!(halfway.offset_x, -3.0);
        assert_eq!(halfway.opacity, 0.875);
    }

    #[test]
    fn dialog_scale_and_fade_ease_out_together() {
        let halfway = SegalMotion::default_motion().preset(OpenDialog).sample(0.5);
        assert_eq!(halfway.opacity, 0.875);
        assert!((halfway.scale - 0.995).abs() < f32::EPSILON);
    }

    #[test]
    fn every_intent_has_the_documented_duration_and_endpoints() {
        let motion = SegalMotion::default_motion();
        let rest = MotionValues::REST;
        let hidden = MotionValues::HIDDEN;
        let cases = [
            (Enter, 120, hidden, rest),
            (EnterForeground, 200, MotionValues { scale: 0.9, ..hidden }, rest),
            (Exit, 120, rest, hidden),
            (ConfirmPress, 120, rest, rest),
            (DrawAttention, 1000, rest, MotionValues { scale: 1.5, ..hidden }),
            (ShowNotification, 200, MotionValues { offset_x: -24.0, ..hidden }, rest),
            (OpenDialog, 200, MotionValues { scale: 0.96, ..hidden }, rest),
            (AnnounceArrival, 400, MotionValues { scale: 0.9, ..rest }, rest),
        ];
        assert_eq!(cases.map(|case| case.0), MotionPreset::ALL);
        for (preset, ms, start, end) in cases {
            let spec = motion.preset(preset);
            assert_eq!(spec.duration_ms, ms);
            assert_eq!(spec.sample(0.0), start);
            assert_eq!(spec.sample(1.0), end);
            assert_eq!(spec.playback == Playback::Repeat, preset == DrawAttention);
        }
        let ring = motion.preset(DrawAttention).sample(0.5);
        assert_eq!(ring.scale, 1.4375);
        assert_eq!(ring.opacity, 0.125);
        let press = motion.preset(ConfirmPress);
        assert!((press.sample(0.125).scale - 0.99375).abs() < f32::EPSILON);
        assert_eq!(press.sample(0.5).scale, 0.96);
        assert_eq!(press.sample(0.25), press.sample(0.75));
        assert!(motion.preset(AnnounceArrival).sample(0.23).scale > 1.0);
        assert_eq!(motion.preset(Exit).sample(0.5).opacity, 0.875);

        let enter = MotionSpec { curve: MotionCurve::ArrivalSpring, ..motion.preset(EnterForeground) }.sample(0.23);
        let exit = MotionSpec { curve: MotionCurve::ArrivalSpring, ..motion.preset(Exit) }.sample(0.23);
        assert!(enter.scale > 1.0);
        assert_eq!(enter.opacity, 1.0);
        assert_eq!(exit.opacity, 0.0);
    }

    #[test]
    fn one_switch_removes_all_travel_and_repetition() {
        let theme = SegalTheme::default().with_reduced_motion(true);
        assert_eq!(theme.to_cpui_theme().motion, 0.0);
        for preset in MotionPreset::ALL {
            let spec = theme.motion.preset(preset);
            assert_eq!(spec.playback, Playback::Once);
            assert_eq!(spec.from.scale, 1.0);
            assert_eq!(spec.to.scale, 1.0);
            assert_eq!(spec.from.offset_x, 0.0);
            assert_eq!(spec.to.offset_x, 0.0);
            let (ms, start, end) = match preset {
                ConfirmPress => (0, 1.0, 1.0),
                DrawAttention => (0, 0.0, 0.0),
                Exit => (120, 1.0, 0.0),
                Enter | EnterForeground | OpenDialog | AnnounceArrival | ShowNotification => (120, 0.0, 1.0),
            };
            assert_eq!(spec.duration_ms, ms);
            assert_eq!(spec.sample(0.0).opacity, start);
            assert_eq!(spec.sample(1.0).opacity, end);
        }
    }

    #[test]
    fn draw_attention_repeats_only_when_the_rounded_cycle_is_nonzero() {
        let cases = [(0.000_09, 0, Playback::Once), (0.000_11, 1, Playback::Repeat)];
        for (normal, ms, playback) in cases {
            let spec = SegalMotion { normal, ..SegalMotion::default_motion() }.preset(DrawAttention);
            assert_eq!((spec.duration_ms, spec.playback), (ms, playback), "normal = {normal}");
        }
    }

    #[test]
    fn custom_tokens_set_the_pace() {
        let motion = SegalMotion { fast: 0.075, normal: 0.25, reduced: false };
        let theme = SegalTheme { motion, ..SegalTheme::default() };
        let reduced = theme.with_reduced_motion(true);
        let restored = reduced.with_reduced_motion(false);
        assert_eq!(theme.with_ui_scaling(150).motion, motion);
        assert_eq!(reduced.with_ui_scaling(150).motion, reduced.motion);
        assert_eq!(reduced.to_cpui_theme().motion, 0.0);
        assert_eq!(restored.to_cpui_theme().motion, motion.fast);
        for preset in MotionPreset::ALL {
            let (normal_ms, reduced_ms) = match preset {
                Enter | Exit => (75, 75),
                ConfirmPress => (75, 0),
                EnterForeground | ShowNotification | OpenDialog => (250, 75),
                AnnounceArrival => (500, 75),
                DrawAttention => (1250, 0),
            };
            assert_eq!(motion.preset(preset).duration_ms, normal_ms, "{preset:?}");
            assert_eq!(reduced.motion.preset(preset).duration_ms, reduced_ms, "reduced {preset:?}");
            assert_eq!(restored.motion.preset(preset), motion.preset(preset), "restored {preset:?}");
        }

        let instant = SegalMotion { fast: 0.0, normal: 0.0, reduced: false };
        for preset in MotionPreset::ALL {
            let spec = instant.preset(preset);
            assert_ne!(spec.playback, Playback::Repeat);
            let expected = motion.preset(preset).sample(1.0);
            for fraction in [0.0, 0.5, 1.0] {
                assert_eq!(spec.sample(fraction), expected, "{preset:?} at {fraction}");
            }
        }
    }

    #[test]
    fn the_readme_lists_each_intent_once() {
        let readme = include_str!("../README.md");
        let table = readme.split_once("## Motion presets").unwrap().1.split("## ").next().unwrap();
        let rows: Vec<_> = table.lines().filter(|line| line.starts_with("| `")).collect();
        assert_eq!(rows.len(), MotionPreset::ALL.len());
        for (row, preset) in rows.iter().zip(MotionPreset::ALL) {
            assert!(row.starts_with(&format!("| `{preset:?}` | {} |", preset.intent())), "{row}");
        }
    }
}
