//! Controls for a single line of tools or status information.
use crate::SegalTheme;
use cpui::{IconName, Response, Ui};

/// Show a percentage and a linear slider in the width allocated by the caller.
/// Keep the value outside the slider so changes in its digits never move adjacent tools.
/// The label should name the quantity and unit. Use the response to distinguish a live
/// change from the end of a drag. Intended for non-negative percentages up to 999.
pub fn percent_slider(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut i32,
    range: std::ops::RangeInclusive<i32>,
) -> Response {
    let size = theme.typography.description.min(20.);
    ui.row().w_fill().items_center().gap(6.).children(|ui| {
        let response = ui.slider(value, range).step(1).aria_label(label).response();
        ui.text(format!("{value:>3}%")).mono().text_size(size).w(3. * size);
        response
    })
}

/// Use a fixed footprint whether or not new messages have arrived. Supply a localized
/// accessible name including unread state. The caller owns the panel and its history.
pub fn notification_button(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, unread: bool, open: bool) -> Response {
    let mut colors = ui.theme();
    if unread {
        colors.foreground = theme.palette.primary_hover;
    }
    ui.with_theme(colors, |ui| {
        let button = ui.button("").icon(IconName::Bell).icon_only().aria_label(label);
        let response = if open { button } else { button.ghost() }.tooltip(label).response();
        if unread {
            let r = response.rect();
            ui.overlay(cpui::Place::At(r.x + r.w - 10., r.y + 4.))
                .w(7.)
                .h(7.)
                .rounded(4.)
                .bg(theme.palette.primary_hover)
                .children(|_| {});
        }
        response
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::{App, Context, Key, Offscreen, accesskit::Role};
    struct Demo(SegalTheme, i32, bool, bool);
    impl App for Demo {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.row().w_fill().items_center().children(|ui| {
                let slider = percent_slider(ui, &self.0, "Scale (%)", &mut self.1, 22..=180);
                ui.focus(&slider);
                notification_button(ui, &self.0, if self.2 { "Unread" } else { "Messages" }, self.2, self.3);
            });
        }
    }

    #[test]
    fn keyboard_changes_the_readout_without_moving_the_bell() {
        for scale in [100, 200] {
            let theme = SegalTheme::dark_studio().with_ui_scaling(scale);
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let mut target = Offscreen::new(300., 100., 1.).unwrap();
            let mut app = Demo(theme, 100, false, false);
            let mut bounds = None;
            for (key, expected, unread, open) in [
                (None, 100, false, false),
                (Some(Key::Right), 101, true, false),
                (Some(Key::Home), 22, false, true),
                (Some(Key::End), 180, false, false),
            ] {
                app.2 = unread;
                app.3 = open;
                if let Some(k) = key {
                    ctx.input.keys.push(k);
                }
                for _ in 0..4 {
                    ctx.frame(&mut target, &mut app);
                }
                let nodes = ctx.accessibility().nodes;
                let slider = nodes.iter().find(|(_, n)| n.role() == Role::Slider).unwrap();
                assert_eq!(slider.1.label(), Some("Scale (%)"));
                assert_eq!(slider.1.numeric_value(), Some(expected as f64));
                let bell = nodes.iter().find(|(_, n)| n.role() == Role::Button).unwrap();
                assert_eq!(bell.1.label(), Some(if unread { "Unread" } else { "Messages" }));
                let rect = bell.1.bounds().unwrap();
                assert_eq!(*bounds.get_or_insert(rect), rect);
                assert!(rect.x1 <= 300.);
                assert_eq!(app.1, expected);
            }
        }
    }
}
