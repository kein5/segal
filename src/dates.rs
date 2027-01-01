//! Calendar grids and compact date pickers.
use crate::{
    SegalTheme,
    cpui::{Date, Response, Theme, Ui},
};

/// Inclusive bounds and unavailable dates for all four date controls.
/// Weekdays run from Monday (0) through Sunday (6).
#[derive(Clone, Copy, Debug, Default)]
pub struct DateOptions<'a> {
    pub min: Option<Date>,
    pub max: Option<Date>,
    pub disabled_dates: &'a [Date],
    pub disabled_weekdays: &'a [u8],
    /// Show ISO week numbers.
    #[cfg(feature = "cpui-05")]
    pub week_numbers: bool,
}

fn calendar_theme(ui: &Ui<'_>, theme: &SegalTheme) -> Theme {
    let colors = theme.to_cpui_theme();
    Theme { motion: colors.motion.min(ui.theme().motion), control_height: ui.theme().control_height, ..colors }
}

// CPUI exposes these methods on four distinct element types.
macro_rules! limits {
    ($element:expr,$options:ident) => {{
        let mut field = $element;
        if let Some(min) = $options.min {
            field = field.min(min);
        }
        if let Some(max) = $options.max {
            field = field.max(max);
        }
        if !$options.disabled_dates.is_empty() {
            field = field.disabled_dates($options.disabled_dates);
        }
        if !$options.disabled_weekdays.is_empty() {
            field = field.disabled_weekdays($options.disabled_weekdays);
        }
        #[cfg(feature = "cpui-05")]
        if $options.week_numbers {
            field = field.week_numbers();
        }
        field
    }};
}

/// Select one date in an inline month grid.
pub fn calendar(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut Option<Date>,
    options: DateOptions<'_>,
) -> Response {
    ui.with_theme(calendar_theme(ui, theme), |ui| limits!(ui.calendar(value), options).aria_label(label).response())
}

/// Select a start and end date in an inline month grid.
pub fn calendar_range(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut Option<(Date, Date)>,
    options: DateOptions<'_>,
) -> Response {
    ui.with_theme(calendar_theme(ui, theme), |ui| {
        limits!(ui.calendar_range(value), options).aria_label(label).response()
    })
}

/// Open a month grid from a button. The placeholder describes the empty selection.
pub fn date_picker(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut Option<Date>,
    placeholder: &str,
    options: DateOptions<'_>,
) -> Response {
    ui.with_theme(calendar_theme(ui, theme), |ui| {
        limits!(ui.date_picker(value), options).placeholder(placeholder).aria_label(label).response()
    })
}

/// Pick a date range from a button, using the same bounds as [`calendar_range`].
pub fn date_range_picker(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut Option<(Date, Date)>,
    placeholder: &str,
    options: DateOptions<'_>,
) -> Response {
    ui.with_theme(calendar_theme(ui, theme), |ui| {
        limits!(ui.date_range_picker(value), options).placeholder(placeholder).aria_label(label).response()
    })
}
