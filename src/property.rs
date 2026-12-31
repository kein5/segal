//! Rows of a property panel: a short name beside a compact field.
//!
//! A row fits where a settings page does not, such as a [`DetailPanel`](crate::DetailPanel).
//! Inside a [`NodeCard`](crate::node_card::NodeCard), use
//! [`card_setting_row`](crate::node_card::card_setting_row) with
//! [`CardSettingsLayout`](crate::node_card::CardSettingsLayout). On a page with room for
//! descriptions, use [`setting_row`](crate::setting_row).

use std::fmt::Display;
use std::ops::RangeInclusive;

use cpui::{Font, Num, Response, Theme, Ui};

use crate::{SegalTheme, identifier_label};

/// The part of a row its name takes. The field gets the rest, less the gap.
const LABEL_SHARE: f32 = 0.4;

/// One property: its name at the start and the field that changes it at the end.
///
/// The row is as tall as a compact control and never wraps, so a card with a fixed number of
/// rows keeps its height. A name that does not fit is shortened in the middle, shows in full on
/// hover and can be reached with Tab. Give the field the same name for assistive technology.
///
/// Every field of CPUI and Segal can go in the row. Inside it a regular control is as tall as a
/// compact one.
pub fn property_row<R>(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, field: impl FnOnce(&mut Ui<'_>) -> R) -> R {
    let outer = ui.theme();
    let gap = theme.spacing.small;
    ui.row().w_fill().min_h(outer.control_height_sm).items_center().gap(gap).children(|ui| {
        let width = ((ui.available_width() - gap) * LABEL_SHARE).floor().max(0.0);
        ui.row().w(width).children(|ui| {
            let font = Font::ui(theme.typography.description);
            identifier_label(ui, "name", label, font, theme.palette.secondary_text);
        });
        let compact = Theme { control_height: outer.control_height_sm, ..outer };
        ui.row().w_fill().children(|ui| ui.with_theme(compact, field))
    })
}

/// A number with a button on either side that steps it.
///
/// Up and Down step it from the keyboard, and typing sets it. A value outside the range is
/// brought back into it. Where the field is too narrow for the number and both buttons, it
/// leaves the buttons out. The field is as tall as a regular control, and in a
/// [`property_row`] as tall as a compact one.
///
/// ```
/// use segal_cpui::{cpui, NumberField, SegalTheme};
/// let theme = SegalTheme::default();
/// let mut opacity = 0.5_f32;
/// cpui::doctest::show(move |ui| {
///     NumberField { label: "Opacity", range: 0.0..=1.0, step: 0.05, decimals: 2 }.show(ui, &theme, &mut opacity);
/// });
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct NumberField<'a, N> {
    /// The name for assistive technology.
    pub label: &'a str,
    pub range: RangeInclusive<N>,
    pub step: N,
    /// Digits after the point. An integer has none, whatever this says.
    pub decimals: usize,
}

