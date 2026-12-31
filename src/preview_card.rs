//! A live preview and its caption share one frame, with separate interaction targets.

use crate::{SegalTheme, group, separator};
use cpui::{Style, Ui};

/// Fill the allocated area with a canvas over a caption. Give the card enough height
/// for both regions. A preview can receive input without triggering the caption link.
pub fn preview_card<A, B>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    preview_height: f32,
    preview: impl FnOnce(&mut Ui<'_>) -> A,
    caption: impl FnOnce(&mut Ui<'_>) -> B,
) -> (A, B) {
    let p = theme.palette;
    let frame = Style::column().fill().bg(p.surface).rounded(theme.radii.group).border(1., p.border).overflow_hidden();
    group(ui, theme.panel_background(frame), label, |ui| {
        let stage = Style::column().w_fill().h(preview_height).bg(p.canvas);
        let a = ui.container(theme.panel_background(stage)).children(preview);
        separator(ui, theme);
        let b = ui.column().fill().p(theme.spacing.small).gap(theme.spacing.xsmall).children(caption);
        (a, b)
    })
}
