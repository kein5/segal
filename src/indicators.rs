//! Controls and indicators introduced in CPUI 0.5.
use crate::{
    ConfirmDialog, ReadoutTone, SegalTheme,
    cpui::{self, Response, Theme, Ui},
};

fn scoped(ui: &Ui<'_>, theme: &SegalTheme) -> Theme {
    let mut colors = theme.to_cpui_theme();
    colors.motion = colors.motion.min(ui.theme().motion);
    colors.control_height = ui.theme().control_height;
    colors
}

/// Copy plain text to the clipboard. The label names the button for assistive technology.
pub fn copy_button(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, text: &str) -> Response {
    ui.with_theme(scoped(ui, theme), |ui| ui.copy_button(text).aria_label(label).response())
}

/// Edit a star rating. Zero means no rating.
pub fn rating(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, value: &mut u8, max: u8) -> Response {
    ui.with_theme(scoped(ui, theme), |ui| ui.rating(value).max(max).clearable().aria_label(label).response())
}

/// Show a value with an optional unit and change since the previous measurement.
pub fn statistic(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &str,
    unit: Option<&str>,
    change: Option<(&str, cpui::Tone)>,
) {
    ui.with_theme(scoped(ui, theme), |ui| {
        let mut stat = ui.statistic(label, value);
        if let Some(unit) = unit {
            stat = stat.unit(unit);
        }
        if let Some((delta, tone)) = change {
            stat.change(delta, tone);
        }
    });
}

/// Declare events in display order with `events.item(title)`.
pub fn timeline<'a, R>(
    ui: &mut Ui<'a>,
    theme: &SegalTheme,
    events: impl FnOnce(&mut cpui::TimelineUi<'_, 'a>) -> R,
) -> R {
    ui.with_theme(scoped(ui, theme), |ui| ui.timeline().children(events))
}

/// Use the same quiet rule as [`crate::separator`].
pub fn labeled_separator(ui: &mut Ui<'_>, theme: &SegalTheme, text: &str) {
    let colors = Theme { border: theme.control_palette().border, ..scoped(ui, theme) };
    ui.with_theme(colors, |ui| ui.labeled_separator(text));
}

/// A control-sized ring. Pass `None` while the total is unknown.
pub fn progress_ring(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    tone: ReadoutTone,
    label: &str,
    fraction: Option<f64>,
) -> Response {
    let colors = crate::widgets::progress_theme(&scoped(ui, theme), theme, tone);
    ui.with_theme(colors, |ui| ui.progress_ring(fraction).size(colors.control_height).aria_label(label).response())
}

/// Ask for confirmation next to the trigger. Returns true on confirmation only.
pub fn popconfirm(ui: &mut Ui<'_>, theme: &SegalTheme, trigger: &Response, dialog: ConfirmDialog<'_>) -> bool {
    ui.with_theme(scoped(ui, theme), |ui| {
        let mut question = ui.popconfirm(trigger, dialog.title).cancel(dialog.cancel).confirm(dialog.confirm);
        if let Some(description) = dialog.description {
            question = question.description(description);
        }
        if dialog.destructive {
            question = question.danger();
        }
        question.confirmed()
    })
}