impl<N: Num + Display> NumberField<'_, N> {
    /// Fills its container. The response reports a change of `value` in this frame.
    pub fn show(self, ui: &mut Ui<'_>, theme: &SegalTheme, value: &mut N) -> Response {
        let outer = ui.theme();
        let p = theme.palette;
        // The field and its buttons share one frame, so each is drawn without its own.
        let inner = outer.control_height - 2.0;
        let scoped = Theme {
            control_height: inner,
            radius: (theme.radii.control - 1.0).max(0.0),
            spacing: 0.0,
            surface: p.surface,
            border: p.surface,
            border_strong: p.surface,
            secondary: p.surface,
            ..outer
        };
        let fonts = ui.font_system().clone();
        let font = Font::ui(outer.font_size);
        let longest = [self.range.start(), self.range.end()]
            .map(|end| fonts.measure(font, &format!("{end:.*}", self.decimals)))
            .into_iter()
            .fold(0.0, f32::max);
        let frame = ui.row().w_fill().h(outer.control_height).p(1).rounded(theme.radii.control).bg(p.surface);
        let frame = frame.border(1.0, p.field_border).hover(|style| style.border(1.0, p.description_text));
        frame.children(|ui| {
            // The number has about half a button's width of space around it.
            let room = ui.available_width() - 2.0 * inner;
            let steppers = room >= longest.min(font.size * 6.0) + inner / 2.0;
            ui.with_theme(scoped, |ui| {
                let field = ui.number_input(value, self.range).step(self.step).decimals(self.decimals).w_fill();
                let field = if steppers { field.steppers_around() } else { field.no_steppers() };
                field.aria_label(self.label).response()
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::accesskit::{Node, Role};
    use cpui::{App, Context, Key, Offscreen};

    struct Demo(SegalTheme, u32, f32);
    impl App for Demo {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().w_fill().gap(4).children(|ui| {
                property_row(ui, &self.0, "Long edge in pixels", |ui| {
                    NumberField { label: "Long edge", range: 1..=8192, step: 8, decimals: 0 }.show(
                        ui,
                        &self.0,
                        &mut self.1,
                    )
                });
                property_row(ui, &self.0, "Opacity", |ui| {
                    NumberField { label: "Opacity", range: 0.0..=1.0, step: 0.1, decimals: 1 }.show(
                        ui,
                        &self.0,
                        &mut self.2,
                    )
                });
            });
        }
    }

    struct Stage(Context, Offscreen, Demo);
    impl Stage {
        fn new(scale: i64, width: f32) -> Self {
            let theme = SegalTheme::default().with_ui_scaling(scale).with_reduced_motion(true);
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let mut stage = Self(ctx, Offscreen::new(width, 200., 1.).unwrap(), Demo(theme, 1600, 0.5));
            stage.frame();
            stage
        }
        fn frame(&mut self) {
            for _ in 0..4 {
                self.0.frame(&mut self.1, &mut self.2);
            }
        }
        fn nodes(&self, role: Role) -> Vec<Node> {
            let nodes = self.0.accessibility().nodes;
            nodes.into_iter().map(|(_, node)| node).filter(|node| node.role() == role).collect()
        }
        fn key(&mut self, key: Key) {
            self.0.input.keys.push(key);
            self.frame();
        }
    }

    #[test]
    fn a_row_keeps_one_height_and_never_runs_past_its_container() {
        for (scale, width) in [(100, 440.), (100, 260.), (100, 176.), (200, 440.), (200, 260.), (40, 176.)] {
            let s = Stage::new(scale, width);
            let height = s.2.0.to_cpui_theme().control_height_sm as f64;
            let fields = s.nodes(Role::SpinButton);
            assert_eq!(fields.len(), 2);
            for field in &fields {
                assert!(field.bounds().unwrap().x1 <= width as f64, "{scale}% in {width}");
                assert!(field.bounds().unwrap().height() <= height);
            }
            let pitch = fields[1].bounds().unwrap().y0 - fields[0].bounds().unwrap().y0;
            assert_eq!(pitch, height + 4., "{scale}% in {width}");
            for button in s.nodes(Role::Button) {
                let b = button.bounds().unwrap();
                assert!(b.x1 <= width as f64 && b.width() >= 22. && b.height() >= 22., "{b:?} at {scale}% in {width}");
            }
        }
    }

    #[test]
    fn a_field_without_room_drops_its_buttons_and_keeps_its_keys() {
        assert_eq!(Stage::new(100, 260.).nodes(Role::Button).len(), 4);
        let mut s = Stage::new(200, 260.);
        assert!(s.nodes(Role::Button).is_empty());
        for _ in 0..4 {
            s.key(Key::Tab);
            let tree = s.0.accessibility();
            if tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.role() == Role::SpinButton) {
                break;
            }
        }
        s.key(Key::Up);
        assert_eq!(s.2.1, 1608);
    }

    #[test]
    fn the_buttons_step_within_the_range() {
        let mut s = Stage::new(100, 440.);
        s.2.2 = 0.9;
        s.frame();
        let plus = s.nodes(Role::Button).pop().unwrap().bounds().unwrap();
        for _ in 0..3 {
            s.0.input.pointer = Some(((plus.x0 + plus.x1) as f32 / 2., (plus.y0 + plus.y1) as f32 / 2.));
            (s.0.input.down, s.0.input.pressed) = (true, true);
            s.0.frame(&mut s.1, &mut s.2);
            (s.0.input.down, s.0.input.released) = (false, true);
            s.frame();
        }
        assert_eq!(s.2.2, 1.0);
        assert!(s.nodes(Role::Button).pop().unwrap().is_disabled(), "no step past the end");
    }
}
