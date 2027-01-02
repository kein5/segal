//! Segal's look for widgets CPUI already has: tabs, the navigation sidebar, the combobox, the
//! dialogs, the toasts and the progress bar.
//!
//! CPUI draws each of them from its theme alone. A function here declares CPUI's widget inside
//! [`Ui::with_theme`], with the few tokens that widget reads set to Segal's colors and sizes, so
//! nothing around the widget changes. Keyboard handling, focus and the accessibility roles stay
//! CPUI's; what CPUI leaves out is added here: the role and name of a tab's page, of the sidebar
//! and of its groups, and a progress bar for work of unknown length.
//!
//! Toasts are the exception. CPUI declares them after the app's interface, outside any scoped
//! theme, so they are drawn with [`SegalTheme::to_cpui_theme`] as it is; [`toast`] sets their
//! tone and [`place_toasts`] where they show.
//!
//! The switch keeps CPUI's look, and [`scaled_switch`] gives it a target that grows with the UI
//! scaling, which CPUI's fixed track does not.
//!
//! Every label is the caller's: nothing here shows text of its own.

use std::fmt::Display;
use std::hash::Hash;

use cpui::accesskit::Role;
use cpui::{
    Color, Edges, FontWeight, IconName, Rect, Response, Sizing, Style, Theme, Toast, ToastPosition, Ui, Widget,
};

use crate::components::ReadoutTone;
use crate::tokens::SegalTheme;

/// Width of the settings' navigation rail in logical px at 100% UI scaling (`DESIGN.md` "Layout").
pub const SIDEBAR_WIDTH_BASE: f32 = 208.0;

/// How far CPUI keeps the tabs inside their bar, in logical px.
const TAB_INSET: f32 = 3.0;
/// Width of the focus ring CPUI draws outside a widget, in logical px.
const FOCUS_RING: f32 = 3.0;
/// Horizontal padding CPUI gives a row of a list, in logical px.
const ITEM_PADDING: f32 = 8.0;
/// Height of a sidebar group's name at 100% UI scaling.
const GROUP_LABEL_HEIGHT_BASE: f32 = 24.0;
/// Thickness of a progress bar, in logical px, as CPUI's.
const PROGRESS_HEIGHT: f32 = 6.0;
/// The part of an indeterminate progress bar that is lit, and the seconds it takes to cross.
const PROGRESS_SEGMENT: f32 = 0.4;
const PROGRESS_PERIOD: f32 = 1.6;
/// Space CPUI keeps between a toast and the window's edges, in logical px.
const TOAST_MARGIN: f32 = 16.0;
/// The narrowest a toast stays readable, in logical px at 100% UI scaling.
const TOAST_READABLE_BASE: f32 = 320.0;

fn clear(color: Color) -> Color {
    color.alpha(0.0)
}

pub(crate) fn scale(theme: &SegalTheme) -> f32 {
    theme.ui_scaling_percent as f32 / 100.0
}

/// A container that assistive technology is told the role and the name of. CPUI's own containers
/// carry neither.
struct Region<F> {
    style: Style,
    body: F,
}

impl<F: FnOnce(&mut Ui<'_>)> Widget for Region<F> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.container(self.style).children_with_response(self.body).1
    }
}

pub(crate) fn region<R>(
    ui: &mut Ui<'_>,
    style: Style,
    role: Role,
    label: &str,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> R {
    region_with_response(ui, style, role, label, "", body).0
}

/// A [`region`] that also tells what the pointer does on it, with a description unless `about`
/// is empty.
pub(crate) fn region_with_response<R>(
    ui: &mut Ui<'_>,
    style: Style,
    role: Role,
    label: &str,
    about: &str,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> (R, Response) {
    let mut result = None;
    let body = |ui: &mut Ui<'_>| result = Some(body(ui));
    let mut element = ui.add(Region { style, body }).aria_role(role).aria_label(label);
    if !about.is_empty() {
        element = element.aria_description(about);
    }
    let response = element.response();
    (result.expect("a region declares its content"), response)
}

/// Controls that belong together, laid out by `style` and named `label` for assistive technology,
/// which reads them as one group. The group shows no name of its own.
pub fn group<R>(ui: &mut Ui<'_>, style: Style, label: &str, body: impl FnOnce(&mut Ui<'_>) -> R) -> R {
    region(ui, style, Role::Group, label, body)
}

/// The tab bar has a transparent background. Each tab is as tall as a compact control.
/// Dark themes raise the selected tab with `surface_elevated`; light themes use the
/// selection fill so the active tab stays distinct on light grounds.
fn tabs_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let p = theme.control_palette();
    Theme {
        muted: clear(p.surface),
        surface: if p.is_light() { p.selected } else { p.surface_elevated },
        shadow: clear(p.shadow),
        foreground: p.text,
        muted_foreground: p.secondary_text,
        radius_sm: (theme.radii.control - 2.0).max(0.0),
        control_height: base.control_height_sm + 2.0 * TAB_INSET,
        ..*base
    }
}

/// A tab bar choosing one of `tabs`, named `label` for assistive technology.
///
/// One hairline surrounds the tabs; the selected tab is raised in dark themes and uses the
/// selection fill in light themes. Tab reaches the bar once;
/// Left and Right change the tab, and Home and End go to the first and the last. Declare the
/// selected tab's page after it, in [`tab_panel`].
///
/// The bar is as wide as its tabs and takes one row of its container. Where the tabs do not fit
/// the container, they scroll sideways in that row, so no tab is dropped and the container is
/// not pushed wider.
pub fn tabs<V: PartialEq + Clone, T: Display>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut V,
    tabs: &[(V, T)],
) -> Response {
    let scoped = tabs_theme(&ui.theme(), theme);
    let mut bar = |ui: &mut Ui<'_>| {
        ui.row()
            .border(1.0, theme.control_palette().border)
            .rounded(theme.radii.control)
            .children(|ui| ui.with_theme(scoped, |ui| ui.tabs(value, tabs).aria_label(label).response()))
    };
    ui.row().w_fill().h(scoped.control_height).children(|ui| {
        if cfg!(feature = "cpui-05") {
            // CPUI scrolls the strip itself and brings the selected tab into view.
            bar(ui)
        } else {
            // CPUI 0.4 needs a separate viewport with room for the focus ring.
            ui.scroll().flex_row().w_fill().p(FOCUS_RING).offset(-FOCUS_RING, -FOCUS_RING).children(bar)
        }
    })
}

/// The page of the selected tab: a column as wide as its container, which assistive technology
/// reads as the tab panel named `label`, the tab's own words.
pub fn tab_panel<R>(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, body: impl FnOnce(&mut Ui<'_>) -> R) -> R {
    let style = Style::column().w_fill().gap(theme.spacing.small);
    region(ui, style, Role::TabPanel, label, body)
}

/// A [tab_panel] that passes the new page's fade to its body. Pass the response from
/// [tabs] each frame. A new selection replaces the previous body immediately and restarts
/// the fade. The initial page and programmatic changes without a tab event appear at rest
/// unless a fade is already running.
///
/// Use the fraction for decorative layers, keeping text, controls and focus rings opaque.
/// The in-place [Enter](crate::MotionPreset::Enter) fade also works with reduced motion.
///
/// ```
/// use segal_cpui::{cpui, SegalTheme, fading_tab_panel, tabs};
/// let theme = SegalTheme::default();
/// let mut page = 0;
/// cpui::doctest::show(move |ui| {
///     let pages = [(0, "Audio"), (1, "Display")];
///     let bar = tabs(ui, &theme, "Settings", &mut page, &pages);
///     let label = pages[page].1;
///     fading_tab_panel(ui, &theme, &bar, label, |ui, fade| {
///         ui.column().w_fill().opacity(fade).children(|ui| segal_cpui::separator(ui, &theme));
///         ui.text(label);
///     });
/// });
/// ```
pub fn fading_tab_panel<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    bar: &Response,
    label: &str,
    body: impl FnOnce(&mut Ui<'_>, f32) -> R,
) -> R {
    let spec = theme.motion.preset(crate::MotionPreset::Enter);
    let now = ui.elapsed();
    let duration = std::time::Duration::from_millis(spec.duration_ms.into());
    let fade = ui.local_mut(
        ("panel-fade", bar.id()),
        || None,
        |start| {
            if bar.changed() {
                *start = Some(now);
            }
            let Some(since) = *start else { return 1.0 };
            let elapsed = now.saturating_sub(since);
            if elapsed >= duration {
                *start = None;
                return 1.0;
            }
            spec.sample(elapsed.as_secs_f32() / duration.as_secs_f32()).opacity
        },
    );
    if fade < 1.0 {
        ui.request_repaint();
    }
    tab_panel(ui, theme, label, |ui| body(ui, fade))
}

/// The width of the settings' navigation rail at the theme's UI scaling.
pub fn sidebar_width(theme: &SegalTheme) -> f32 {
    (SIDEBAR_WIDTH_BASE * scale(theme)).round()
}

/// The theme CPUI's sidebar items are drawn with: rows as high as a control, the control radius,
/// and the selection's fill, which CPUI also shows at half strength under the pointer.
fn sidebar_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let p = theme.control_palette();
    Theme {
        muted: p.selected,
        foreground: p.text,
        muted_foreground: p.secondary_text,
        radius_sm: theme.radii.control,
        row_height: base.control_height,
        ..*base
    }
}

/// A navigation rail `width` wide and as tall as its container, on the rail's ground, named
/// `label` for assistive technology. What does not fit scrolls.
///
/// Declare [`sidebar_group`]s and [`sidebar_item`]s in it. [`sidebar_width`] is the width
/// `DESIGN.md` gives the settings' rail.
pub fn sidebar<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    width: f32,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> R {
    let style = Style::column().w(width.max(0.0)).h_fill().bg(theme.palette.rail);
    region(ui, theme.panel_background(style), Role::Navigation, label, |ui| {
        ui.scroll().fill().p(theme.spacing.small).gap(theme.spacing.small + theme.spacing.xsmall).children(body)
    })
}

/// A group of sidebar items under its name, which is quieter than the items. Assistive
/// technology reads the group by that name.
pub fn sidebar_group<R>(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, body: impl FnOnce(&mut Ui<'_>) -> R) -> R {
    named_sidebar_group(ui, theme, label, |_| {}, body).1
}

/// A [`sidebar_group`] with one button at the end of its name, such as one that adds an item.
/// `action` names the button and is its tooltip. Returns the button's response and what `body`
/// returns.
pub fn sidebar_group_with_action<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    (icon, action): (IconName, &str),
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> (Response, R) {
    // The button is as tall as the row it stands in, so the name keeps its place.
    let side = (GROUP_LABEL_HEIGHT_BASE * scale(theme)).round().max(GROUP_LABEL_HEIGHT_BASE);
    let scoped = Theme { control_height_sm: side, spacing: 0.0, ..ui.theme() };
    let button = |ui: &mut Ui<'_>| {
        ui.with_theme(scoped, |ui| {
            ui.button("").small().ghost().icon(icon).icon_only().aria_label(action).tooltip(action).response()
        })
    };
    named_sidebar_group(ui, theme, label, button, body)
}

fn named_sidebar_group<A, R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    action: impl FnOnce(&mut Ui<'_>) -> A,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> (A, R) {
    let style = Style::column().w_fill().gap(theme.spacing.xsmall);
    region(ui, style, Role::Group, label, |ui| {
        let row = ui.row().w_fill().min_h((GROUP_LABEL_HEIGHT_BASE * scale(theme)).round()).px(ITEM_PADDING);
        let action = row.items_center().children(|ui| {
            ui.row().w_fill().children(|ui| {
                ui.text(label)
                    .text_size(theme.typography.description)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.palette.secondary_text)
                    .aria_label(label)
                    .tooltip(label)
                    .truncate();
            });
            action(ui)
        });
        (action, body(ui))
    })
}

// Keep CPUI's link, keyboard handling and hit area stationary. Sibling
// entries share the last selected row in this column.
fn sidebar_link(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    selected: bool,
    draw: impl FnOnce(&mut Ui<'_>) -> Response,
) -> Response {
    let mut selection = ui.local("segal.sidebar.selection", RowSelection::default);
    let response = selection.row(ui, theme, selected, |ui, moving| {
        let mut scoped = sidebar_theme(&ui.theme(), theme);
        if moving {
            scoped.muted = theme.palette.rail;
        }
        ui.with_theme(scoped, draw)
    });
    if selected {
        ui.local_mut("segal.sidebar.selection", RowSelection::default, |state| *state = selection);
    }
    response
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RowSelection {
    last: Option<cpui::Id>,
    slide: crate::motion::SelectionSlide,
}

impl RowSelection {
    pub(crate) fn row(
        &mut self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        selected: bool,
        draw: impl FnOnce(&mut Ui<'_>, bool) -> Response,
    ) -> Response {
        ui.stack().w_fill().children(|ui| {
            // Measure first, then draw the selected background only once. Do not
            // animate the first appearance of a row or movement caused by scroll.
            let row = ui.local("row-position", || None::<(cpui::Id, f32)>);
            let offset = if let Some((id, y)) = row.filter(|_| selected) {
                let changed = self.last.replace(id).is_some_and(|old| old != id);
                self.slide.offset(ui, theme.motion, y, changed)
            } else {
                0.
            };
            let response = draw(ui, offset != 0.);
            let measured = (response.rect().h > 0.).then_some((response.id(), response.rect().y));
            ui.local_mut("row-position", || measured, |r| *r = measured);
            if offset != 0. {
                // The outline can cross another label without covering it.
                ui.row()
                    .absolute()
                    .inset(0.)
                    .offset(0., offset)
                    .rounded(theme.radii.control)
                    .bg(theme.palette.selected.alpha(0.36))
                    .border(1., theme.palette.primary.alpha(0.8));
            }
            response
        })
    }
}

/// One page of a navigation rail: a row that sets `current` to `value` on a click, or on Space
/// or Enter while it has the keyboard, and carries the selection's fill while they are equal.
///
/// The name stays on one line and ends in an ellipsis where the rail is too narrow for it.
pub fn sidebar_item<V: PartialEq>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    current: &mut V,
    value: V,
    label: &str,
    icon: Option<IconName>,
) -> Response {
    sidebar_link(ui, theme, *current == value, |ui| {
        let item = ui.sidebar_item(current, value, label);
        match icon {
            Some(icon) => item.icon(icon).response(),
            None => item.response(),
        }
    })
}

/// Width of the settings' icon rail in logical px at 100% UI scaling (`DESIGN.md` "Layout": the
/// rail a narrow window shows, which widens over the page for the pointer and the keyboard).
pub const SIDEBAR_COMPACT_WIDTH_BASE: f32 = 56.0;

/// Minimum inner width of a compact sidebar row so CPUI's fixed horizontal item padding (8 px on
/// each side) and 13 px icon fit without clipping at low UI scaling.
const SIDEBAR_COMPACT_ITEM_MIN_WIDTH: f32 = 29.0;

/// The width of the settings' icon rail at the theme's UI scaling.
pub fn sidebar_compact_width(theme: &SegalTheme) -> f32 {
    let min_width = (2.0 * theme.spacing.small + SIDEBAR_COMPACT_ITEM_MIN_WIDTH).ceil();
    (SIDEBAR_COMPACT_WIDTH_BASE * scale(theme)).round().max(min_width)
}

/// A group of sidebar items in the icon rail, which has no room for the group's name: a hairline
/// stands where [`sidebar_group`] has the name, as high as it, so the items do not move when the
/// rail widens. Assistive technology still reads the group by its name.
pub fn sidebar_group_rule<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> R {
    let style = Style::column().w_fill().gap(theme.spacing.xsmall);
    region(ui, style, Role::Group, label, |ui| {
        ui.row().w_fill().h((GROUP_LABEL_HEIGHT_BASE * scale(theme)).round()).px(ITEM_PADDING).items_center().children(
            |ui| {
                ui.row().w_fill().h(1.0).bg(theme.control_palette().border).children(|_| {});
            },
        );
        body(ui)
    })
}

/// What a [`sidebar_entry`] shows and is called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SidebarEntry<'a> {
    /// The words on the row.
    pub label: &'a str,
    /// The name for assistive technology, which is also the tooltip when the row does not show
    /// it in full: a longer name than `label`, or the row of an icon rail.
    pub name: &'a str,
    pub icon: Option<IconName>,
    /// The row of an icon rail: the icon alone.
    pub compact: bool,
}

/// One page of a navigation rail, as [`sidebar_item`], whose row may show less than its name:
/// a shorter label, or only its icon in an icon rail. The name is what assistive technology reads
/// and what the tooltip says.
pub fn sidebar_entry<V: PartialEq>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    current: &mut V,
    value: V,
    entry: SidebarEntry<'_>,
) -> Response {
    sidebar_link(ui, theme, *current == value, |ui| {
        let shown = if entry.compact { "" } else { entry.label };
        let mut item = ui.sidebar_item(current, value, shown).aria_label(entry.name);
        if entry.compact || entry.name != entry.label {
            item = item.tooltip(entry.name);
        }
        match entry.icon {
            Some(icon) => item.icon(icon).response(),
            None => item.response(),
        }
    })
}

/// A row of a navigation rail that does something instead of opening a page, such as showing more
/// of the rail: shaped as [`sidebar_entry`]'s rows, so an icon rail keeps its column, and read by
/// assistive technology as a button named `entry.name`. `tooltip` says what pressing it does.
///
/// Returns its response and whether it was pressed this frame, by the pointer or with Space or
/// Enter while it has the keyboard.
pub fn sidebar_action(ui: &mut Ui<'_>, theme: &SegalTheme, entry: SidebarEntry<'_>, tooltip: &str) -> (Response, bool) {
    let scoped = sidebar_theme(&ui.theme(), theme);
    ui.with_theme(scoped, |ui| {
        // CPUI's row sets its value when pressed: a value it never holds makes every press count.
        let mut pressed = false;
        let shown = if entry.compact { "" } else { entry.label };
        let item =
            ui.sidebar_item(&mut pressed, true, shown).aria_role(Role::Button).aria_label(entry.name).tooltip(tooltip);
        let response = match entry.icon {
            Some(icon) => item.icon(icon).response(),
            None => item.response(),
        };
        (response, response.changed())
    })
}

/// The theme CPUI's accordion is drawn with for a [`fold`]: the title's ground under the pointer
/// is the lists' hover ground, and its arrow is as quiet as the secondary text.
fn fold_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let p = theme.control_palette();
    Theme {
        muted: p.secondary_hover,
        foreground: p.text,
        muted_foreground: p.secondary_text,
        radius_sm: theme.radii.control,
        ..*base
    }
}

/// A part of a page that is kept closed until it is asked for: a bar with `title` and an arrow,
/// which shows `body` under it while `open`. A click on the bar, or Space or Enter while it has
/// the keyboard, changes `open`; the caller may change it too, to open the fold around something
/// it leads to. Assistive technology reads the bar as a button that is expanded or collapsed.
///
/// Returns what `body` returns, or `None` while closed. The height follows the theme's motion,
/// and changes at once under reduced motion.
///
/// To place a focusable info icon directly after `title` with a tooltip hint, use
/// [`fold_with_hint`].
pub fn fold<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    title: &str,
    open: &mut bool,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    fold_with_hint(ui, theme, title, None, open, body)
}

/// A [`fold`] with an optional hint tucked behind a focusable info icon placed directly after
/// `title` (matching [`crate::setting_group_with_hint`]).
///
/// When `hint` is `None`, renders identically to [`fold`]. When `hint` is `Some(words)`, the
/// info icon sits immediately beside `title`, exposes `words` via [`tooltip`] on hover or
/// keyboard focus, and stays clear of the trailing chevron even on narrow windows.
pub fn fold_with_hint<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    title: &str,
    hint: Option<&str>,
    open: &mut bool,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    let outer = ui.theme();
    let scoped = fold_theme(&outer, theme);
    let mut section = open.then_some(0);
    let result = ui.column().w_fill().bg(theme.control_palette().surface).rounded(theme.radii.group).children(|ui| {
        let bar_w = ui.available_width();
        let result = ui.with_theme(scoped, |ui| {
            // What stands in the fold keeps the look it has anywhere else.
            ui.accordion()
                .value(&mut section)
                .children(|sections| sections.item(title).children(|ui| ui.with_theme(outer, body)))
        });
        if let Some(words) = hint {
            // Place the info mark immediately after the title text (matching TooltipLabel)
            // while keeping clear of CPUI's trailing 10 px chevron and 8 px gap/padding.
            let icon_size = (theme.typography.description + 2.0).max(12.0);
            let icon_gap = theme.spacing.xsmall + 2.0;
            let hit = icon_size.max(24.0);
            let pad = (hit - icon_size) * 0.5;
            let font = cpui::Font::ui(scoped.font_size).weight(FontWeight::MEDIUM);
            let title_w = ui.font_system().measure(font, title).ceil();
            let desired_left = (ITEM_PADDING + title_w + icon_gap - pad).max(ITEM_PADDING);
            let icon_left = if bar_w > 0.0 {
                let max_left = (bar_w - ITEM_PADDING - 10.0 - 8.0 - hit).max(ITEM_PADDING);
                desired_left.min(max_left)
            } else {
                desired_left
            };
            let icon_top = 4.0 + ((scoped.row_height - hit) * 0.5).max(0.0);
            let icon_color = theme.palette.description_text;
            let mark = ui.row().absolute().left(icon_left).top(icon_top).children(|ui| {
                ui.canvas(hit, hit)
                    .rounded(hit * 0.5)
                    .focusable()
                    .aria_role(Role::Button)
                    .aria_label(title)
                    .aria_description(words)
                    .paint(|p| {
                        let color = if p.response().focused() || p.response().hovered() {
                            p.theme().foreground
                        } else {
                            icon_color
                        };
                        p.icon(IconName::Info, Rect::new(pad, pad, icon_size, icon_size), color);
                    })
            });
            tooltip(ui, theme, &mark, words).window_delay().side(cpui::Side::Bottom).align(cpui::Align::Start);
        }
        result
    });
    *open = section == Some(0);
    if *open { result } else { None }
}

/// A compact outline toggle by default. Icon-only controls keep their label as a tooltip.
#[derive(Clone, Copy, Default)]
pub struct ToggleOptions {
    pub icon: Option<IconName>,
    pub icon_only: bool,
    pub ghost: bool,
    pub standard: bool,
    pub disabled: bool,
}

/// A latching button. Use a switch for an immediate settings change.
pub fn toggle(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, value: &mut bool, options: ToggleOptions) -> Response {
    let p = theme.control_palette();
    let scoped = Theme {
        secondary: p.selected,
        muted: p.secondary_hover,
        foreground: p.text,
        muted_foreground: p.secondary_text,
        border_strong: if *value { p.primary } else { p.border },
        radius: theme.radii.control,
        ..ui.theme()
    };
    ui.with_theme(scoped, |ui| {
        let button = ui.toggle(value, label).disabled(options.disabled);
        let button = if options.standard { button } else { button.small() };
        let button = if options.ghost { button } else { button.outline() };
        match options.icon {
            Some(icon) if options.icon_only => button.icon(icon).icon_only().tooltip(label).response(),
            Some(icon) => button.icon(icon).response(),
            None => button.response(),
        }
    })
}

/// A full-width, non-searchable choice. The arrows skip unavailable values.
/// CPUI uses the same surface and border for the trigger and its list.
pub fn select<V: PartialEq + Clone, T: Display>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut V,
    options: &[(V, T)],
    unavailable: &[V],
) -> Response {
    let p = theme.control_palette();
    let scoped = Theme {
        surface: theme.modal_surface(),
        border: p.dialog_border,
        radius: theme.radii.control,
        ..combobox_theme(&ui.theme(), theme)
    };
    ui.with_theme(scoped, |ui| {
        ui.select(value, options).disabled_options(unavailable).w_fill().aria_label(label).response()
    })
}

/// One setting value. A disabled segment stays visible in the group.
#[derive(Clone, Copy)]
pub struct Segment<'a, V> {
    pub value: V,
    pub label: &'a str,
    pub icon: Option<IconName>,
    pub disabled: bool,
}
impl<'a, V> Segment<'a, V> {
    pub fn new(value: V, label: &'a str) -> Self {
        Self { value, label, icon: None, disabled: false }
    }
}

/// An exclusive setting, with equal-width segments on a neutral track.
pub fn segmented<V: PartialEq + Clone>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut V,
    items: &[Segment<'_, V>],
    compact: bool,
) -> bool {
    let p = theme.control_palette();
    let scoped = Theme {
        muted: p.rail,
        surface: p.surface_elevated,
        foreground: p.text,
        muted_foreground: p.description_text,
        ..ui.theme()
    };
    let height = if compact { scoped.control_height_sm } else { scoped.control_height };
    let scoped = if theme.glass {
        Theme {
            muted: p.surface.alpha(0.18),
            surface: p.surface_elevated.alpha(0.45),
            radius: height * 0.5,
            radius_sm: height * 0.5,
            muted_foreground: p.secondary_text,
            ..scoped
        }
    } else {
        scoped
    };
    ui.with_theme(scoped, |ui| {
        let track = ui.stack().w_fill().when(theme.glass, |s| s.rounded(scoped.radius).shadow(15., 5., p.shadow));
        track.children(|ui| {
            let selected = items.iter().position(|item| item.value == *value);
            // Retain measured positions in track coordinates. A change of size
            // follows layout at once, only a change of selection starts travel.
            let (mut rects, previous, mut slide) = ui.local_mut(
                "segal.segment.selection",
                || (Vec::<Rect>::new(), None::<usize>, crate::motion::SelectionSlide::default()),
                |state| (std::mem::take(&mut state.0), state.1, state.2),
            );
            let pill = selected.and_then(|index| rects.get(index)).copied().filter(|r| r.w > 1.).map(|mut r| {
                let changed = previous.is_some() && previous != selected && rects.len() == items.len();
                r.x += slide.offset(ui, theme.motion, r.x, changed);
                r
            });
            // CPUI owns the radio group, including focus, icons and labels.
            // Supply the track and moving card below it so the rim moves with the fill.
            let mut controls = scoped;
            let mut layer = Style::stack().absolute().inset(0.);
            if pill.is_some() {
                layer = layer.bg(scoped.muted).rounded(scoped.radius);
                controls.muted = clear(scoped.muted);
                controls.surface = clear(scoped.surface);
                controls.shadow = clear(scoped.shadow);
            }
            ui.container(layer).children(|ui| {
                if let Some(r) = pill {
                    ui.row()
                        .absolute()
                        .left(r.x)
                        .top(r.y)
                        .w(r.w)
                        .h(r.h)
                        .rounded(scoped.radius_sm)
                        .bg(scoped.surface)
                        .shadow(4., 1., scoped.shadow);
                }
            });
            rects.clear();
            let changed = ui.with_theme(controls, |ui| {
                let group = ui.segmented(value).w_fill().aria_label(label);
                let group = if compact { group.small() } else { group };
                group.children(|group| {
                    for item in items {
                        let button = group.item(item.value.clone(), item.label).disabled(item.disabled);
                        let button = if let Some(icon) = item.icon { button.icon(icon) } else { button };
                        rects.push(button.response().rect());
                    }
                })
            });
            let overlay = ui.canvas(Sizing::FILL, Sizing::FILL).pointer_events_none().paint(|painter| {
                if let Some(r) = pill {
                    if theme.glass {
                        let (w, h) = painter.size();
                        SegalTheme::glass_rim(painter, Rect::new(0., 0., w, h), 1.);
                        SegalTheme::glass_rim(painter, r, 1.5);
                    } else {
                        let mut edge = cpui::Path::new();
                        edge.rounded_rect(Rect::new(r.x + 0.5, r.y + 0.5, r.w - 1., r.h - 1.), scoped.radius_sm);
                        painter.stroke_path(&edge, cpui::StrokeStyle::new(1.), p.field_border);
                    }
                }
            });
            for r in &mut rects {
                r.x -= overlay.rect().x;
                r.y -= overlay.rect().y;
            }
            ui.local_mut(
                "segal.segment.selection",
                || (Vec::new(), None, slide),
                |state| *state = (rects, selected, slide),
            );
            changed
        })
    })
}

/// Validation and supporting text for a [field].
#[derive(Clone, Copy, Debug, Default)]
pub struct FieldOptions<'a> {
    pub required: bool,
    pub hint: Option<&'a str>,
    pub error: Option<&'a str>,
    /// Keep the hint visible above an error. The error still takes priority for assistive technology.
    pub show_hint_on_error: bool,
}

/// Stack a label, one control and its supporting text. By default an error replaces the hint.
/// Give the control the same accessible name. Its own edit mode stays in effect.
pub fn field<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    options: FieldOptions<'_>,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> R {
    let p = theme.palette;
    let scoped =
        Theme { danger: p.state_failed, foreground: p.text, muted_foreground: p.description_text, ..ui.theme() };
    let hint = options.hint.filter(|_| options.error.is_none() || options.show_hint_on_error);
    ui.with_theme(scoped, |ui| {
        ui.field(label)
            .when(options.required, |f| f.required())
            .when_some(hint, |f, text| f.description(text))
            .when_some(options.error, |f, text| f.error(text))
            .children(body)
    })
}

/// The default is the same icon-free layout as [crate::empty_search].
#[derive(Clone, Copy, Default)]
pub enum EmptyKind {
    #[default]
    Search,
    Unconfigured {
        icon: IconName,
        compact: bool,
    },
}

/// Explain why a list or resource is empty. The caller supplies the text and action.
/// Use [crate::empty_search] for a ready-made clear button that fits narrow columns.
pub fn empty<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    kind: EmptyKind,
    title: &str,
    hint: &str,
    action: impl FnOnce(&mut Ui<'_>) -> R,
) -> R {
    let glyph = |ui: &mut Ui<'_>| {
        if let EmptyKind::Unconfigured { icon, .. } = kind {
            ui.icon(icon).size(theme.typography.heading).text_color(theme.palette.description_text);
        }
    };
    if matches!(kind, EmptyKind::Unconfigured { compact: true, .. }) {
        ui.row().w_fill().gap(theme.spacing.small).items_center().children(|ui| {
            glyph(ui);
            ui.column().w_fill().gap(theme.spacing.xsmall).children(|ui| {
                ui.text(title).w_fill().font_medium().aria_role(Role::Heading).aria_label(title);
                ui.text(hint)
                    .w_fill()
                    .text_size(theme.typography.description)
                    .text_color(theme.palette.description_text);
            });
            action(ui)
        })
    } else {
        ui.column().w_fill().items_center().gap(theme.spacing.small).children(|ui| {
            glyph(ui);
            crate::conversation::empty_copy(ui, theme, title, hint);
            action(ui)
        })
    }
}

fn popup_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let shadow = theme.control_palette().shadow;
    Theme { shadow: shadow.alpha(shadow.a * 0.5), ..dialog_theme(base, theme) }
}

/// Anchor a lightweight panel to a button. Escape restores focus to the trigger.
/// Pass `None` to fit the content or a width in logical pixels for controls that fill their parent.
/// Use [Ui::close_popover] for an explicit close or apply action.
pub fn popover<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    trigger: &Response,
    width: impl Into<Option<f32>>,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    let outer = ui.theme();
    ui.with_theme(popup_theme(&outer, theme), |ui| {
        let panel = ui.popover(trigger);
        let panel = match width.into() {
            Some(width) => panel.w(width),
            None => panel,
        };
        panel.children(|ui| ui.with_theme(outer, on_raised(theme, body)))
    })
}

pub(crate) fn menu_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let p = theme.control_palette();
    Theme { muted: p.secondary_hover, danger: p.state_failed, ..popup_theme(base, theme) }
}

/// Open commands at the pointer when the user right-clicks the target.
/// Use [PointMenu](crate::PointMenu) for an explicit position.
pub fn context_menu<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    target: &Response,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    ui.with_theme(menu_theme(&ui.theme(), theme), |ui| ui.context_menu(target).children(on_raised(theme, body)))
}

/// A command menu. CPUI handles arrow navigation, activation and dismissal.
pub fn dropdown_menu<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    trigger: &Response,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    ui.with_theme(menu_theme(&ui.theme(), theme), |ui| ui.dropdown_menu(trigger).children(on_raised(theme, body)))
}

/// A group label with optional keycaps. For a command's own binding use [MenuItemOptions::shortcut].
pub fn menu_heading(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, keys: &[&str]) {
    if keys.is_empty() {
        ui.menu_label(label);
    } else {
        ui.row().w_fill().items_center().children(|ui| {
            ui.menu_label(label);
            ui.spacer();
            kbd(ui, theme, keys);
        });
    }
}

/// Separate adjacent groups without adding a focus stop.
pub fn menu_separator(ui: &mut Ui<'_>, theme: &SegalTheme) {
    ui.with_theme(Theme { border: theme.control_palette().border, ..ui.theme() }, |ui| ui.menu_separator());
}

#[derive(Default)]
pub struct MenuItemOptions<'a> {
    pub icon: Option<IconName>,
    pub shortcut: Option<cpui::Shortcut>,
    pub checked: Option<bool>,
    /// Disable the command and explain why on hover and to assistive technology.
    pub disabled_reason: Option<&'a str>,
    pub destructive: bool,
}

/// A checkable command stays open. The caller owns both its state and any keyboard shortcut.
pub fn menu_item(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, options: MenuItemOptions<'_>) -> Response {
    let scoped = Theme { danger: theme.palette.state_failed, ..ui.theme() };
    ui.with_theme(scoped, |ui| {
        let row = |ui: &mut Ui<'_>| {
            let mut item = ui.menu_item(label);
            if let Some(icon) = options.icon {
                item = item.icon(icon);
            }
            if let Some(key) = options.shortcut {
                item = item.shortcut(key);
            }
            if let Some(checked) = options.checked {
                item = item.checked(checked);
            }
            if let Some(reason) = options.disabled_reason {
                item = item.disabled(true).aria_description(reason);
            }
            if options.destructive {
                item = item.danger();
            }
            item.response()
        };
        if let Some(reason) = options.disabled_reason {
            // Disabled menu rows do not receive pointer events. Keep the command inert
            // and use the surrounding box only as the tooltip anchor.
            let (item, anchor) = ui.column().w_fill().children_with_response(row);
            tooltip(ui, theme, &anchor, reason);
            item
        } else {
            row(ui)
        }
    })
}

/// The horizontal edge from which a modal sheet enters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetEdge {
    Left,
    Right,
}

/// A modal side panel controlled by [Ui::open_dialog] and [Ui::close_dialog].
/// Use [focus_when_shown] on its first control and a filling scroll area above [sheet_footer].
pub fn sheet<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    key: impl Hash,
    title: &str,
    edge: SheetEdge,
    width: f32,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    let side = match edge {
        SheetEdge::Left => cpui::Side::Left,
        SheetEdge::Right => cpui::Side::Right,
    };
    let outer = ui.theme();
    ui.with_theme(dialog_theme(&outer, theme), |ui| {
        ui.sheet(key).side(side).size(width).title(title).children(|ui| ui.with_theme(outer, on_raised(theme, body)))
    })
}

/// A separator and end-aligned actions shared by sheets and workspace detail panels.
pub fn sheet_footer<R>(ui: &mut Ui<'_>, theme: &SegalTheme, body: impl FnOnce(&mut Ui<'_>) -> R) -> R {
    separator(ui, theme);
    ui.row()
        .w_fill()
        .px(theme.spacing.medium)
        .py(theme.spacing.small)
        .justify_end()
        .items_center()
        .gap(theme.spacing.small)
        .children(body)
}

/// The combobox border lightens on hover. The row under the pointer or keyboard focus
/// uses the list hover color.
fn combobox_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let p = theme.control_palette();
    Theme {
        surface: p.surface,
        border: p.field_border,
        border_strong: p.description_text,
        muted: p.secondary_hover,
        foreground: p.text,
        muted_foreground: p.description_text,
        ..*base
    }
}

/// A choice among many that is found by name: a field as wide as its container that lists
/// `options` under it and filters them by what is typed. `label` names it for assistive
/// technology, and `placeholder` shows while nothing is chosen.
///
/// Up and Down open the list and move through it, Enter chooses, and Escape closes the list and
/// puts the chosen option back in the field, which keeps the keyboard.
pub fn combobox<V: PartialEq + Clone, T: Display>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    placeholder: &str,
    value: &mut V,
    options: &[(V, T)],
) -> Response {
    let scoped = combobox_theme(&ui.theme(), theme);
    ui.with_theme(scoped, |ui| {
        let field = ui.combobox(value, options).placeholder(placeholder).w_fill();
        field.aria_label(label).response()
    })
}

/// Find a settings page by name. Returns its ID only on activation, so the same
/// destination can be requested again. The host owns navigation and shortcuts.
/// Typing filters the list, arrows move through matches and Escape cancels.
/// The field returns to its prompt after a choice.
pub fn settings_command<'a, V: PartialEq, T: Display>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    prompt: &str,
    pages: &'a [(V, T)],
) -> Option<&'a V> {
    // None is the resting state. Borrow IDs so activating a command never clones app data.
    let options: Vec<_> = pages.iter().map(|(id, label)| (Some(id), label)).collect();
    let mut requested = None;
    combobox(ui, theme, prompt, prompt, &mut requested, &options);
    requested
}

/// Glass dialogs and sheets share a tint and shadow above the scrim.
/// The panel title uses Segal's title size.
fn dialog_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let p = theme.palette;
    // CPUI sets a panel's title half way between body text and a heading.
    let title = theme.typography.title - theme.typography.body;
    Theme {
        surface: theme.modal_surface(),
        border: p.dialog_border,
        shadow: if theme.glass { p.shadow.alpha(0.16) } else { clear(p.shadow) },
        scrim: p.scrim,
        foreground: p.text,
        muted_foreground: p.description_text,
        radius_lg: theme.radii.dialog,
        font_size_heading: base.font_size + 2.0 * title,
        ..*base
    }
}

/// Width presets for [`dialog_with`].
///
/// Preset widths scale with the theme's UI scaling; [`Self::Custom`] uses the supplied logical
/// pixel width directly. On CPUI 0.4, dialog width is fixed by CPUI and this setting has no
/// effect.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum DialogSize {
    /// Compact dialog for confirmations, consent or short inputs (420 logical px at 100%).
    Small,
    /// Standard dialog width matching CPUI's default (512 logical px at 100%).
    #[default]
    Medium,
    /// Wide dialog for viewing details, logs or multi-section content (680 logical px at 100%).
    Large,
    /// Explicit width in logical pixels (clamped by CPUI to the window width).
    Custom(f32),
}

impl DialogSize {
    /// Target dialog width in logical pixels for `theme`.
    pub fn width(self, theme: &SegalTheme) -> f32 {
        match self {
            Self::Small => (420.0 * scale(theme)).round(),
            Self::Medium => (512.0 * scale(theme)).round(),
            Self::Large => (680.0 * scale(theme)).round(),
            Self::Custom(width) => width.max(1.0),
        }
    }
}

/// Configuration for [`dialog_with`].
///
/// Supports two modal patterns:
/// - Viewing modal: `close_button: true` (top-right close button inline with the title).
/// - Confirmation, consent or input modal: `close_button: false` with end-aligned actions inside
///   [`dialog_footer`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DialogOptions<'a> {
    pub size: DialogSize,
    /// Show a top-right close button inline with the title. Clicking it closes the dialog.
    pub close_button: bool,
    /// Accessible name and tooltip for the close button. Defaults to CPUI's locale `close`.
    pub close_label: Option<&'a str>,
}

/// A modal dialog over the window, shown while the dialog `key` is open
/// ([`Ui::open_dialog`], [`Ui::close_dialog`]). `title` heads it and names it for assistive
/// technology. Returns what `body` returns, or `None` while closed.
///
/// The keyboard stays inside while it is open. Escape or a press on the dimmed window closes it,
/// and the focus goes back to the widget that had it. CPUI does not move the focus into the
/// dialog by itself: give its first control to [`focus_when_shown`].
///
/// For size presets or a top-right close button, use [`dialog_with`]. Pair confirmation, consent
/// or input dialogs with [`dialog_footer`].
pub fn dialog<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    key: impl Hash,
    title: &str,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    dialog_with(ui, theme, key, title, DialogOptions::default(), body)
}

/// A [`dialog`] with size and close-button options.
pub fn dialog_with<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    key: impl Hash,
    title: &str,
    options: DialogOptions<'_>,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    let outer = ui.theme();
    let scoped = dialog_theme(&outer, theme);
    let close_label = options.close_label.unwrap_or(ui.locale().close);
    let mut close_clicked = false;
    // The panel is the dialog's; what stands in it keeps the look it has anywhere else.
    let result = ui.with_theme(scoped, |ui| {
        let dialog = ui.dialog(&key).title(title);
        #[cfg(feature = "cpui-05")]
        let dialog = {
            let dialog = if options.size != DialogSize::Medium || theme.ui_scaling_percent != 100 {
                dialog.w(options.size.width(theme))
            } else {
                dialog
            };
            dialog.panel(|style| theme.panel_background(style).bg(scoped.surface))
        };
        dialog.children(|ui| {
            ui.with_theme(
                outer,
                on_raised(theme, |ui| {
                    let result = body(ui);
                    if options.close_button {
                        let pad = scoped.spacing * 2.5;
                        let title_h = theme.typography.title * 1.4;
                        let close_top = (pad + (title_h - outer.control_height_sm) * 0.5).max(theme.spacing.small);
                        let close_theme = Theme { spacing: 0.0, ..ui.theme() };
                        let btn = ui.row().absolute().top(close_top).right(pad).children(|ui| {
                            ui.with_theme(close_theme, |ui| {
                                ui.button("")
                                    .w(close_theme.control_height_sm)
                                    .small()
                                    .ghost()
                                    .icon(IconName::Close)
                                    .aria_label(close_label)
                                    .response()
                            })
                        });
                        tooltip(ui, theme, &btn, close_label).window_delay();
                        if btn.clicked() {
                            close_clicked = true;
                        }
                    }
                    result
                }),
            )
        })
    });
    if close_clicked {
        ui.close_dialog(&key);
    }
    result
}

/// A separator and end-aligned action row for [`dialog`] and [`dialog_with`].
///
/// Places actions horizontally on the right (wrapping cleanly on narrow windows) for
/// confirmation, consent and input modals.
pub fn dialog_footer<R>(ui: &mut Ui<'_>, theme: &SegalTheme, body: impl FnOnce(&mut Ui<'_>) -> R) -> R {
    ui.column().w_fill().gap(theme.spacing.medium).children(|ui| {
        separator(ui, theme);
        ui.flow().w_fill().justify_end().items_center().gap(theme.spacing.small).children(body)
    })
}

/// `body` for a panel as light as a tooltip is elsewhere, such as a dialog: the tooltips opened in
/// it are one step lighter, so that their edge shows on it.
pub fn on_raised<R>(theme: &SegalTheme, body: impl FnOnce(&mut Ui<'_>) -> R) -> impl FnOnce(&mut Ui<'_>) -> R {
    let tooltip = theme.palette.secondary_hover;
    move |ui| {
        let base = ui.theme();
        ui.with_theme(Theme { tooltip, ..base }, body)
    }
}

/// The words of a [`confirm_dialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfirmDialog<'a> {
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub cancel: &'a str,
    pub confirm: &'a str,
    /// The action cannot be undone: the confirming button's words take the failed color, and
    /// the cancelling one the focus.
    pub destructive: bool,
}

/// A modal question with two buttons, shown while the dialog `key` is open. Returns whether it
/// was confirmed this frame, which also closes it.
///
/// The confirming button has the focus when it opens, or the cancelling one when the action is
/// [destructive](ConfirmDialog::destructive). Escape cancels; a press outside does nothing.
pub fn confirm_dialog(ui: &mut Ui<'_>, theme: &SegalTheme, key: impl Hash, dialog: ConfirmDialog<'_>) -> bool {
    let mut scoped = dialog_theme(&ui.theme(), theme);
    if dialog.destructive {
        scoped = destructive_confirm_theme(&scoped, theme);
    }
    ui.with_theme(scoped, |ui| {
        let mut alert = ui.alert_dialog(key, dialog.title).cancel(dialog.cancel).confirm(dialog.confirm);
        if let Some(description) = dialog.description {
            alert = alert.description(description);
        }
        if dialog.destructive {
            alert = alert.danger();
        }
        alert.confirmed()
    })
}

/// The theme of a destructive [`confirm_dialog`]: CPUI fills its confirming button with the
/// danger colors, and ASTAROT's destructive action is red words on no fill (`DESIGN.md`
/// "Components"). The button rests on the dialog's own ground, takes the surface under the
/// pointer and the canvas when pressed. The text reaches 4.5:1 on all three backgrounds.
/// CPUI draws no border around the button.
fn destructive_confirm_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let p = theme.palette;
    Theme {
        danger: p.dialog,
        danger_hover: p.surface,
        danger_active: p.canvas,
        danger_foreground: p.state_failed,
        ..*base
    }
}

/// Gives the widget of `response` the keyboard in the frame it first appears, as the first
/// control of a [`dialog`] takes it when the dialog opens.
pub fn focus_when_shown(ui: &mut Ui<'_>, response: &Response) {
    let rect = response.rect();
    if rect.w <= 0.0 && rect.h <= 0.0 {
        ui.focus(response);
    }
}

/// What a [`toast`] tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastTone {
    /// Something to know: an information mark in the text color.
    Info,
    /// Something worked: a check in the accent color.
    Success,
    /// Something needs care.
    Warning,
    /// Something failed. Screen readers announce it at once.
    Failed,
}

cpui::actions! {
    enum ToastAction {
        Dismiss = "segal.dismiss-toast",
    }
}

/// A notice shown for a few seconds where [`place_toasts`] put the notices. Its words are its
/// name for assistive technology, which announces it as a status.
///
/// Returns CPUI's toast to set up further (a second line, an action, a key, how long it stays);
/// it is shown when dropped. Call once per event. The default action is the locale's OK
/// button. A custom action replaces it and keeps the four-second timeout unless overridden.
pub fn toast<'u, 'a>(ui: &'u mut Ui<'a>, tone: ToastTone, text: impl Display) -> Toast<'u, 'a> {
    let notice = compact_toast(ui, tone, text);
    if matches!(tone, ToastTone::Info) { notice.icon(IconName::Info) } else { notice }
}

/// A [`toast`] with no leading icon on informational messages.
pub fn compact_toast<'u, 'a>(ui: &'u mut Ui<'a>, tone: ToastTone, text: impl Display) -> Toast<'u, 'a> {
    // CPUI 0.4 skips the transparent corner button on Tab until the pointer enters.
    // An action closes its toast on Enter or Escape and can be replaced by the caller.
    let ok = ui.locale().ok;
    let toast = ui.toast(text).action(ok, ToastAction::Dismiss).duration(std::time::Duration::from_secs(4));
    match tone {
        ToastTone::Info => toast,
        ToastTone::Success => toast.primary().icon(IconName::Success),
        ToastTone::Warning => toast.warning(),
        ToastTone::Failed => toast.danger(),
    }
}

/// Where the notices show (`DESIGN.md` "Layout": notices do not cover controls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastPlacement {
    /// On the main page: at the top of the conversation, under the bars and beside the rail.
    Conversation,
    /// In the settings: at the bottom of the content column, beside the rail.
    Settings,
}

/// Puts the notices where `placement` has them, clear of a rail `rail_width` wide on the left
/// and of bars `bars_height` high at the top, in logical px. Call it every frame.
///
/// A window too narrow for a readable notice beside the rail lets the notice slide over the rail.
pub fn place_toasts(ui: &mut Ui<'_>, theme: &SegalTheme, placement: ToastPlacement, rail_width: f32, bars_height: f32) {
    let (window, _) = ui.window_size();
    let readable = TOAST_READABLE_BASE * scale(theme) + 2.0 * TOAST_MARGIN;
    let left = rail_width.min(window - readable).max(0.0);
    ui.set_toast_position(match placement {
        ToastPlacement::Conversation => ToastPosition::TopLeft,
        ToastPlacement::Settings => ToastPosition::BottomLeft,
    });
    ui.set_toast_insets(Edges { left, top: bars_height.max(0.0), ..Edges::default() });
}

/// A hairline across its container between two parts of a page: the quiet line between regions
/// (`DESIGN.md` "Colors": `border`), which assistive technology reads as a separator. CPUI's own
/// separator takes the brighter edge of a field.
pub fn separator(ui: &mut Ui<'_>, theme: &SegalTheme) {
    let scoped = Theme { border: theme.control_palette().border, ..ui.theme() };
    ui.with_theme(scoped, |ui| ui.separator());
}

/// Divide adjacent controls with a one-pixel line as tall as the parent row.
pub fn vertical_separator(ui: &mut Ui<'_>, theme: &SegalTheme) {
    let scoped = Theme { border: theme.control_palette().border, ..ui.theme() };
    ui.with_theme(scoped, |ui| ui.vertical_separator());
}

/// How a [`danger_button`] is drawn and named.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DangerButton<'a> {
    /// The compact height, for a button beside a field or in a dense row.
    pub small: bool,
    /// Drawn at half strength and does nothing when pressed.
    pub disabled: bool,
    /// Nothing to stop or remove now: drawn at half strength, as a disabled button is, but it
    /// keeps its place in the Tab order and its tooltip, and its press still comes back
    /// (`DESIGN.md` "Components": with nothing to stop, the stop is drawn at half strength and
    /// keeps its tooltip). The caller decides what a press does then.
    pub idle: bool,
    /// The name for assistive technology, when it says more than the words on the button.
    pub name: Option<&'a str>,
}

/// Outline buttons for destructive actions use the failure color for text and the canvas
/// color on hover. CPUI blends the fill toward the text color on press. Starting from the
/// canvas keeps the text contrast at 4.5:1 or higher in every theme. With the former Tauri UI's
/// raised hover background, CPUI's press effect would drop contrast below 4.5:1 in some themes.
/// Use [`danger_button`] or set the width and tooltip on `ui.button(..).outline()` in this theme.
pub fn danger_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let p = theme.palette;
    Theme { foreground: p.state_failed, muted: p.canvas, ..*base }
}

/// The theme of a [`danger_theme`] button with nothing to stop or remove now, inside `base`: the
/// button's words, edge and fill at half strength (`Theme::disabled_opacity`), which is how CPUI
/// draws a disabled button, and no other fill under the pointer. Unlike a disabled button it
/// keeps the keyboard and its tooltip, and the focus ring stays at full strength, so where the
/// keyboard is stays plain to see. CPUI still lightens the fill a little toward the words while
/// it is pressed.
pub fn idle_danger_theme(base: &Theme, theme: &SegalTheme) -> Theme {
    let danger = danger_theme(base, theme);
    let half = |color: Color| color.alpha(color.a * base.disabled_opacity);
    let rest = half(danger.surface);
    Theme {
        foreground: half(danger.foreground),
        border_strong: half(danger.border_strong),
        surface: rest,
        muted: rest,
        ..danger
    }
}

/// A button that removes or stops something: red words on no fill, inside the edge of every
/// outlined control (`DESIGN.md` "Components": the `danger` button). Under the pointer and
/// pressed it takes the fills of [`danger_theme`]; red is never a fill, so the primary action
/// stays the one color that is clicked. While [idle](DangerButton::idle) it takes
/// [`idle_danger_theme`].
///
/// Returns the button's response; `clicked()` says whether it was pressed this frame.
pub fn danger_button(ui: &mut Ui<'_>, theme: &SegalTheme, text: impl Display, button: DangerButton<'_>) -> Response {
    let scoped = if button.idle { idle_danger_theme(&ui.theme(), theme) } else { danger_theme(&ui.theme(), theme) };
    ui.with_theme(scoped, |ui| {
        let mut element = ui.button(text).outline().disabled(button.disabled);
        if button.small {
            element = element.small();
        }
        if let Some(name) = button.name {
            element = element.aria_label(name);
        }
        element.response()
    })
}

/// Default track size and label gap in logical pixels on both CPUI versions.
const SWITCH_TRACK: (f32, f32) = (36.0, 20.0);
const SWITCH_WORDS_GAP: f32 = 8.0;
// CPUI 0.5 centers an unlabeled track in its 44 px target. In 0.4 the gap follows it.
pub(crate) const SWITCH_END_GAP: f32 = if cfg!(feature = "cpui-05") { 4.0 } else { 8.0 };

/// How far a switch's target reaches over and under the room it takes, at 100%.
const SWITCH_REACH: f32 = 4.0;

/// How wide a switch without words is with the room it keeps after its track.
pub(crate) fn switch_width(theme: &SegalTheme) -> f32 {
    (SWITCH_TRACK.0 * theme.ui_scaling_percent as f32 / 100.0).max(SWITCH_TRACK.0 + SWITCH_WORDS_GAP)
}

/// How large a switch is drawn, as a share of CPUI's: 29 by 16 px at 100% (decided on 2026-12-23).
/// It grows with the UI scaling up to CPUI's own 36 by 20 px, which it reaches at 125%.
pub(crate) fn switch_scale(theme: &SegalTheme) -> f32 {
    (0.8 * theme.ui_scaling_percent as f32 / 100.0).clamp(0.8, 1.0)
}

/// How a [`scaled_switch`] is named and whether it takes a press.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwitchOptions<'a> {
    /// Drawn at half strength; neither the switch nor its target takes a press or the keyboard.
    pub disabled: bool,
    /// The name for assistive technology, where the switch has no words of its own or they say
    /// less than the row's label.
    pub name: Option<&'a str>,
    /// The switch's description for assistive technology: its settings row's description.
    pub description: Option<&'a str>,
    /// The switch ends its row, as on the control panel: it stands at the end of its target,
    /// which grows toward the row's start. Otherwise it stands at the start, where it heads its
    /// column, as in a settings row, and the target grows toward the end.
    pub at_row_end: bool,
    /// Tab passes the switch by, where it is one of a group of which only one part at a time is a
    /// stop, as a card of a graph.
    pub skip_tab: bool,
}

/// CPUI's switch, drawn smaller, on a target that grows with the UI scaling (impeccable critique
/// P2 #13). It takes the room of a full one: its words keep their size and its track starts or
/// ends where a full one would. Only the height of a line of words is rounded anew.
///
/// A minimum width on an unlabeled CPUI switch centers the track. Keep the
/// row so the track stays at the requested edge. Mouse presses can cross the
/// track edge inside the row. Touch requires the same press and release target.
///
/// Returns the switch's response; `changed()` says whether `on` was toggled this frame, by the
/// switch or by its target.
pub fn scaled_switch(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    on: &mut bool,
    text: impl Display,
    options: SwitchOptions<'_>,
) -> Response {
    let factor = theme.ui_scaling_percent as f32 / 100.0;
    let (drawn, tall) = (switch_scale(theme), factor.max(1.0));
    let switch = |ui: &mut Ui<'_>| {
        let mut element = ui.switch(on, text).tab_stop(!options.skip_tab);
        if let Some(name) = options.name {
            element = element.aria_label(name);
        }
        if let Some(description) = options.description {
            element = element.aria_description(description);
        }
        element.response()
    };
    // The room after the track shrinks with it. This gives back what is missing at a row's end.
    let row = if options.at_row_end { ui.row().justify_end().pr(SWITCH_END_GAP * (1.0 - drawn)) } else { ui.row() };
    let (mut response, target) = row
        .min_w(switch_width(theme))
        .min_h((SWITCH_TRACK.1 + 2.0 * SWITCH_REACH) * tall)
        .my(-SWITCH_REACH * tall)
        .items_center()
        .disabled(options.disabled)
        .children_with_response(|ui| {
            let base = ui.theme();
            let words = Theme { font_size: base.font_size / drawn, ..base };
            ui.row().scale(drawn).children(|ui| ui.with_theme(words, switch))
        });
    // A press on the switch itself is the switch's; one beside it in the box is the box's. CPUI
    // clicks a widget only when the press and its release are both on it, so a press across the
    // track's edge is neither's. Count a mouse release inside the box. Touch has no
    // hover and CPUI requires the same press and release target.
    let let_go = target.released() || response.released();
    let across = let_go && !response.clicked() && (target.hovered() || response.hovered());
    // CPUI clears focus after an unclaimed press and ignores requests for disabled
    // widgets. For a tap in the padding, take focus and report the change together
    // in this frame's second pass, before the caller disables the switch to save.
    let clicked = target.clicked() || across;
    let frame = ui.elapsed();
    let tap = (clicked && ui.input().pressed).then_some(frame);
    let pending = ui.local_mut(("segal.scaled_switch.tap", response.id()), || None, |old| std::mem::replace(old, tap));
    if !options.disabled && (pending == Some(frame) || (clicked && !ui.input().pressed)) {
        *on = !*on;
        response.mark_changed();
        ui.focus(&response);
        ui.request_repaint();
    }
    response
}

/// Reserve a speaker line and a message line while history loads. The pair is one
/// indeterminate progress indicator named by the caller. Replace it with the actual
/// content when ready so CPUI stops requesting frames for the pulse.
pub fn history_skeleton(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str) {
    let style = Style::column().w_fill().gap(theme.spacing.small);
    let scoped = skeleton_theme(ui.theme(), theme);
    region(ui, style, Role::ProgressIndicator, label, |ui| {
        ui.with_theme(scoped, |ui| {
            ui.skeleton().w(Sizing::Percent(0.5)).h(theme.typography.description).rounded(theme.radii.small);
            ui.skeleton().w_fill().h(theme.typography.body_large).rounded(theme.radii.small);
        });
    });
}

/// The theme CPUI's progress bar is drawn with: the bars' groove, and the value in the tone's
/// color.
pub(crate) fn progress_theme(base: &Theme, theme: &SegalTheme, tone: ReadoutTone) -> Theme {
    Theme { muted: theme.control_palette().track, accent: progress_fill(theme, tone), ..*base }
}

/// A progress bar uses the same ink as its status readout.
pub(crate) fn progress_fill(theme: &SegalTheme, tone: ReadoutTone) -> Color {
    tone.colors(&theme.palette).text
}

/// A progress bar as wide as its container, named `label` for assistive technology.
///
/// `fraction` is how far the work is, from 0 to 1. `None` is work of unknown length: a lit part
/// crosses the bar. With reduced motion or an unfocused window the segment stays in the
/// middle. The tone only repeats what the words beside the bar say.
pub fn progress(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    tone: ReadoutTone,
    label: &str,
    fraction: Option<f64>,
) -> Response {
    let Some(fraction) = fraction else {
        return indeterminate_progress(ui, theme, tone, label);
    };
    let scoped = progress_theme(&ui.theme(), theme, tone);
    ui.with_theme(scoped, |ui| ui.progress(fraction).aria_label(label).response())
}

fn indeterminate_progress(ui: &mut Ui<'_>, theme: &SegalTheme, tone: ReadoutTone, label: &str) -> Response {
    let (track, fill) = (theme.control_palette().track, progress_fill(theme, tone));
    // Xwayland can keep delivering frames while minimized. Leave the bar
    // visible but still while another window has focus.
    let still = !theme.motion.continuous_enabled(ui);
    // Where the lit part starts, from just outside the left end to just outside the right one.
    let start = if still {
        (1.0 - PROGRESS_SEGMENT) / 2.0
    } else {
        let turn = ui.elapsed().as_secs_f32() / PROGRESS_PERIOD;
        ui.request_repaint();
        turn.fract() * (1.0 + PROGRESS_SEGMENT) - PROGRESS_SEGMENT
    };
    ui.canvas(Sizing::FILL, PROGRESS_HEIGHT).aria_role(Role::ProgressIndicator).aria_label(label).paint(|painter| {
        let (w, h) = painter.size();
        painter.rounded(Rect::new(0.0, 0.0, w, h), h / 2.0, track);
        let (left, right) = ((start * w).max(0.0), ((start + PROGRESS_SEGMENT) * w).min(w));
        // A narrow track or a segment crossing an edge can leave less than one cap diameter.
        let width = right - left;
        if width > 0.0 {
            let height = width.min(h);
            painter.rounded(Rect::new(left, (h - height) / 2.0, width, height), height / 2.0, fill);
        }
    })
}

/// Primary action in a review footer.
pub fn primary_action(ui: &mut Ui<'_>, label: &str, disabled: bool) -> Response {
    named_primary(ui, label, label, disabled, false)
}

/// Keep CPUI's disabled semantics, with independent fill, border and label colors.
pub fn named_primary(ui: &mut Ui<'_>, label: &str, name: &str, disabled: bool, small: bool) -> Response {
    let mut colors = ui.theme();
    if disabled {
        if crate::tokens::is_graphite(colors.background, colors.accent) {
            colors.surface = colors.secondary;
            colors.border_strong = crate::tokens::GRAPHITE_DISABLED_EDGE;
            colors.foreground = crate::tokens::GRAPHITE_DISABLED_LABEL;
        } else {
            colors.surface = crate::tokens::DISABLED_PRIMARY;
            colors.border_strong = crate::tokens::DISABLED_EDGE;
            colors.foreground = crate::tokens::DISABLED_LABEL;
        }
        colors.disabled_opacity = 1.;
    }
    ui.with_theme(colors, |ui| {
        let button = ui.button(label).aria_label(name).disabled(disabled);
        let button = if small { button.small() } else { button };
        if disabled { button.outline() } else { button.primary() }.response()
    })
}

/// Fill the available width. Leave step unset for continuous dragging.
/// The caller formats the value and units beside the control.
pub fn slider<N: cpui::Num>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    step: Option<N>,
    disabled: bool,
) -> Response {
    let p = theme.control_palette();
    let scoped =
        Theme { muted: p.track, accent: p.primary, border_strong: p.secondary_text, surface: p.surface, ..ui.theme() };
    ui.with_theme(scoped, |ui| {
        let control = ui.slider(value, range).aria_label(label).disabled(disabled);
        match step {
            Some(n) => control.step(n),
            None => control,
        }
        .response()
    })
}

fn choice_theme(base: Theme, theme: &SegalTheme) -> Theme {
    let p = theme.control_palette();
    Theme {
        foreground: p.text,
        accent: p.primary,
        accent_foreground: p.on_primary,
        border_strong: p.secondary_text,
        disabled_opacity: 0.72,
        ..base
    }
}

/// Arrangement of choices within one keyboard group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioLayout {
    Vertical,
    Horizontal,
}
/// Each item supplies its value, caption and disabled flag. Returns whether the selection changed.
pub fn radio_group<V: PartialEq + Clone, T: Display>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut V,
    items: &[(V, T, bool)],
    layout: RadioLayout,
) -> bool {
    ui.with_theme(choice_theme(ui.theme(), theme), |ui| {
        let group = ui.radio_group(value).aria_label(label);
        let group = match layout {
            RadioLayout::Vertical => group,
            RadioLayout::Horizontal => group.horizontal(),
        };
        group.children(|g| {
            for (v, text, disabled) in items {
                g.item(v.clone(), text).disabled(*disabled);
            }
        })
    })
}

/// Gap CPUI keeps between a checkbox square and its label, in logical px.
const CHECKBOX_GAP: f32 = 8.0;

/// Use one boolean per item. Derive the parent's mixed state from the children.
/// Activating a mixed parent checks it. Apply the new value when the response changes.
///
/// Long labels wrap within the available width while keeping the checkbox square aligned with
/// the first line and the entire label clickable.
pub fn checkbox(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    checked: &mut bool,
    mixed: bool,
    disabled: bool,
) -> Response {
    let scoped = choice_theme(ui.theme(), theme);
    let box_size = scoped.font_size + 2.0;
    let available = ui.available_width();
    let text_room = (available - box_size - CHECKBOX_GAP).max(0.0);
    let font = cpui::Font::ui(scoped.font_size);
    let natural = if label.is_empty() { 0.0 } else { ui.font_system().measure(font, label).ceil() };
    if label.is_empty() || available <= 0.0 || text_room <= 0.0 || natural <= text_room {
        return ui
            .with_theme(scoped, |ui| ui.checkbox(checked, label).indeterminate(mixed).disabled(disabled).response());
    }
    let text_color = if disabled {
        scoped.foreground.alpha(scoped.foreground.a * scoped.disabled_opacity)
    } else {
        scoped.foreground
    };
    let (mut response, row) = ui.with_theme(scoped, |ui| {
        ui.row().w_fill().items_start().gap(CHECKBOX_GAP).children_with_response(|ui| {
            // CPUI's empty-label checkbox already centers its square inside one line height
            // and includes its trailing 8 px gap; cancel the trailing gap so the outer row's
            // gap matches single-line checkboxes.
            let check = ui.row().mr(-CHECKBOX_GAP).children(|ui| {
                ui.checkbox(checked, "").indeterminate(mixed).disabled(disabled).aria_label(label).response()
            });
            ui.text(label).w(text_room).text_size(scoped.font_size).text_color(text_color);
            check
        })
    });
    if !disabled && row.hovered() {
        ui.set_cursor(cpui::CursorIcon::Pointer);
    }
    let let_go = row.released() || response.released();
    let across = let_go && !response.clicked() && (row.hovered() || response.hovered());
    let clicked = (row.clicked() && !response.clicked()) || across;
    let frame = ui.elapsed();
    let tap = (clicked && ui.input().pressed).then_some(frame);
    let pending = ui.local_mut(("segal.checkbox.tap", response.id()), || None, |old| std::mem::replace(old, tap));
    if !disabled && (pending == Some(frame) || (clicked && !ui.input().pressed)) {
        *checked = mixed || !*checked;
        response.mark_changed();
        ui.focus(&response);
        ui.request_repaint();
    }
    response
}

/// Display one keycap per entry, in shortcut order. This registers no key bindings.
pub fn kbd(ui: &mut Ui<'_>, theme: &SegalTheme, keys: &[&str]) {
    if keys.is_empty() {
        return;
    }
    ui.flow().items_center().gap(theme.spacing.xsmall).children(|ui| {
        for key in keys {
            crate::shortcut_hint(ui, theme, key);
        }
    });
}

/// Read-only fields allow selection and copying. Disabled fields skip keyboard focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EditMode {
    #[default]
    Editable,
    ReadOnly,
    Disabled,
}

fn editor_theme(base: Theme, theme: &SegalTheme) -> Theme {
    let p = theme.control_palette();
    Theme {
        foreground: p.text,
        muted_foreground: p.secondary_text,
        surface: p.surface,
        border: p.field_border,
        radius: theme.radii.control,
        disabled_opacity: 0.8,
        ..base
    }
}

/// A fixed number of visible rows (at least one). Longer content scrolls.
pub fn textarea(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut String,
    rows: u32,
    mode: EditMode,
) -> Response {
    editor(ui, theme, label, value, Some(rows), mode)
}

fn editor(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    value: &mut String,
    rows: Option<u32>,
    mode: EditMode,
) -> Response {
    ui.with_theme(editor_theme(ui.theme(), theme), |ui| {
        let field = match rows {
            Some(rows) => ui.textarea(value).multiline(rows),
            None => ui.text_input(value),
        }
        .w_fill()
        .aria_label(label)
        .placeholder(label);
        match mode {
            EditMode::Editable => field,
            EditMode::ReadOnly => field.read_only(),
            EditMode::Disabled => field.disabled(true),
        }
        .response()
    })
}

/// A single-line editor with the label as its empty hint.
/// For a search icon and optional keyboard hint, use [crate::search_field].
pub fn input(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, value: &mut String, mode: EditMode) -> Response {
    editor(ui, theme, label, value, None, mode)
}

/// Spinner diameters at the current UI scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpinnerSize {
    Small,
    Medium,
    Large,
}

/// Indeterminate indicators with the same sizes and one-second cycle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpinnerPattern {
    #[default]
    Spokes,
    Orbit,
    Dots,
    Bars,
    /// A rounded accent arc that stretches and contracts around a faint track.
    Ring,
}

/// A named indeterminate indicator in the theme's primary color. Reduced motion holds the first frame.
pub fn spinner(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, size: SpinnerSize) -> Response {
    spinner_with_pattern(ui, theme, label, size, SpinnerPattern::Spokes)
}

/// A spinner driven by the UI clock, with the same accessible role for each pattern.
pub fn spinner_with_pattern(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    size: SpinnerSize,
    pattern: SpinnerPattern,
) -> Response {
    spinner_with_color(ui, theme, label, size, pattern, theme.palette.primary)
}

/// Override the primary color for one spinner. The pattern's fades multiply the supplied opacity.
pub fn spinner_with_color(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    size: SpinnerSize,
    pattern: SpinnerPattern,
    color: Color,
) -> Response {
    if !theme.motion.reduced && ui.theme().motion > 0. {
        ui.request_repaint();
    }
    pattern.show_at_with_color(ui, theme, label, size, ui.elapsed(), color)
}

impl SpinnerPattern {
    pub const ALL: [Self; 5] = [Self::Spokes, Self::Orbit, Self::Dots, Self::Bars, Self::Ring];
    /// Steps per second for the discrete patterns. The ring moves continuously.
    pub const STEPS: u32 = 12;

    /// Draw a frame on a caller-controlled timeline without scheduling a repaint.
    pub fn show_at(
        self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        label: &str,
        size: SpinnerSize,
        elapsed: std::time::Duration,
    ) -> Response {
        self.show_at_with_color(ui, theme, label, size, elapsed, theme.palette.primary)
    }

    /// Draw one frame with a custom color on a caller-controlled timeline.
    pub fn show_at_with_color(
        self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        label: &str,
        size: SpinnerSize,
        elapsed: std::time::Duration,
        ink: Color,
    ) -> Response {
        let side = scale(theme)
            * match size {
                SpinnerSize::Small => 16.,
                SpinnerSize::Medium => 24.,
                SpinnerSize::Large => 36.,
            };
        let steps = Self::STEPS as f32;
        let turn =
            if theme.motion.reduced || ui.theme().motion <= 0. { 0. } else { elapsed.subsec_nanos() as f32 * 1e-9 };
        let phase = (turn * steps).floor();
        ui.canvas(side, side).aria_role(Role::ProgressIndicator).aria_label(label).paint(|p| {
            let center = side / 2.;
            let faded = |opacity| ink.alpha(ink.a * opacity);
            let angle = std::f32::consts::TAU / steps;
            match self {
                Self::Ring => {
                    use std::f32::consts::{FRAC_PI_2, TAU};
                    let width = (side * 0.05).max(1.5);
                    let radius = (side - width) * 0.46;
                    let t = turn * TAU;
                    // The arc slows and shortens at the top. Both ends keep moving clockwise.
                    let middle = t - FRAC_PI_2 - 0.6 * t.sin();
                    let half = 0.18 + 0.36 * (1. - t.cos());
                    p.circle((center, center), radius, width, faded(0.17));
                    let mut arc = cpui::Path::new();
                    arc.arc((center, center), radius, middle - half, middle + half);
                    p.stroke_path(&arc, cpui::StrokeStyle::new(width).cap(cpui::LineCap::Round), ink);
                }
                Self::Spokes | Self::Orbit => {
                    for i in 0..9 {
                        let (sin, cos) = ((phase + i as f32) * angle).sin_cos();
                        let at = |r: f32| (center + r * side * cos, center + r * side * sin);
                        let fade = 0.35 + 0.65 * i as f32 / 8.;
                        if self == Self::Spokes {
                            p.line(at(0.26), at(0.44), side * 0.09, if theme.glass { faded(fade) } else { ink });
                        } else {
                            let (x, y) = at(0.36);
                            let r = side * (0.04 + 0.04 * fade);
                            p.rounded(Rect::new(x - r, y - r, 2. * r, 2. * r), r, faded(fade));
                        }
                    }
                }
                Self::Dots | Self::Bars => {
                    let dots = self == Self::Dots;
                    let count = if dots { 3 } else { 4 };
                    let w = side * if dots { 0.22 } else { 0.14 };
                    for i in 0..count {
                        let x = side * (i as f32 + 0.5) / count as f32;
                        let pulse = 0.5 + 0.5 * ((phase - i as f32 * steps / count as f32) * angle).cos();
                        let h = if dots { w } else { side * (0.28 + 0.48 * pulse) };
                        p.rounded(Rect::new(x - w / 2., center - h / 2., w, h), w / 2., faded(0.4 + 0.6 * pulse));
                    }
                }
            }
        })
    }
}

/// Line and card fill the available width. Dimensions are logical pixels at 100%.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkeletonShape {
    Line,
    Card(f32),
    Circle(f32),
}

fn skeleton_theme(base: Theme, theme: &SegalTheme) -> Theme {
    Theme { secondary: theme.control_palette().track, motion: base.motion.min(theme.motion.effective_fast()), ..base }
}

/// A named placeholder using the same pulse as [history_skeleton].
pub fn skeleton(ui: &mut Ui<'_>, theme: &SegalTheme, label: &str, shape: SkeletonShape) {
    let scaled = |v: f32| v.max(1.) * scale(theme);
    let (style, radius) = match shape {
        SkeletonShape::Line => (Style::column().w_fill().h(theme.typography.body), theme.radii.small),
        SkeletonShape::Card(h) => (Style::column().w_fill().h(scaled(h)), theme.radii.group),
        SkeletonShape::Circle(d) => {
            let side = scaled(d);
            (Style::column().w(side).h(side), side / 2.)
        }
    };
    let scoped = skeleton_theme(ui.theme(), theme);
    region(ui, style, Role::ProgressIndicator, label, |ui| {
        ui.with_theme(scoped, |ui| {
            ui.skeleton().fill().rounded(radius);
        });
    });
}

/// Draws on drop unless [`Tooltip::children`] supplies custom content.
pub struct Tooltip<'u, 'a> {
    ui: Option<&'u mut Ui<'a>>,
    theme: SegalTheme,
    target: Response,
    text: String,
    side: cpui::Side,
    align: cpui::Align,
    delay: Option<std::time::Duration>,
    focus: Option<Response>,
}
/// Attach an immediate hint above the target.
pub fn tooltip<'u, 'a>(
    ui: &'u mut Ui<'a>,
    theme: &SegalTheme,
    target: &Response,
    text: impl Display,
) -> Tooltip<'u, 'a> {
    Tooltip {
        ui: Some(ui),
        theme: *theme,
        target: *target,
        text: text.to_string(),
        side: cpui::Side::Top,
        align: cpui::Align::Center,
        delay: Some(std::time::Duration::ZERO),
        focus: None,
    }
}
impl Drop for Tooltip<'_, '_> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.draw(None::<fn(&mut Ui<'_>)>);
        }
    }
}
impl<'a> Tooltip<'_, 'a> {
    pub fn side(mut self, side: cpui::Side) -> Self {
        self.side = side;
        self
    }
    pub fn align(mut self, align: cpui::Align) -> Self {
        self.align = align;
        self
    }
    /// Only pointer hover waits.
    pub fn delay(mut self, delay: std::time::Duration) -> Self {
        self.delay = Some(delay);
        self
    }
    /// Use CPUI's window hover delay and warm window instead of overriding it.
    pub(crate) fn window_delay(mut self) -> Self {
        self.delay = None;
        self
    }
    /// Use a separate control for keyboard focus.
    pub fn focus_trigger(mut self, control: &Response) -> Self {
        self.focus = Some(*control);
        self
    }
    /// Replace the visible content and keep the original text for screen readers.
    pub fn children(mut self, body: impl FnOnce(&mut Ui<'a>)) {
        self.draw(Some(body));
    }
    fn draw(&mut self, body: Option<impl FnOnce(&mut Ui<'a>)>) {
        let Some(ui) = self.ui.take() else { return };
        let (theme, target, text) = (&self.theme, &self.target, &self.text);
        let horizontal = matches!(self.side, cpui::Side::Left | cpui::Side::Right);
        // CPUI's outer layer has fixed padding. Keep it transparent and draw the bubble inside.
        let scoped = Theme {
            tooltip: clear(theme.palette.text),
            tooltip_foreground: theme.palette.canvas,
            motion: ui.theme().motion.min(theme.motion.effective_fast()),
            ..ui.theme()
        };
        ui.with_theme(scoped, |ui| {
            let active = target.hovered() || self.focus.as_ref().unwrap_or(target).focused();
            let dismiss =
                target.clicked() || self.focus.is_some_and(|r| r.clicked()) || ui.key_pressed(cpui::Key::Escape);
            let entering = ui.local_mut(
                ("tip-motion", target.id()),
                || false,
                |closed| {
                    *closed = active && (*closed || dismiss);
                    active && !*closed && !target.pressed()
                },
            );
            let progress = ui.animate(("tip-scale", target.id()), if entering { 1. } else { 0. });
            let mut hint = ui.tooltip_with(target, text).side(self.side).align(self.align);
            if let Some(delay) = self.delay {
                hint = hint.delay(delay);
            }
            if let Some(control) = &self.focus {
                hint = hint.focus_trigger(control);
            }
            hint.children(|ui| {
                let scale = 0.95 + 0.05 * progress;
                let pad = (theme.spacing.small + theme.spacing.xsmall) * scale;
                let radius = (theme.radii.small + theme.radii.control) * 0.5 * scale;
                let size = scoped.font_size_sm * scale;
                let anchor = target.rect();
                let slide = if entering { theme.spacing.small * (1. - progress) } else { 0. };
                let below = ui.local("after", || matches!(self.side, cpui::Side::Bottom | cpui::Side::Right));
                let offset = if below { -slide } else { slide };
                let arrow = ui
                    .container(
                        Style::stack()
                            .offset(if horizontal { offset } else { 0. }, if horizontal { 0. } else { offset }),
                    )
                    .children(|ui| {
                        ui.column()
                            .py(if horizontal { 0. } else { pad / 2. })
                            .px(if horizontal { pad / 2. } else { 0. })
                            .children(|ui| {
                                ui.column().px(pad).py(pad / 2.).bg(theme.palette.text).rounded(radius).children(
                                    |ui| {
                                        if let Some(body) = body {
                                            ui.with_theme(Theme { foreground: theme.palette.canvas, ..scoped }, body);
                                        } else {
                                            ui.text(text)
                                                .text_size(size)
                                                .line_height(size * 4. / 3.)
                                                .text_color(theme.palette.canvas);
                                        }
                                    },
                                );
                            });
                        ui.canvas(Sizing::FILL, Sizing::FILL).pointer_events_none().paint(|p| {
                            tooltip_arrow(p, anchor, horizontal, pad, radius, theme.palette.text);
                        })
                    });
                ui.local_mut(
                    "after",
                    || false,
                    |after| *after = if horizontal { arrow.rect().x > anchor.x } else { arrow.rect().y > anchor.y },
                );
            });
        });
    }
}

/// Renders an inverted, arrowed tooltip bubble anchored to `anchor` for keyboard-focus hints
/// (matching [`tooltip`]), constrained to `max_width` when supplied.
pub(crate) fn paint_focus_tooltip(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    anchor: Rect,
    text: &str,
    max_width: Option<f32>,
    above: bool,
) {
    if anchor.w <= 0.0 || anchor.h <= 0.0 {
        return;
    }
    let pad = theme.spacing.small + theme.spacing.xsmall;
    let radius = (theme.radii.small + theme.radii.control) * 0.5;
    let size = ui.theme().font_size_sm;
    let place = if above {
        cpui::Place::Anchored { anchor, side: cpui::Side::Top, align: cpui::Align::Start }
    } else {
        cpui::Place::Below(anchor)
    };
    let constrained_text_w = max_width.and_then(|limit| {
        let inner = (limit - pad * 2.0).max(0.0);
        let natural = ui.font_system().measure(cpui::Font::ui(size), text).ceil();
        (natural > inner).then_some(inner)
    });
    let mut overlay = ui.overlay(place);
    if let Some(limit) = max_width {
        overlay = overlay.max_w(limit);
    }
    overlay.children(|ui| {
        ui.stack().children(|ui| {
            ui.column().py(pad / 2.).children(|ui| {
                ui.column().px(pad).py(pad / 2.).bg(theme.palette.text).rounded(radius).children(|ui| {
                    let mut tip = ui
                        .text(text)
                        .text_size(size)
                        .line_height(size * 4. / 3.)
                        .text_color(theme.palette.canvas)
                        .aria_role(Role::Tooltip);
                    if let Some(w) = constrained_text_w {
                        tip = tip.w(w);
                    }
                    drop(tip);
                });
            });
            ui.canvas(Sizing::FILL, Sizing::FILL).pointer_events_none().paint(|p| {
                tooltip_arrow(p, anchor, false, pad, radius, theme.palette.text);
            });
        });
    });
}
// The canvas covers the bubble and a half-pad strip on each side for the rounded tip.
fn tooltip_arrow(p: &mut cpui::Painter<'_>, anchor: Rect, horizontal: bool, pad: f32, radius: f32, fill: Color) {
    let r = p.response().rect();
    let (w, h) = p.size();
    if w <= 0. || h <= 0. {
        return;
    }
    // Follow the actual placement after CPUI flips or clamps a wrapped hint.
    let (w, h, center, down) = if horizontal {
        (h, w, anchor.y + anchor.h / 2. - r.y, r.x < anchor.x)
    } else {
        (w, h, anchor.x + anchor.w / 2. - r.x, r.y < anchor.y)
    };
    let edge = if down { h - pad / 2. } else { pad / 2. };
    let d = if down { pad / 2. } else { -pad / 2. };
    let inset = (radius + d.abs()).min(w / 2.);
    let x = center.clamp(inset, w - inset);
    let mut path = cpui::Path::new();
    if horizontal {
        path.move_to(edge, x - pad / 2.)
            .line_to(edge + d * 0.75, x - pad / 8.)
            .quad_to(edge + d, x, edge + d * 0.75, x + pad / 8.)
            .line_to(edge, x + pad / 2.)
            .close();
    } else {
        path.move_to(x - pad / 2., edge)
            .line_to(x - pad / 8., edge + d * 0.75)
            .quad_to(x, edge + d, x + pad / 8., edge + d * 0.75)
            .line_to(x + pad / 2., edge)
            .close();
    }
    p.fill_path(&path, cpui::FillRule::NonZero, fill);
}

/// Match the heights of Segal's small, regular and large controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarSize {
    Small,
    Medium,
    Large,
}

/// CPUI crops a bitmap to a circle and derives fallback initials from the accessible name.
pub fn avatar(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    name: &str,
    image: Option<&cpui::Bitmap>,
    size: AvatarSize,
) -> Response {
    let p = theme.control_palette();
    let scoped = Theme { muted: p.track, muted_foreground: p.text, ..ui.theme() };
    ui.with_theme(scoped, |ui| {
        let face = ui.avatar(name);
        let face = match size {
            AvatarSize::Small => face.small(),
            AvatarSize::Medium => face,
            AvatarSize::Large => face.large(),
        };
        match image {
            Some(bitmap) => face.image(bitmap),
            None => face,
        }
        .response()
    })
}

/// A table with a separated header and keyboard-selectable rows.
/// Supply cells in column order. Use [crate::status_badge] in a cell for a named state.
/// CPUI scrolls long tables and only declares visible rows.
pub fn table<'a>(
    ui: &mut Ui<'a>,
    theme: &SegalTheme,
    columns: &[cpui::TableColumn<'_>],
    rows: usize,
    selected: &mut Option<usize>,
    row: impl FnMut(&mut cpui::TableRow<'_, 'a>, usize),
) -> cpui::TableResponse {
    let p = theme.control_palette();
    let scoped = Theme {
        foreground: p.text,
        muted_foreground: p.secondary_text,
        muted: p.secondary_hover,
        border: p.border,
        radius: theme.radii.control,
        ..ui.theme()
    };
    ui.with_theme(scoped, |ui| ui.table(columns, rows).row_height(38. * scale(theme)).selected(selected).show(row))
}
#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use cpui::accesskit::{Action, ActionRequest, AriaCurrent, Live, Node, NodeId, TreeId};
    use cpui::{App, Context, Key, Offscreen};

    use super::*;
    use crate::themes::{ALL_PRESETS, CUSTOM_PRESET, ThemeColors};
    use crate::tokens::{SegalPalette, contrast_ratio};

    const PAGES: [(u8, &str); 2] = [(0, "一行"), (1, "複数行")];
    const LONG_PAGES: [(u8, &str); 3] =
        [(0, "一行の字幕オーバーレイの設定"), (1, "複数行の字幕オーバーレイの設定"), (2, "位置と回転")];
    const ENGINES: [(&str, &str); 4] = [
        ("a", "Alpha"),
        ("b", "Bravo"),
        ("c", "Charlie"),
        ("d", "お使いのPCで動かす翻訳エンジン（とても長い名前のモデル）"),
    ];
    const NAV: [&str; 3] = ["翻訳", "音声認識", "詳細設定"];
    const LONG_NAV: [&str; 3] =
        ["翻訳と言語の組み合わせの設定", "音声認識（ASR）のモデルとサーバー", "テキスト読み上げ（TTS）の詳細設定"];

    const OPEN: &str = "開く";
    const REMOVE: &str = "削除";
    const NOTIFY: &str = "通知";
    const REVIEW_TITLE: &str = "取得内容の確認";
    const FETCH: &str = "取得";
    const CLOSE: &str = "閉じる";
    const CANCEL: &str = "キャンセル";
    const CONFIRM: &str = "削除する";
    const NOTICE: &str = "保存しました";
    const NAV_LABEL: &str = "設定のページ";
    const TABS_LABEL: &str = "字幕の種類";
    const ENGINE_LABEL: &str = "翻訳エンジン";
    const DOWNLOAD_LABEL: &str = "モデルの取得";
    const START_LABEL: &str = "サーバーの起動";

    #[test]
    fn primary_actions_keep_their_names_and_scope_disabled_colors() {
        struct Actions(usize);
        impl App for Actions {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let base = ui.theme();
                if named_primary(ui, "Use", "Use model", true, true).clicked() {
                    self.0 += 10;
                }
                assert_eq!(ui.theme().surface, base.surface);
                assert_eq!(ui.theme().disabled_opacity, base.disabled_opacity);
                if primary_action(ui, "Register", false).clicked() {
                    self.0 += 1;
                }
            }
        }
        let theme = SegalTheme::default();
        let mut bench = Bench::new(theme, Actions(0));
        let small = bench.node(Role::Button, "Use model");
        assert!(small.is_disabled());
        assert_eq!(rect_of(&small).h, theme.to_cpui_theme().control_height_sm);
        bench.click(Role::Button, "Use model");
        bench.click(Role::Button, "Register");
        assert_eq!(bench.app.0, 1);
    }

    #[test]
    fn unknown_progress_schedules_only_while_visible_and_moving() {
        struct Bar(Option<SegalTheme>);
        impl App for Bar {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                if let Some(theme) = &self.0 {
                    progress(ui, theme, ReadoutTone::Active, DOWNLOAD_LABEL, None);
                }
            }
        }

        for reduced in [false, true] {
            let theme = SegalTheme::lilac().with_reduced_motion(reduced);
            let mut ctx = Context::new(theme.to_cpui_theme());
            let mut target = Offscreen::new(240., 48., 1.).unwrap();
            let mut app = Bar(Some(theme));
            let start = Instant::now();
            for tick in 0..=25 {
                ctx.set_window_focused(tick != 23);
                let now = start + Duration::from_millis(tick * 40);
                ctx.input.time = Some(now);
                if tick == 25 {
                    app.0 = None;
                }
                let out = ctx.frame(&mut target, &mut app);
                assert!(out.wake.is_none());
                assert_eq!(out.repaint, !reduced && tick != 23 && tick < 25);
            }
        }
    }

    /// The six widgets side by side: a rail on the left and a page of the rest.
    struct Gallery {
        theme: SegalTheme,
        rail: f32,
        /// Long Japanese labels in place of the short ones.
        long: bool,
        page: u8,
        nav: u8,
        engine: &'static str,
        notice: ToastTone,
        /// Where the notices show, and how high the bars above them are.
        placement: (ToastPlacement, f32),
        confirmed: u32,
        /// The surface of the theme the dialog's content was declared with.
        inner_surface: Option<Color>,
        inner_tooltip: Option<Color>,
        /// Where the combobox's field is: CPUI's combobox node covers only the text in it.
        field: Rect,
    }

    impl Gallery {
        fn pages(&self) -> &'static [(u8, &'static str)] {
            if self.long { &LONG_PAGES } else { &PAGES }
        }

        fn nav(&self) -> [&'static str; 3] {
            if self.long { LONG_NAV } else { NAV }
        }
    }

    impl App for Gallery {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = self.theme;
            let (pages, nav) = (self.pages(), self.nav());
            place_toasts(ui, &theme, self.placement.0, self.rail, self.placement.1);
            ui.row().fill().bg(theme.palette.canvas).children(|ui| {
                sidebar(ui, &theme, NAV_LABEL, self.rail, |ui| {
                    sidebar_group(ui, &theme, "会話の基本", |ui| {
                        sidebar_item(ui, &theme, &mut self.nav, 0, nav[0], Some(IconName::Settings));
                        sidebar_item(ui, &theme, &mut self.nav, 1, nav[1], None);
                    });
                    sidebar_group(ui, &theme, "アプリ", |ui| {
                        sidebar_item(ui, &theme, &mut self.nav, 2, nav[2], None);
                    });
                });
                ui.column().fill().p(16.0).gap(12.0).children(|ui| {
                    tabs(ui, &theme, TABS_LABEL, &mut self.page, pages);
                    tab_panel(ui, &theme, pages[self.page as usize].1, |ui| {
                        self.field =
                            combobox(ui, &theme, ENGINE_LABEL, "エンジンを選択", &mut self.engine, &ENGINES).rect();
                        progress(ui, &theme, ReadoutTone::Active, DOWNLOAD_LABEL, Some(0.4));
                        progress(ui, &theme, ReadoutTone::Warning, START_LABEL, None);
                        if ui.button(OPEN).clicked() {
                            ui.open_dialog("review");
                        }
                        if ui.button(REMOVE).clicked() {
                            ui.open_dialog("remove");
                        }
                        if ui.button(NOTIFY).clicked() {
                            toast(ui, self.notice, NOTICE).description("設定を書き込みました");
                        }
                    });
                    dialog(ui, &theme, "review", REVIEW_TITLE, |ui| {
                        self.inner_surface = Some(ui.theme().surface);
                        self.inner_tooltip = Some(ui.theme().tooltip);
                        let first = ui.button(FETCH).response();
                        focus_when_shown(ui, &first);
                        if ui.button(CLOSE).clicked() {
                            ui.close_dialog("review");
                        }
                    });
                    let words = ConfirmDialog {
                        title: "モデルを削除しますか",
                        description: Some("元に戻せません"),
                        cancel: CANCEL,
                        confirm: CONFIRM,
                        destructive: true,
                    };
                    self.confirmed += u32::from(confirm_dialog(ui, &theme, "remove", words));
                });
            });
        }
    }

    struct Stage {
        ctx: Context,
        target: Offscreen,
        app: Gallery,
        start: Instant,
        ms: u64,
    }

    impl Stage {
        /// The gallery in Lilac, without motion, in a window wide enough for all of it.
        fn new() -> Self {
            Self::with(SegalTheme::lilac().with_reduced_motion(true), 900.0, 600.0, false)
        }

        fn with(theme: SegalTheme, width: f32, height: f32, long: bool) -> Self {
            let app = Gallery {
                theme,
                rail: sidebar_width(&theme).min((width * 0.4).round()),
                long,
                page: 0,
                nav: 0,
                engine: "",
                notice: ToastTone::Success,
                placement: (ToastPlacement::Settings, 0.0),
                confirmed: 0,
                inner_surface: None,
                inner_tooltip: None,
                field: Rect::new(0.0, 0.0, 0.0, 0.0),
            };
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let mut stage = Self {
                ctx,
                target: Offscreen::new(width, height, 1.0).expect("offscreen"),
                app,
                start: Instant::now(),
                ms: 0,
            };
            stage.frames(3);
            stage
        }

        /// Draws `count` frames, 16 ms apart.
        fn frames(&mut self, count: u32) {
            for _ in 0..count {
                self.ms += 16;
                self.ctx.input.time = Some(self.start + Duration::from_millis(self.ms));
                let _ = self.ctx.frame(&mut self.target, &mut self.app);
            }
        }

        fn key(&mut self, key: Key) {
            self.ctx.input.keys.push(key);
            self.frames(2);
        }

        fn shift_tab(&mut self) {
            self.ctx.input.shift = true;
            self.ctx.input.keys.push(Key::Tab);
            self.frames(1);
            self.ctx.input.shift = false;
            self.frames(1);
        }

        fn type_text(&mut self, text: &str) {
            self.ctx.input.text.push_str(text);
            self.frames(2);
        }

        /// Presses and releases at a point, then takes the pointer away.
        fn click_at(&mut self, x: f32, y: f32) {
            self.ctx.input.pointer = Some((x, y));
            self.frames(1);
            (self.ctx.input.pressed, self.ctx.input.down) = (true, true);
            self.frames(1);
            (self.ctx.input.released, self.ctx.input.down) = (true, false);
            self.frames(1);
            self.ctx.input.pointer = None;
            self.frames(2);
        }

        fn click(&mut self, role: Role, label: &str) {
            let r = self.rect(role, label);
            self.click_at(r.x + r.w / 2.0, r.y + r.h / 2.0);
        }

        fn nodes(&self) -> Vec<(NodeId, Node)> {
            self.ctx.accessibility().nodes
        }

        fn find(&self, role: Role, label: &str) -> Option<Node> {
            self.nodes().into_iter().find(|(_, n)| n.role() == role && n.label() == Some(label)).map(|(_, n)| n)
        }

        fn node(&self, role: Role, label: &str) -> Node {
            self.find(role, label).unwrap_or_else(|| panic!("no {role:?} named {label}"))
        }

        fn first(&self, role: Role) -> Option<Node> {
            self.nodes().into_iter().find(|(_, n)| n.role() == role).map(|(_, n)| n)
        }

        fn rect(&self, role: Role, label: &str) -> Rect {
            rect_of(&self.node(role, label))
        }

        /// The role and the name of the widget that has the keyboard.
        fn focused(&self) -> Option<(Role, String)> {
            let tree = self.ctx.accessibility();
            let focus = tree.focus;
            let node = tree.nodes.into_iter().find(|(id, n)| *id == focus && n.role() != Role::Window)?.1;
            Some((node.role(), node.label().unwrap_or_default().to_owned()))
        }

        fn is_focused(&self, role: Role, label: &str) -> bool {
            self.focused().is_some_and(|(r, l)| r == role && l == label)
        }

        /// Presses Tab until the widget has the keyboard.
        fn tab_to(&mut self, role: Role, label: &str) {
            for _ in 0..24 {
                if self.is_focused(role, label) {
                    return;
                }
                self.key(Key::Tab);
            }
            panic!("Tab never reached {role:?} {label}: {:?}", self.focused());
        }

        fn pixel(&self, x: f32, y: f32) -> u32 {
            let shot = self.target.snapshot();
            shot.pixels[(y.floor() as u32 * shot.width + x.floor() as u32) as usize] & 0x00ff_ffff
        }

        fn shot(&self) -> Vec<u32> {
            self.target.snapshot().pixels.clone()
        }

        fn palette(&self) -> SegalPalette {
            self.app.theme.palette
        }
    }

    fn rect_of(node: &Node) -> Rect {
        let b = node.bounds().expect("bounds");
        Rect::new(b.x0 as f32, b.y0 as f32, (b.x1 - b.x0) as f32, (b.y1 - b.y0) as f32)
    }

    fn rgb(color: Color) -> u32 {
        let channel = |v: f32| (v * 255.0).round() as u32;
        (channel(color.r) << 16) | (channel(color.g) << 8) | channel(color.b)
    }

    /// `over`, as translucent as it is, on the opaque `under`.
    fn on(under: Color, over: Color) -> Color {
        let blend = |u: f32, o: f32| u + (o - u) * over.a;
        Color { r: blend(under.r, over.r), g: blend(under.g, over.g), b: blend(under.b, over.b), a: 1.0 }
    }

    /// Whether two pixels differ by at most `by` on every channel: a blended color is rounded.
    fn close(a: u32, b: u32, by: u32) -> bool {
        [16, 8, 0].into_iter().all(|shift| ((a >> shift) & 0xff).abs_diff((b >> shift) & 0xff) <= by)
    }

    #[track_caller]
    fn assert_pixel(stage: &Stage, (x, y): (f32, f32), expected: Color, what: &str) {
        let got = stage.pixel(x, y);
        assert!(close(got, rgb(expected), 2), "{what} at ({x}, {y}): {got:06x}, expected {:06x}", rgb(expected));
    }

    /// The middle of the left edge of `r`, `inside` px in.
    fn left_of(r: Rect, inside: f32) -> (f32, f32) {
        (r.x + inside, r.y + r.h / 2.0)
    }

    /// The user's own colors that leave the least contrast for a widget, of the pairs the themes'
    /// tests sweep, and one more.
    const OWN_COLORS: [(u32, u32); 5] =
        [(0x00ff00, 0xff00ff), (0x3b51d3, 0xff0000), (0xb4065f, 0x000000), (0xff00ff, 0x00ff00), (0x10272b, 0xff8800)];

    /// Every preset and a theme of the user's own colors, without motion.
    fn themes() -> impl Iterator<Item = (&'static str, SegalTheme)> {
        let (base, accent) = OWN_COLORS[4];
        let own = (CUSTOM_PRESET, ThemeColors::from_rgb(base, accent));
        let named = ALL_PRESETS.iter().map(|preset| (preset.id, preset.colors));
        named.chain([own]).map(|(name, colors)| (name, SegalTheme::from_colors(colors).with_reduced_motion(true)))
    }

    #[test]
    fn every_widget_has_its_role_and_its_name() {
        let mut stage = Stage::new();
        let navigation = stage.node(Role::Navigation, NAV_LABEL);
        assert_eq!(navigation.children().len(), 2, "two groups");
        let group = stage.node(Role::Group, "会話の基本");
        assert_eq!(group.children().len(), 3, "its name and two pages");
        let current = stage.node(Role::Link, NAV[0]);
        assert_eq!(current.aria_current(), Some(AriaCurrent::Page));
        assert_eq!(stage.node(Role::Link, NAV[1]).aria_current(), None);

        let list = stage.node(Role::TabList, TABS_LABEL);
        assert_eq!(list.children().len(), 2);
        assert_eq!(stage.node(Role::Tab, PAGES[0].1).is_selected(), Some(true));
        assert_eq!(stage.node(Role::Tab, PAGES[1].1).is_selected(), Some(false));
        // The page is named by its tab, and holds what was declared in it.
        let panel = stage.node(Role::TabPanel, PAGES[0].1);
        assert_eq!(panel.children().len(), 6);

        // The combobox carries its name itself, and nothing around it is named again.
        let combobox = stage.node(Role::ComboBox, ENGINE_LABEL);
        assert_eq!(combobox.is_expanded(), Some(false));
        assert!(stage.find(Role::Group, ENGINE_LABEL).is_none());

        let download = stage.node(Role::ProgressIndicator, DOWNLOAD_LABEL);
        assert_eq!(
            (download.numeric_value(), download.min_numeric_value(), download.max_numeric_value()),
            (Some(0.4), Some(0.0), Some(1.0))
        );
        // Work of unknown length has no value.
        assert_eq!(stage.node(Role::ProgressIndicator, START_LABEL).numeric_value(), None);

        stage.click(Role::Button, OPEN);
        let dialog = stage.node(Role::Dialog, REVIEW_TITLE);
        assert!(dialog.is_modal());
        stage.key(Key::Escape);
        assert!(stage.first(Role::Dialog).is_none());

        stage.click(Role::Button, NOTIFY);
        let notice = stage.node(Role::Status, NOTICE);
        assert_eq!(notice.live(), Some(Live::Polite));
        assert_eq!(notice.description(), Some("設定を書き込みました"));
    }

    #[test]
    fn notices_have_distinct_marks_even_without_color_and_keep_their_urgency() {
        let mut marks = Vec::new();
        for tone in [ToastTone::Info, ToastTone::Success, ToastTone::Warning, ToastTone::Failed] {
            let mut stage = Stage::new();
            stage.app.notice = tone;
            stage.click(Role::Button, NOTIFY);
            let notice = stage.node(Role::Status, NOTICE);
            let live = if tone == ToastTone::Failed { Live::Assertive } else { Live::Polite };
            assert_eq!(notice.live(), Some(live), "{tone:?}");
            assert_eq!(notice.description(), Some("設定を書き込みました"));

            // CPUI centers the icon before the words. Compare silhouettes, ignoring the ink.
            let card = rect_of(&notice);
            let theme = stage.ctx.theme();
            let size = (theme.font_size + 2.0) as usize;
            let pad = (theme.spacing * 1.5) as usize;
            let x = card.x as usize + pad;
            let y = (card.y + (card.h - size as f32) / 2.0).floor() as usize;
            let shot = stage.target.snapshot();
            let mut mark = Vec::new();
            for row in y..y + size {
                let start = row * shot.width as usize + x;
                let ink = |pixel: &u32| !close(*pixel, rgb(theme.surface), 2);
                mark.extend(shot.pixels[start..start + size].iter().map(ink));
                assert!(!shot.pixels[start + size..start + size + pad - 1].iter().any(ink), "{tone:?}: no gap");
            }
            assert!(mark.contains(&true), "{tone:?}: missing icon");
            assert!(!marks.contains(&mark), "{tone:?}: repeated icon");
            marks.push(mark);
        }
    }

    #[test]
    fn tabs_are_one_hairline_with_the_selected_tab_raised() {
        for (name, theme) in themes() {
            let mut stage = Stage::with(theme, 900.0, 600.0, false);
            let p = stage.palette();
            let bar = stage.rect(Role::TabList, TABS_LABEL);
            assert_eq!(bar.h, 38.0, "{name}: 32 px tabs, 2 px around them and the hairline");
            assert_pixel(&stage, left_of(bar, 0.0), p.border, &format!("{name}: the hairline"));
            assert_pixel(&stage, (bar.x + bar.w / 2.0, bar.y), p.border, &format!("{name}: the hairline on top"));
            let (first, second) = (stage.rect(Role::Tab, PAGES[0].1), stage.rect(Role::Tab, PAGES[1].1));
            assert_eq!((first.h, first.y - bar.y), (32.0, 3.0), "{name}");
            let active = if p.is_light() { p.selected } else { p.surface_elevated };
            assert_pixel(&stage, left_of(first, 3.0), active, &format!("{name}: the selected tab"));
            assert_pixel(&stage, left_of(second, 3.0), p.canvas, &format!("{name}: a tab at rest has no fill"));
            assert_pixel(&stage, left_of(bar, 1.5), p.canvas, &format!("{name}: no fill under the tabs"));

            stage.tab_to(Role::TabList, TABS_LABEL);
            stage.key(Key::Right);
            assert_eq!(stage.app.page, 1, "{name}");
            assert_pixel(&stage, left_of(second, 3.0), active, &format!("{name}: the mark follows"));
            assert_pixel(&stage, left_of(first, 3.0), p.canvas, &format!("{name}: and leaves the first tab"));
        }
    }

    #[test]
    fn the_keyboard_moves_through_the_tabs() {
        let mut stage = Stage::with(SegalTheme::lilac().with_reduced_motion(true), 900.0, 600.0, true);
        stage.tab_to(Role::TabList, TABS_LABEL);
        stage.key(Key::Right);
        assert_eq!(stage.app.page, 1);
        assert_eq!(stage.node(Role::Tab, LONG_PAGES[1].1).is_selected(), Some(true));
        assert!(stage.find(Role::TabPanel, LONG_PAGES[1].1).is_some(), "the page is the selected tab's");
        stage.key(Key::End);
        assert_eq!(stage.app.page, 2);
        stage.key(Key::Home);
        assert_eq!(stage.app.page, 0);
        stage.key(Key::Left);
        assert_eq!(stage.app.page, 0, "the first tab is an end");
        // The bar is one stop: the next Tab leaves it.
        stage.key(Key::Tab);
        assert_eq!(stage.focused().map(|(role, _)| role), Some(Role::ComboBox));
        stage.shift_tab();
        assert!(stage.is_focused(Role::TabList, TABS_LABEL));

        // A press on a tab selects it too.
        stage.click(Role::Tab, LONG_PAGES[2].1);
        assert_eq!(stage.app.page, 2);
    }

    #[test]
    fn a_panel_fade_restarts_on_selection_and_leaves_focus_on_the_bar() {
        struct Panels {
            theme: SegalTheme,
            page: usize,
            fade: f32,
        }
        impl App for Panels {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let pages = [(0, "Audio"), (1, "Display")];
                let bar = tabs(ui, &self.theme, TABS_LABEL, &mut self.page, &pages);
                self.fade = fading_tab_panel(ui, &self.theme, &bar, pages[self.page].1, |ui, fade| {
                    ui.button("Apply");
                    fade
                });
            }
        }
        for reduced in [false, true] {
            let mut theme = SegalTheme::default().with_reduced_motion(reduced);
            theme.motion.fast = 0.064;
            let mut bench = Bench::new(theme, Panels { theme, page: 0, fade: 0.0 });
            assert_eq!(bench.app.fade, 1.0);
            bench.key(Key::Tab);
            bench.ctx.input.keys.push(Key::Right);
            bench.frames(1);
            assert_eq!(bench.app.fade, 0.0);
            assert!(bench.has(Role::TabPanel, "Display"));
            assert!(!bench.has(Role::TabPanel, "Audio"));
            bench.frames(2);
            assert_eq!(bench.app.fade, 0.875);
            bench.ctx.input.keys.push(Key::Left);
            bench.frames(1);
            assert_eq!(bench.app.fade, 0.0);
            assert!(bench.has(Role::TabPanel, "Audio"));
            let tree = bench.ctx.accessibility();
            assert!(tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.role() == Role::TabList));
            assert_eq!(bench.node(Role::Tab, "Audio").is_selected(), Some(true));
            bench.frames(4);
            assert_eq!(bench.app.fade, 1.0);
            bench.app.theme.motion.fast = 0.0;
            bench.key(Key::Right);
            assert_eq!(bench.app.page, 1);
            assert_eq!(bench.app.fade, 1.0);
        }
    }

    #[test]
    fn tabs_too_wide_for_their_container_scroll_sideways() {
        let theme = SegalTheme::lilac().with_reduced_motion(true);
        let mut stage = Stage::with(theme, 480.0, 600.0, true);
        let p = stage.palette();
        // The page is 480 - 192 (the rail) - 2 × 16 (its padding) wide.
        let (left, right) = (192.0 + 16.0, 480.0 - 16.0);
        let list = stage.rect(Role::TabList, TABS_LABEL);
        let native_scroll = cfg!(feature = "cpui-05");
        if native_scroll {
            assert_eq!(list.w, right - left);
            assert_eq!(stage.rect(Role::Tab, LONG_PAGES[2].1).w, 0.0);
        } else {
            assert!(list.w > right - left, "the tabs are wider than the page: {list:?}");
        }
        assert_eq!((list.x, list.y, list.h), (left, 16.0, 38.0), "the tabs keep their place and their size");
        let middle = list.y + list.h / 2.0;
        assert_pixel(&stage, (left, middle), p.border, "the bar's hairline on the left");
        if native_scroll {
            // The last visible glyph varies with the system font. Check the viewport edge.
            assert_pixel(&stage, (right + 0.5, middle), p.canvas, "the bar ends at the page edge");
        } else {
            assert_pixel(&stage, (right - 1.5, middle), p.canvas, "the tabs are cut off within the page");
        }
        assert_pixel(&stage, (right + 4.0, middle), p.canvas, "and nothing is drawn past it");
        // The page under the bar keeps its width and its place.
        let panel = stage.rect(Role::TabPanel, LONG_PAGES[0].1);
        assert_eq!((panel.x, panel.y, panel.w), (left, 16.0 + 38.0 + 12.0, right - left));

        // The 0.4 bar extends beyond the window, so CPUI draws its ring inside.
        stage.tab_to(Role::TabList, TABS_LABEL);
        let ring = stage.ctx.theme().ring;
        let inset = if native_scroll { -2.0 } else { 1.0 };
        assert_pixel(&stage, (left + inset, middle), on(p.canvas, ring), "the focus ring");
        assert_pixel(&stage, (left + 20.0, list.y + inset), on(p.canvas, ring), "the focus ring on top");
        stage.key(Key::End);
        assert_eq!(stage.app.page, 2);
        if native_scroll {
            let last = stage.rect(Role::Tab, LONG_PAGES[2].1);
            assert!(last.w > 0.0 && last.x + last.w <= right, "{last:?}");
        }
    }

    #[test]
    fn the_sidebar_is_the_rail_with_the_selected_page_filled() {
        for (name, theme) in themes() {
            let mut stage = Stage::with(theme, 900.0, 600.0, false);
            let p = stage.palette();
            let rail = stage.rect(Role::Navigation, NAV_LABEL);
            assert_eq!((rail.x, rail.y, rail.w, rail.h), (0.0, 0.0, 208.0, 600.0), "{name}");
            assert_pixel(&stage, (2.0, 590.0), p.rail, &format!("{name}: the rail's ground"));
            assert_pixel(&stage, (rail.w + 2.0, 590.0), p.canvas, &format!("{name}: the page beside it"));
            let (first, second) = (stage.rect(Role::Link, NAV[0]), stage.rect(Role::Link, NAV[1]));
            assert_eq!((first.h, second.h), (40.0, 40.0), "{name}");
            assert_pixel(&stage, left_of(first, 3.0), p.selected, &format!("{name}: the selected page"));
            assert_pixel(&stage, left_of(second, 3.0), p.rail, &format!("{name}: a page at rest"));

            // Under the pointer, CPUI shows the same fill at half strength.
            stage.ctx.input.pointer = Some((second.x + second.w / 2.0, second.y + second.h / 2.0));
            stage.frames(3);
            assert_pixel(
                &stage,
                left_of(second, 3.0),
                p.rail.mix(p.selected, 0.5),
                &format!("{name}: under the pointer"),
            );
            stage.ctx.input.pointer = None;
            stage.frames(2);

            stage.click(Role::Link, NAV[1]);
            assert_eq!(stage.app.nav, 1, "{name}");
            assert_pixel(&stage, left_of(second, 3.0), p.selected, &format!("{name}: the page pressed"));
            assert_pixel(&stage, left_of(first, 3.0), p.rail, &format!("{name}: the page left"));
        }
    }

    #[test]
    fn the_keyboard_chooses_a_page_of_the_sidebar() {
        let mut stage = Stage::new();
        stage.key(Key::Tab);
        assert!(stage.is_focused(Role::Link, NAV[0]), "the rail comes first: {:?}", stage.focused());
        stage.key(Key::Tab);
        assert!(stage.is_focused(Role::Link, NAV[1]));
        assert_eq!(stage.app.nav, 0, "moving the focus chooses nothing");
        stage.key(Key::Enter);
        assert_eq!(stage.app.nav, 1);
        assert_eq!(stage.node(Role::Link, NAV[1]).aria_current(), Some(AriaCurrent::Page));
        stage.key(Key::Tab);
        stage.key(Key::Space);
        assert_eq!(stage.app.nav, 2);
        stage.shift_tab();
        assert!(stage.is_focused(Role::Link, NAV[1]));
    }

    #[test]
    fn the_combobox_is_the_field_and_lists_its_options_under_it() {
        for (name, theme) in themes() {
            let mut stage = Stage::with(theme, 900.0, 600.0, false);
            let p = stage.palette();
            let field = stage.app.field;
            assert_eq!(field.h, 40.0, "{name}");
            assert_pixel(&stage, left_of(field, 0.0), p.field_border, &format!("{name}: the field's border"));
            assert_pixel(&stage, left_of(field, 4.0), p.surface, &format!("{name}: the field's fill"));

            stage.tab_to(Role::ComboBox, ENGINE_LABEL);
            stage.key(Key::Down);
            let list = rect_of(&stage.first(Role::ListBox).expect("the list"));
            assert_eq!((list.x, list.w), (field.x, field.w), "{name}: as wide as the field");
            assert!(list.y >= field.y + field.h, "{name}: under the field");
            assert_pixel(&stage, left_of(list, 0.0), p.field_border, &format!("{name}: the list's edge"));
            let (active, rest) = (stage.rect(Role::ListBoxOption, "Alpha"), stage.rect(Role::ListBoxOption, "Bravo"));
            assert_pixel(&stage, left_of(active, 3.0), p.secondary_hover, &format!("{name}: the row the keys are on"));
            assert_pixel(&stage, left_of(rest, 3.0), p.surface, &format!("{name}: a row at rest"));
        }
    }

    /// The plan of Segal's stage 2 lists the combobox with the switch as a target that UI scaling
    /// does not reach (impeccable critique P2 #13). Its field is CPUI's own and as tall as the
    /// scaled controls, so a press anywhere on it opens the list at any scaling.
    #[test]
    fn the_combobox_takes_a_press_anywhere_on_its_field_at_any_ui_scaling() {
        for percent in [100, 150, 200] {
            let theme = SegalTheme::lilac().with_ui_scaling(percent).with_reduced_motion(true);
            let mut stage = Stage::with(theme, 900.0, 600.0, false);
            let field = stage.app.field;
            assert_eq!(field.h, theme.to_cpui_theme().control_height, "{percent}%: the field's height");
            let expanded = |stage: &Stage| stage.first(Role::ComboBox).and_then(|n| n.is_expanded());
            assert_eq!(expanded(&stage), Some(false), "{percent}%");
            // Just inside the field's top left corner, past its edge and rounding.
            let inset = theme.radii.control.max(2.0);
            stage.click_at(field.x + inset, field.y + 2.0);
            assert_eq!(expanded(&stage), Some(true), "{percent}%: a press at the field's top left opens the list");
        }
    }

    #[test]
    fn settings_commands_cancel_and_repeat_without_retaining_a_selection() {
        #[derive(Default)]
        struct Finder(Vec<u8>);
        impl App for Finder {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let pages = [(1, "Audio"), (2, "表示設定")];
                if let Some(&page) = settings_command(ui, &SegalTheme::default(), "設定を検索", &pages) {
                    self.0.push(page);
                }
            }
        }
        let mut app = Finder::default();
        let mut target = Offscreen::new(320., 280., 1.).unwrap();
        let mut ctx = Context::new(SegalTheme::default().to_cpui_theme());
        ctx.set_window_focused(true);
        let mut step = |text: &str, keys: &[Key]| {
            ctx.input.text.push_str(text);
            ctx.input.keys.extend_from_slice(keys);
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
        };
        step("", &[]);
        step("", &[Key::Tab]);
        step("Audio", &[]);
        step("", &[Key::Escape]);
        for _ in 0..2 {
            step("表示", &[]);
            step("", &[Key::Enter]);
        }
        step("", &[Key::Down]);
        step("", &[Key::Enter]);
        assert_eq!(app.0, [2, 2, 1]);
        let tree = ctx.accessibility();
        let (_, field) = tree.nodes.iter().find(|(_, n)| n.role() == Role::ComboBox).unwrap();
        assert_eq!(field.label(), Some("設定を検索"));
        assert_eq!(field.is_expanded(), Some(false));
        assert!(field.value().unwrap_or_default().is_empty());
    }

    #[test]
    fn the_keyboard_opens_filters_chooses_and_closes_the_combobox() {
        let mut stage = Stage::new();
        stage.tab_to(Role::ComboBox, ENGINE_LABEL);
        let expanded = |stage: &Stage| stage.first(Role::ComboBox).and_then(|n| n.is_expanded());
        assert_eq!(expanded(&stage), Some(false));
        stage.key(Key::Down);
        assert_eq!(expanded(&stage), Some(true));
        assert_eq!(stage.first(Role::ListBox).and_then(|n| n.size_of_set()), Some(ENGINES.len()));
        stage.key(Key::Down);
        stage.key(Key::Enter);
        assert_eq!(stage.app.engine, "b");
        assert_eq!(expanded(&stage), Some(false));
        assert_eq!(stage.first(Role::ComboBox).and_then(|n| n.value().map(str::to_owned)).as_deref(), Some("Bravo"));

        // Escape closes the list, keeps the choice and leaves the keyboard in the field.
        stage.key(Key::Down);
        stage.key(Key::Up);
        stage.key(Key::Escape);
        assert_eq!(expanded(&stage), Some(false));
        assert!(stage.first(Role::ListBox).is_none());
        assert_eq!(stage.app.engine, "b");
        assert!(stage.is_focused(Role::ComboBox, ENGINE_LABEL), "{:?}", stage.focused());

        // What is typed filters the options; tabbed into, the field is typed over.
        stage.shift_tab();
        stage.tab_to(Role::ComboBox, ENGINE_LABEL);
        stage.type_text("ch");
        assert_eq!(expanded(&stage), Some(true));
        assert_eq!(stage.first(Role::ListBox).and_then(|n| n.size_of_set()), Some(1));
        stage.key(Key::Enter);
        assert_eq!(stage.app.engine, "c");
        assert_eq!(expanded(&stage), Some(false));

        stage.shift_tab();
        stage.tab_to(Role::ComboBox, ENGINE_LABEL);
        stage.type_text("br");
        assert_eq!(stage.node(Role::ComboBox, ENGINE_LABEL).value(), Some("br"));
        stage.key(Key::Escape);
        assert_eq!(stage.node(Role::ComboBox, ENGINE_LABEL).value(), Some("Charlie"));
        assert_eq!(stage.app.engine, "c");
        assert_eq!(expanded(&stage), Some(false));
    }

    #[test]
    fn a_dialog_stands_on_its_own_ground_over_the_dimmed_window() {
        for (name, theme) in themes() {
            let mut stage = Stage::with(theme, 900.0, 600.0, false);
            let p = stage.palette();
            stage.click(Role::Button, OPEN);
            let panel = stage.rect(Role::Dialog, REVIEW_TITLE);
            assert_eq!(panel.w, 512.0, "{name}");
            assert!(((panel.x + panel.w / 2.0) - 450.0).abs() <= 0.5, "{name}: in the middle of the window");
            assert_pixel(&stage, left_of(panel, 0.0), p.dialog_border, &format!("{name}: the dialog's edge"));
            assert_pixel(&stage, left_of(panel, 6.0), p.dialog, &format!("{name}: the dialog's ground"));
            assert_pixel(&stage, (2.0, 590.0), on(p.rail, p.scrim), &format!("{name}: the rail is dimmed"));
            assert_pixel(&stage, (880.0, 590.0), on(p.canvas, p.scrim), &format!("{name}: and so is the page"));
            // No shadow: next to the edge, the dimmed page is as it is anywhere else.
            let beside = (panel.x + panel.w + 2.0, panel.y + panel.h / 2.0);
            assert_pixel(&stage, beside, on(p.canvas, p.scrim), &format!("{name}: no shadow beside it"));
            let under = (panel.x + panel.w / 2.0, panel.y + panel.h + 3.0);
            assert_pixel(&stage, under, on(p.canvas, p.scrim), &format!("{name}: no shadow under it"));
            // What stands in the dialog is drawn as anywhere else.
            assert_eq!(stage.app.inner_surface, Some(p.surface), "{name}");
            // But for a tooltip, which has the dialog's color elsewhere and would show no edge.
            assert_eq!(
                (stage.app.inner_tooltip, theme.to_cpui_theme().tooltip),
                (Some(p.secondary_hover), p.dialog),
                "{name}"
            );
        }
    }

    #[test]
    fn a_dialog_keeps_the_keyboard_and_gives_it_back() {
        let mut stage = Stage::new();
        stage.tab_to(Role::Button, OPEN);
        stage.key(Key::Enter);
        assert!(stage.find(Role::Dialog, REVIEW_TITLE).is_some());
        assert!(stage.is_focused(Role::Button, FETCH), "its first control has the keyboard: {:?}", stage.focused());
        stage.key(Key::Tab);
        assert!(stage.is_focused(Role::Button, CLOSE));
        stage.key(Key::Tab);
        assert!(stage.is_focused(Role::Button, FETCH), "Tab stays in the dialog: {:?}", stage.focused());
        stage.shift_tab();
        assert!(stage.is_focused(Role::Button, CLOSE), "and so does Shift+Tab: {:?}", stage.focused());
        // Nothing behind it takes the keyboard.
        stage.key(Key::Right);
        assert_eq!(stage.app.page, 0);

        stage.key(Key::Escape);
        assert!(stage.first(Role::Dialog).is_none(), "Escape closes it");
        assert!(stage.is_focused(Role::Button, OPEN), "the focus is back: {:?}", stage.focused());

        // Opened again, the first control takes the keyboard again; its own button closes it.
        stage.key(Key::Enter);
        assert!(stage.is_focused(Role::Button, FETCH), "{:?}", stage.focused());
        stage.key(Key::Tab);
        stage.key(Key::Space);
        assert!(stage.first(Role::Dialog).is_none());
        assert!(stage.is_focused(Role::Button, OPEN), "{:?}", stage.focused());

        // A press on the dimmed window closes it too.
        stage.key(Key::Enter);
        assert!(stage.first(Role::Dialog).is_some());
        stage.click_at(880.0, 590.0);
        assert!(stage.first(Role::Dialog).is_none());
    }

    #[test]
    fn pressing_enter_twice_cancels_a_destructive_action() {
        let mut stage = Stage::new();
        stage.tab_to(Role::Button, REMOVE);
        stage.key(Key::Enter);
        assert!(stage.is_focused(Role::Button, CANCEL));
        stage.key(Key::Enter);
        assert_eq!(stage.app.confirmed, 0);
        assert!(stage.first(Role::Dialog).is_none());
        assert!(stage.is_focused(Role::Button, REMOVE));
    }

    #[test]
    fn a_question_starts_on_cancel_and_answers_from_the_keyboard() {
        let mut stage = Stage::new();
        stage.tab_to(Role::Button, REMOVE);
        stage.key(Key::Enter);
        let title = "モデルを削除しますか";
        let question = stage.node(Role::Dialog, title);
        assert!(question.is_modal());
        assert!(
            stage.is_focused(Role::Button, CANCEL),
            "what cannot be undone starts on cancel: {:?}",
            stage.focused()
        );
        stage.key(Key::Tab);
        assert!(stage.is_focused(Role::Button, CONFIRM));
        stage.key(Key::Tab);
        assert!(stage.is_focused(Role::Button, CANCEL), "Tab stays in the question");

        // A press outside does nothing, and Escape cancels.
        stage.click_at(880.0, 590.0);
        assert!(stage.find(Role::Dialog, title).is_some());
        stage.key(Key::Escape);
        assert!(stage.first(Role::Dialog).is_none());
        assert_eq!(stage.app.confirmed, 0);
        assert!(stage.is_focused(Role::Button, REMOVE), "the focus is back: {:?}", stage.focused());

        stage.key(Key::Enter);
        stage.key(Key::Tab);
        assert!(stage.is_focused(Role::Button, CONFIRM));
        stage.key(Key::Enter);
        assert_eq!(stage.app.confirmed, 1, "confirmed once");
        assert!(stage.first(Role::Dialog).is_none());
        assert!(stage.is_focused(Role::Button, REMOVE), "{:?}", stage.focused());

        // The question is the dialogs' ground too.
        let p = stage.palette();
        stage.key(Key::Enter);
        let panel = stage.rect(Role::Dialog, title);
        assert_pixel(&stage, left_of(panel, 6.0), p.dialog, "the question's ground");
        assert_pixel(&stage, left_of(panel, 0.0), p.dialog_border, "the question's edge");

        // What cannot be undone is red words on no fill (`DESIGN.md` "Components"): the
        // confirming button rests on the question's ground and takes the surface under the
        // pointer, as CPUI's filled danger button would not.
        let confirm = stage.rect(Role::Button, CONFIRM);
        assert_pixel(&stage, left_of(confirm, 3.0), p.dialog, "the confirming button at rest");
        stage.ctx.input.pointer = Some(left_of(confirm, 3.0));
        stage.frames(3);
        assert_pixel(&stage, left_of(confirm, 3.0), p.surface, "the confirming button under the pointer");
    }

    #[test]
    fn a_notice_shows_beside_the_rail_and_closes_from_the_keyboard() {
        for (name, theme) in themes() {
            let mut stage = Stage::with(theme, 900.0, 600.0, false);
            let p = stage.palette();
            stage.click(Role::Button, NOTIFY);
            let notice = stage.rect(Role::Status, NOTICE);
            assert_eq!(notice.x, 208.0 + 16.0, "{name}: beside the rail");
            // Its height follows the font's.
            assert!(
                (notice.y + notice.h - (600.0 - 16.0)).abs() < 0.01,
                "{name}: at the bottom of the content: {notice:?}"
            );
            assert_eq!(notice.w, 360.0, "{name}");
            // CPUI draws a notice with the app's theme: the surface, the field border, the
            // control radius.
            assert_pixel(&stage, left_of(notice, 6.0), p.surface, &format!("{name}: the notice's ground"));
            assert_pixel(&stage, left_of(notice, 0.0), p.field_border, &format!("{name}: the notice's edge"));
            assert_eq!(stage.ctx.theme().radius_lg, 8.0, "{name}");
        }

        let mut stage = Stage::new();
        stage.tab_to(Role::Button, NOTIFY);
        stage.key(Key::Enter);
        assert!(stage.find(Role::Status, NOTICE).is_some());
        // The notice comes after everything else in the Tab order.
        stage.key(Key::Tab);
        assert_eq!(stage.focused().map(|(role, _)| role), Some(Role::Button));
        let (_, close) = stage.focused().expect("the notice's close button");
        assert!(![OPEN, REMOVE, NOTIFY].contains(&close.as_str()), "{close}");
        assert_eq!(close, cpui::Locale::en().ok);
        stage.key(Key::Escape);
        stage.frames(2);
        assert!(stage.first(Role::Status).is_none(), "Escape closes the notice that has the keyboard");

        stage.tab_to(Role::Button, NOTIFY);
        stage.key(Key::Enter);
        stage.key(Key::Tab);
        stage.key(Key::Enter);
        stage.frames(2);
        assert!(stage.first(Role::Status).is_none(), "and so does its close button");
    }

    #[test]
    fn a_notice_slides_over_the_rail_only_in_a_window_too_narrow_for_it() {
        let theme = SegalTheme::lilac().with_reduced_motion(true);
        // Room for a readable notice beside the rail: it stays clear of the rail.
        let mut stage = Stage::with(theme, 600.0, 400.0, false);
        stage.app.rail = 200.0;
        stage.click(Role::Button, NOTIFY);
        let notice = stage.rect(Role::Status, NOTICE);
        assert_eq!((notice.x, notice.w), (216.0, 360.0));
        // Too narrow: as far over the rail as a readable notice needs, and inside the window.
        let mut stage = Stage::with(theme, 400.0, 400.0, false);
        stage.app.rail = 160.0;
        stage.click(Role::Button, NOTIFY);
        let notice = stage.rect(Role::Status, NOTICE);
        assert_eq!((notice.x, notice.w), (64.0, 320.0));
        // On the main page the notices are at the top, under the bars.
        let mut stage = Stage::with(theme, 900.0, 600.0, false);
        (stage.app.rail, stage.app.placement) = (240.0, (ToastPlacement::Conversation, 80.0));
        stage.frames(2);
        stage.click(Role::Button, NOTIFY);
        let notice = stage.rect(Role::Status, NOTICE);
        assert_eq!((notice.x, notice.y), (240.0 + 16.0, 80.0 + 16.0));
    }
    #[test]
    fn history_loading_pulses_in_place_and_rests_under_reduced_motion() {
        struct History(SegalTheme);
        impl App for History {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(160).children(|ui| history_skeleton(ui, &self.0, "Loading history"));
            }
        }

        for scale in [40, 100, 200] {
            for reduced in [false, true] {
                let theme = SegalTheme::lilac().with_ui_scaling(scale).with_reduced_motion(reduced);
                let mut bench = Bench::new(theme, History(theme));
                let bounds = |b: &Bench<History>| rect_of(&b.node(Role::ProgressIndicator, "Loading history"));
                let area = bounds(&bench);
                assert_eq!(area.w, 160.0);
                assert_eq!(area.h, theme.typography.description + theme.spacing.small + theme.typography.body_large);
                let before = bench.target.snapshot().pixels.clone();
                bench.ctx.input.time = Some(bench.start + Duration::from_secs(1));
                let frame = bench.ctx.frame(&mut bench.target, &mut bench.app);
                assert_eq!(bounds(&bench), area);
                assert_eq!(frame.repaint, !reduced);
                assert_eq!(before == bench.target.snapshot().pixels, reduced);
            }
        }
    }

    #[test]
    fn a_narrow_progress_bar_keeps_its_center_mark_under_reduced_motion() {
        struct Narrow(SegalTheme);
        impl App for Narrow {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(12.0).children(|ui| {
                    progress(ui, &self.0, ReadoutTone::Warning, START_LABEL, None);
                });
            }
        }

        let theme = SegalTheme::lilac();
        let reduced = theme.with_reduced_motion(true);
        for (context, widget) in [(reduced, theme), (theme, reduced), (reduced, reduced)] {
            let bench = Bench::new(context, Narrow(widget));
            let bar = rect_of(&bench.node(Role::ProgressIndicator, START_LABEL));
            assert_eq!(bar.w, 12.0);
            let shot = bench.target.snapshot();
            let row = (bar.y + bar.h / 2.0) as usize * shot.width as usize + bar.x as usize;
            for (offset, color) in
                [(1, theme.palette.track), (6, theme.palette.state_warning), (10, theme.palette.track)]
            {
                assert!(close(shot.pixels[row + offset], rgb(color), 2), "pixel {offset}");
            }
        }
    }

    #[test]
    fn progress_fills_the_groove_in_the_tones_color() {
        for (name, theme) in themes() {
            let stage = Stage::with(theme, 900.0, 600.0, false);
            let p = stage.palette();
            let bar = stage.rect(Role::ProgressIndicator, DOWNLOAD_LABEL);
            assert_eq!(bar.h, 6.0, "{name}");
            let at = |part: f32| (bar.x + bar.w * part, bar.y + bar.h / 2.0);
            assert_pixel(&stage, at(0.2), p.state_active, &format!("{name}: the value"));
            assert_pixel(&stage, at(0.39), p.state_active, &format!("{name}: up to the value"));
            assert_pixel(&stage, at(0.42), p.track, &format!("{name}: the groove after it"));
            assert_pixel(&stage, at(0.9), p.track, &format!("{name}: the groove"));

            // Work of unknown length, without motion: a lit part in the middle of the groove.
            let bar = stage.rect(Role::ProgressIndicator, START_LABEL);
            assert_eq!(bar.h, 6.0, "{name}");
            let at = |part: f32| (bar.x + bar.w * part, bar.y + bar.h / 2.0);
            assert_pixel(&stage, at(0.5), p.state_warning, &format!("{name}: the lit part, in the tone's color"));
            assert_pixel(&stage, at(0.1), p.track, &format!("{name}: the groove before it"));
            assert_pixel(&stage, at(0.9), p.track, &format!("{name}: the groove after it"));
        }
    }

    #[test]
    fn keyboard_focus_shows_on_every_ground() {
        for (name, theme) in themes() {
            let mut stage = Stage::with(theme, 900.0, 600.0, false);
            let p = stage.palette();
            let ring = stage.ctx.theme().ring;
            assert_eq!(rgb(ring), rgb(p.focus), "{name}: the ring is the focus color");
            // CPUI draws the ring 3 px wide outside the widget.
            let outside = |r: Rect| (r.x - 2.0, r.y + r.h / 2.0);

            stage.key(Key::Tab);
            let page = stage.rect(Role::Link, NAV[0]);
            assert_pixel(&stage, outside(page), on(p.rail, ring), &format!("{name}: round a page of the rail"));
            stage.tab_to(Role::TabList, TABS_LABEL);
            assert_pixel(&stage, outside(page), p.rail, &format!("{name}: and gone from it"));
            let bar = stage.rect(Role::TabList, TABS_LABEL);
            assert_pixel(&stage, outside(bar), on(p.canvas, ring), &format!("{name}: round the tabs"));
            stage.key(Key::Tab);
            let field = stage.app.field;
            assert_pixel(&stage, outside(field), on(p.canvas, ring), &format!("{name}: round the combobox"));
            assert_pixel(&stage, left_of(field, 0.0), p.primary, &format!("{name}: whose border turns to the accent"));

            stage.tab_to(Role::Button, OPEN);
            stage.key(Key::Enter);
            let first = stage.rect(Role::Button, FETCH);
            assert_pixel(&stage, outside(first), on(p.dialog, ring), &format!("{name}: round a button in a dialog"));
        }
    }

    #[test]
    fn every_theme_keeps_the_widgets_readable() {
        let own = OWN_COLORS.map(|(base, accent)| ThemeColors::from_rgb(base, accent));
        for colors in ALL_PRESETS.iter().map(|preset| preset.colors).chain(own) {
            let theme = SegalTheme::from_colors(colors);
            let (p, name) = (theme.palette, format!("{} {}", colors.base_hex(), colors.accent_hex()));
            let reaches = |a: Color, b: Color, min: f32, what: &str| {
                assert!(contrast_ratio(a, b) >= min, "{name}: {what} {:.2}", contrast_ratio(a, b));
            };
            // Tabs: the selected tab's words on its fill; the others' on the grounds.
            let active_tab = if p.is_light() { p.selected } else { p.surface_elevated };
            reaches(p.text, active_tab, 4.5, "selected tab");
            for ground in [p.canvas, p.surface, p.rail, p.dialog] {
                reaches(p.secondary_text, ground, 4.5, "tab at rest");
            }
            // Sidebar: names and icons on the rail, on the selection, and on the selection at
            // half strength under the pointer.
            for ground in [p.rail, p.selected, p.rail.mix(p.selected, 0.5)] {
                reaches(p.text, ground, 4.5, "page name");
                reaches(p.secondary_text, ground, 4.5, "page icon and group name");
            }
            // Combobox: the value and the placeholder in the field, the rows of the list.
            reaches(p.text, p.surface, 4.5, "combobox value");
            reaches(p.description_text, p.surface, 4.5, "combobox placeholder");
            reaches(p.text, p.secondary_hover, 4.5, "combobox row under the keys");
            reaches(p.field_border, p.surface, 3.5, "combobox border");
            // Dialog: its title, its words and the fields in it.
            reaches(p.text, p.dialog, 4.5, "dialog title");
            reaches(p.description_text, p.dialog, 4.5, "dialog description");
            reaches(p.field_border, p.dialog, 3.0, "field in a dialog");
            // Toast: CPUI draws it on the surface.
            reaches(p.text, p.surface, 4.5, "notice");
            reaches(p.description_text, p.surface, 4.5, "notice's second line");
            // Progress: the value against the groove.
            for fill in [p.state_active, p.state_warning, p.state_failed] {
                reaches(fill, p.track, 3.0, "progress value");
            }
            // The focus ring, as translucent as CPUI's theme has it, on every ground a widget
            // stands on.
            let ring = theme.to_cpui_theme().ring;
            for ground in [p.canvas, p.surface, p.rail, p.dialog] {
                reaches(on(ground, ring), ground, 3.0, "focus ring");
            }
        }
    }

    #[test]
    fn nothing_overflows_or_collapses_at_any_ui_scaling_or_width() {
        for percent in [40, 70, 100, 150, 200] {
            for width in [320.0_f32, 480.0, 900.0] {
                for long in [false, true] {
                    let theme = SegalTheme::lilac().with_ui_scaling(percent).with_reduced_motion(true);
                    let mut stage = Stage::with(theme, width, 600.0, long);
                    let at = format!("{percent}% at {width} px, long labels: {long}");
                    let (pages, nav) = (stage.app.pages(), stage.app.nav());
                    let check = |stage: &Stage, role: Role, label: &str| {
                        let r = stage.rect(role, label);
                        assert!(r.w >= 1.0 && r.h >= 1.0, "{at}: {role:?} {label} collapsed: {r:?}");
                        assert!(
                            r.x >= -0.5 && r.x + r.w <= width + 0.5,
                            "{at}: {role:?} {label} leaves the window: {r:?}"
                        );
                    };
                    check(&stage, Role::Navigation, NAV_LABEL);
                    let rail = stage.rect(Role::Navigation, NAV_LABEL);
                    for name in nav {
                        check(&stage, Role::Link, name);
                        let page = stage.rect(Role::Link, name);
                        assert!(page.x + page.w <= rail.x + rail.w + 0.5, "{at}: {name} leaves the rail: {page:?}");
                        assert!(page.h >= 24.0, "{at}: {name} is too low to hit: {page:?}");
                    }
                    // Tabs too wide for the page scroll inside their bar: the bar is checked
                    // in `tabs_too_wide_for_their_container_scroll_sideways`.
                    let bar = stage.rect(Role::TabList, TABS_LABEL);
                    assert!(bar.x >= rail.x + rail.w && bar.h >= 24.0, "{at}: the tabs: {bar:?}");
                    check(&stage, Role::TabPanel, pages[0].1);
                    stage.tab_to(Role::TabList, TABS_LABEL);
                    for (i, &(_, name)) in pages.iter().enumerate() {
                        if i > 0 {
                            stage.key(Key::Right);
                        }
                        let tab = stage.rect(Role::Tab, name);
                        assert!(tab.w >= 1.0 && tab.h >= 24.0, "{at}: tab {name}: {tab:?}");
                    }
                    stage.key(Key::Home);
                    check(&stage, Role::ComboBox, ENGINE_LABEL);
                    check(&stage, Role::ProgressIndicator, DOWNLOAD_LABEL);
                    check(&stage, Role::ProgressIndicator, START_LABEL);

                    stage.tab_to(Role::ComboBox, ENGINE_LABEL);
                    stage.key(Key::Down);
                    let list = rect_of(&stage.first(Role::ListBox).expect("list"));
                    assert!(list.h >= 1.0 && list.x + list.w <= width + 0.5, "{at}: the list: {list:?}");
                    stage.key(Key::Escape);

                    stage.click(Role::Button, NOTIFY);
                    check(&stage, Role::Status, NOTICE);
                    stage.click(Role::Button, OPEN);
                    check(&stage, Role::Dialog, REVIEW_TITLE);
                    let panel = stage.rect(Role::Dialog, REVIEW_TITLE);
                    assert!(panel.y >= -0.5 && panel.y + panel.h <= 600.5, "{at}: the dialog: {panel:?}");
                    check(&stage, Role::Button, FETCH);
                }
            }
        }
    }

    #[test]
    fn reduced_motion_stops_every_transition() {
        // Each step is one frame after what started it, and the frames after it stay the same.
        let settled = |stage: &mut Stage, what: &str| {
            let first = stage.shot();
            for frame in 0..12 {
                stage.frames(1);
                assert!(stage.shot() == first, "{what}: frame {frame} after it differs");
            }
        };
        let still = SegalTheme::lilac().with_reduced_motion(true);
        assert_eq!(still.to_cpui_theme().motion, 0.0);
        let mut stage = Stage::with(still, 900.0, 600.0, false);
        settled(&mut stage, "the bar of work of unknown length");

        let press = |stage: &mut Stage, label: &str| {
            let r = stage.rect(Role::Button, label);
            stage.ctx.input.pointer = Some((r.x + 4.0, r.y + 4.0));
            stage.frames(1);
            (stage.ctx.input.pressed, stage.ctx.input.down) = (true, true);
            stage.frames(1);
            (stage.ctx.input.released, stage.ctx.input.down) = (true, false);
            stage.frames(2);
        };
        press(&mut stage, OPEN);
        assert!(stage.find(Role::Dialog, REVIEW_TITLE).is_some());
        let opening = stage.rect(Role::Dialog, REVIEW_TITLE);
        settled(&mut stage, "a dialog opening");
        assert_eq!(stage.rect(Role::Dialog, REVIEW_TITLE).y, opening.y);
        stage.key(Key::Escape);
        settled(&mut stage, "a dialog closing");
        press(&mut stage, NOTIFY);
        assert!(stage.find(Role::Status, NOTICE).is_some());
        settled(&mut stage, "a notice coming in");
        stage.ctx.input.pointer = None;
        stage.frames(2);
        stage.tab_to(Role::TabList, TABS_LABEL);
        stage.ctx.input.keys.push(Key::Right);
        stage.frames(1);
        settled(&mut stage, "the tabs' mark");

        let mut stage = Stage::with(SegalTheme::lilac(), 900.0, 600.0, false);
        let first = stage.shot();
        assert!(
            (0..12).any(|_| {
                stage.frames(1);
                stage.shot() != first
            }),
            "the bar of work of unknown length does not move"
        );

        // The progress bar keeps moving behind the dialog. Track the panel itself as it rises.
        press(&mut stage, OPEN);
        let opening = stage.rect(Role::Dialog, REVIEW_TITLE);
        stage.frames(12);
        let settled = stage.rect(Role::Dialog, REVIEW_TITLE);
        assert!(settled.y < opening.y, "the dialog did not rise: {opening:?} -> {settled:?}");
    }

    /// Not a check: with `SEGAL_WIDGETS_DUMP` set, leaves pictures of the widgets to look at.
    #[test]
    fn dumps_the_widgets_when_asked() {
        let Some(dir) = std::env::var_os("SEGAL_WIDGETS_DUMP") else { return };
        let dump = |stage: &Stage, name: &str| {
            let shot = stage.target.snapshot();
            let mut bytes = format!("P6\n{} {}\n255\n", shot.width, shot.height).into_bytes();
            for px in &shot.pixels {
                bytes.extend_from_slice(&[(px >> 16) as u8, (px >> 8) as u8, *px as u8]);
            }
            std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ppm")), bytes).expect("dump");
        };
        for (name, theme) in themes() {
            let mut stage = Stage::with(theme, 900.0, 600.0, false);
            stage.app.engine = "b";
            stage.click(Role::Button, NOTIFY);
            stage.tab_to(Role::TabList, TABS_LABEL);
            dump(&stage, &format!("{name}-page"));
            stage.key(Key::Tab);
            stage.key(Key::Down);
            dump(&stage, &format!("{name}-combobox"));
            stage.key(Key::Escape);
            stage.tab_to(Role::Button, OPEN);
            stage.key(Key::Enter);
            dump(&stage, &format!("{name}-dialog"));
            stage.key(Key::Escape);
            stage.tab_to(Role::Button, REMOVE);
            stage.key(Key::Enter);
            dump(&stage, &format!("{name}-question"));
        }
        for (percent, width) in [(40, 480.0), (200, 480.0), (150, 900.0)] {
            let theme = SegalTheme::lilac().with_ui_scaling(percent).with_reduced_motion(true);
            let mut stage = Stage::with(theme, width, 600.0, true);
            stage.click(Role::Button, NOTIFY);
            dump(&stage, &format!("long-{percent}-{width}"));
        }
    }

    const TTS_NAME: &str = "テキスト読み上げ（TTS）";
    const TTS_LABEL: &str = "テキスト読み上げ";
    const MORE: &str = "ほかのページ（2）";
    const MORE_HINT: &str = "用途で選んだものでは出さないページです";
    const FOLD: &str = "詳細設定";
    const INSIDE: &str = "中の操作";

    /// A rail whose rows show less than their names, with a row that acts, beside a fold.
    struct RailAndFold {
        theme: SegalTheme,
        compact: bool,
        page: u8,
        pressed: u32,
        open: bool,
        fold_returned: Option<()>,
    }

    impl App for RailAndFold {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = self.theme;
            let compact = self.compact;
            let width = if compact { sidebar_compact_width(&theme) } else { sidebar_width(&theme) };
            ui.row().fill().bg(theme.palette.canvas).children(|ui| {
                ui.column().w(width).h_fill().p(8.0).bg(theme.palette.rail).children(|ui| {
                    let mut rows = |ui: &mut Ui<'_>| {
                        let tts =
                            SidebarEntry { label: TTS_LABEL, name: TTS_NAME, icon: Some(IconName::Settings), compact };
                        sidebar_entry(ui, &theme, &mut self.page, 0, tts);
                        let plain =
                            SidebarEntry { label: NAV[0], name: NAV[0], icon: Some(IconName::Settings), compact };
                        sidebar_entry(ui, &theme, &mut self.page, 1, plain);
                    };
                    if compact {
                        sidebar_group_rule(ui, &theme, "会話の基本", &mut rows);
                    } else {
                        sidebar_group(ui, &theme, "会話の基本", &mut rows);
                    }
                    let more = SidebarEntry { label: MORE, name: MORE, icon: Some(IconName::ChevronDown), compact };
                    let (_, pressed) = sidebar_action(ui, &theme, more, MORE_HINT);
                    self.pressed += u32::from(pressed);
                });
                ui.column().fill().p(16.0).gap(12.0).children(|ui| {
                    self.fold_returned = fold(ui, &theme, FOLD, &mut self.open, |ui| {
                        ui.button(INSIDE);
                    });
                    ui.button(CLOSE);
                });
            });
        }
    }

    /// Any app drawn off screen, driven by the pointer and the keys.
    struct Bench<A: App> {
        ctx: Context,
        target: Offscreen,
        app: A,
        start: Instant,
        ms: u64,
    }

    impl<A: App> Bench<A> {
        fn new(theme: SegalTheme, app: A) -> Self {
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let target = Offscreen::new(700.0, 400.0, 1.0).expect("offscreen");
            let mut bench = Self { ctx, target, app, start: Instant::now(), ms: 0 };
            bench.frames(3);
            bench
        }

        fn frames(&mut self, count: u32) {
            for _ in 0..count {
                self.ms += 16;
                self.ctx.input.time = Some(self.start + Duration::from_millis(self.ms));
                let _ = self.ctx.frame(&mut self.target, &mut self.app);
            }
        }

        fn key(&mut self, key: Key) {
            self.ctx.input.keys.push(key);
            self.frames(2);
        }

        fn node(&self, role: Role, label: &str) -> Node {
            let nodes = self.ctx.accessibility().nodes;
            let found = nodes.into_iter().find(|(_, n)| n.role() == role && n.label() == Some(label));
            found.unwrap_or_else(|| panic!("no {role:?} named {label}")).1
        }

        fn has(&self, role: Role, label: &str) -> bool {
            self.ctx.accessibility().nodes.iter().any(|(_, n)| n.role() == role && n.label() == Some(label))
        }

        fn click(&mut self, role: Role, label: &str) {
            let r = rect_of(&self.node(role, label));
            self.ctx.input.pointer = Some((r.x + r.w / 2.0, r.y + r.h / 2.0));
            self.frames(1);
            (self.ctx.input.pressed, self.ctx.input.down) = (true, true);
            self.frames(1);
            (self.ctx.input.released, self.ctx.input.down) = (true, false);
            self.frames(1);
            self.ctx.input.pointer = None;
            self.frames(2);
        }

        fn click_at(&mut self, x: f32, y: f32) {
            self.press_and_release((x, y), (x, y));
        }

        /// Presses and lets go at `(x, y)` in one frame, as a tap does.
        fn tap_at(&mut self, x: f32, y: f32) {
            self.ctx.input.pointer = Some((x, y));
            self.frames(1);
            (self.ctx.input.pressed, self.ctx.input.released, self.ctx.input.down) = (true, true, false);
            self.frames(1);
            self.ctx.input.pointer = None;
            self.frames(2);
        }

        /// Presses at `from`, moves the pointer to `to` with the button held, and lets go there.
        fn press_and_release(&mut self, from: (f32, f32), to: (f32, f32)) {
            self.ctx.input.pointer = Some(from);
            self.frames(1);
            (self.ctx.input.pressed, self.ctx.input.down) = (true, true);
            self.frames(1);
            self.ctx.input.pointer = Some(to);
            self.frames(1);
            (self.ctx.input.released, self.ctx.input.down) = (true, false);
            self.frames(1);
            self.ctx.input.pointer = None;
            self.frames(2);
        }

        fn tab_to(&mut self, role: Role, label: &str) {
            for _ in 0..24 {
                let tree = self.ctx.accessibility();
                if tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.role() == role && n.label() == Some(label)) {
                    return;
                }
                self.key(Key::Tab);
            }
            panic!("Tab never reached {role:?} {label}");
        }
    }

    #[test]
    fn a_long_restart_badge_wraps_above_its_button() {
        const BADGE: &str = "Anwendungsneustart erforderlich";
        const WIDTH: f32 = 240.0;
        struct Restart(SegalTheme);
        impl App for Restart {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(WIDTH).children(|ui| {
                    crate::restart_offer(ui, &self.0, BADGE, "Neustart", None);
                });
            }
        }

        let theme = SegalTheme::lilac().with_ui_scaling(200);
        let bench = Bench::new(theme, Restart(theme));
        let badge = rect_of(&bench.node(Role::Status, BADGE));
        let button = rect_of(&bench.node(Role::Button, "Neustart"));
        assert!(badge.x + badge.w <= WIDTH, "{badge:?}");
        assert!(badge.h > 2.0 * theme.typography.readout, "{badge:?}");
        assert!(badge.y + badge.h <= button.y);
    }

    #[test]
    fn a_restart_is_offered_as_a_status_and_only_requested_by_its_button() {
        const BADGE: &str = "再起動が必要です";
        const BUTTON: &str = "再起動";
        const HINT: &str = "変更を反映します";

        struct Restart {
            theme: SegalTheme,
            disabled: bool,
            requests: usize,
        }

        impl App for Restart {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().disabled(self.disabled).children(|ui| {
                    let response = crate::restart_offer(ui, &self.theme, BADGE, BUTTON, Some(HINT));
                    if response.clicked() {
                        self.requests += 1;
                    }
                });
            }
        }

        for percent in [40, 100, 200] {
            let theme = SegalTheme::lilac().with_ui_scaling(percent).with_reduced_motion(true);
            let mut bench = Bench::new(theme, Restart { theme, disabled: false, requests: 0 });
            let badge = rect_of(&bench.node(Role::Status, BADGE));
            let button = bench.node(Role::Button, BUTTON);
            assert_eq!(button.description(), Some(HINT));
            assert_eq!(rect_of(&button).h, theme.to_cpui_theme().control_height_sm, "{percent}%");
            assert!(badge.y + badge.h <= rect_of(&button).y);
            bench.click(Role::Status, BADGE);
            assert_eq!(bench.app.requests, 0);
            bench.tab_to(Role::Button, BUTTON);
            bench.key(Key::Enter);
            assert_eq!(bench.app.requests, 1);
            bench.click(Role::Button, BUTTON);
            assert_eq!(bench.app.requests, 2);

            bench.app.disabled = true;
            bench.frames(2);
            assert!(bench.node(Role::Button, BUTTON).is_disabled());
            bench.key(Key::Tab);
            bench.key(Key::Enter);
            bench.click(Role::Button, BUTTON);
            assert_eq!(bench.app.requests, 2);
        }
    }

    fn rail_and_fold(compact: bool, reduced_motion: bool) -> Bench<RailAndFold> {
        let theme = SegalTheme::lilac().with_reduced_motion(reduced_motion);
        Bench::new(theme, RailAndFold { theme, compact, page: 1, pressed: 0, open: false, fold_returned: None })
    }

    #[test]
    fn a_sidebar_entry_is_read_by_its_name_whatever_its_row_shows() {
        let full = rail_and_fold(false, true);
        let icons = rail_and_fold(true, true);
        for bench in [&full, &icons] {
            // The name carries the short name in its bracket; the row shows less.
            let tts = bench.node(Role::Link, TTS_NAME);
            assert_eq!(tts.aria_current(), None);
            assert_eq!(bench.node(Role::Link, NAV[0]).aria_current(), Some(AriaCurrent::Page));
            // The group keeps its name with or without room for it: its two pages, and in the
            // wide rail the words of its name before them.
            let parts = if bench.app.compact { 2 } else { 3 };
            assert_eq!(bench.node(Role::Group, "会話の基本").children().len(), parts);
        }
        // The icon rail's rows are as high as the wide rail's and stand where they stand there:
        // a hairline takes the place of the group's name.
        let (wide, narrow) = (rect_of(&full.node(Role::Link, TTS_NAME)), rect_of(&icons.node(Role::Link, TTS_NAME)));
        assert_eq!((wide.y, wide.h), (narrow.y, narrow.h));
        assert_eq!(wide.w, sidebar_width(&full.app.theme) - 16.0);
        assert_eq!(narrow.w, sidebar_compact_width(&icons.app.theme) - 16.0);
        assert_eq!(sidebar_compact_width(&SegalTheme::lilac().with_ui_scaling(100)), 56.0);
        assert_eq!(sidebar_compact_width(&SegalTheme::lilac().with_ui_scaling(200)), 112.0);
        // At 40% scale the rail keeps room for its padding plus CPUI's item padding and 13 px icon.
        let low = SegalTheme::lilac().with_ui_scaling(40);
        assert!(sidebar_compact_width(&low) >= 2.0 * low.spacing.small + 29.0);
    }

    #[test]
    fn a_sidebar_action_is_a_button_pressed_by_the_pointer_and_the_keys() {
        for compact in [false, true] {
            let mut bench = rail_and_fold(compact, true);
            assert!(!bench.has(Role::Link, MORE), "it opens no page");
            bench.click(Role::Button, MORE);
            assert_eq!(bench.app.pressed, 1, "compact: {compact}");
            bench.tab_to(Role::Button, MORE);
            bench.key(Key::Enter);
            bench.key(Key::Space);
            assert_eq!(bench.app.pressed, 3, "every press counts");
            assert_eq!(bench.app.page, 1, "and the page stays");
        }
    }

    #[test]
    fn a_fold_opens_for_a_press_a_key_and_its_caller() {
        let mut bench = rail_and_fold(false, true);
        assert_eq!(bench.node(Role::Button, FOLD).is_expanded(), Some(false));
        assert!(!bench.has(Role::Button, INSIDE));
        // The bar is as wide as its container.
        let bar = rect_of(&bench.node(Role::Button, FOLD));
        assert!(bar.w > 400.0, "{bar:?}");

        bench.click(Role::Button, FOLD);
        assert!(bench.app.open);
        assert_eq!(bench.node(Role::Button, FOLD).is_expanded(), Some(true));
        assert!(bench.has(Role::Button, INSIDE));
        // What follows the fold stands under its content.
        let (inside, after) = (rect_of(&bench.node(Role::Button, INSIDE)), rect_of(&bench.node(Role::Button, CLOSE)));
        assert!(after.y >= inside.y + inside.h, "{inside:?} {after:?}");

        bench.tab_to(Role::Button, FOLD);
        bench.key(Key::Enter);
        assert!(!bench.app.open);
        assert!(!bench.has(Role::Button, INSIDE));
        bench.key(Key::Space);
        assert!(bench.app.open);

        // The caller closes and opens it too, as a search that leads inside opens it.
        bench.app.open = false;
        bench.frames(2);
        assert_eq!(bench.node(Role::Button, FOLD).is_expanded(), Some(false));
        assert!(!bench.has(Role::Button, INSIDE));
        bench.app.open = true;
        bench.frames(2);
        assert!(bench.has(Role::Button, INSIDE));
    }

    #[test]
    fn a_fold_moves_only_without_reduced_motion() {
        let settles_at_once = |reduced: bool| {
            let mut bench = rail_and_fold(false, reduced);
            bench.app.open = true;
            bench.frames(2);
            let early = rect_of(&bench.node(Role::Button, CLOSE)).y;
            bench.frames(60);
            early == rect_of(&bench.node(Role::Button, CLOSE)).y
        };
        assert!(settles_at_once(true), "under reduced motion the fold is open in the next frame");
        assert!(!settles_at_once(false), "with motion what follows it moves down over some frames");

        // While closing with motion enabled, `fold` returns `None` at once as documented.
        let mut bench = rail_and_fold(false, false);
        bench.app.open = true;
        bench.frames(60);
        assert!(bench.app.fold_returned.is_some());
        bench.app.open = false;
        bench.frames(1);
        assert!(bench.app.fold_returned.is_none(), "closed fold must return None even while shrinking");
    }

    const AUTO: &str = "自動";
    const BARE: &str = "CPUI";
    const AFTER_BARE: &str = "CPUI の次";

    /// Segal's switch, named by its row as a settings row names it, and a button after it.
    struct ScaledSwitch {
        theme: SegalTheme,
        on: bool,
        changed: u32,
        disabled: bool,
        /// Turns the switch off when it changes, as a caller does while it saves the change.
        off_while_saving: bool,
    }

    impl App for ScaledSwitch {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = self.theme;
            ui.column().fill().p(16.0).gap(12.0).children(|ui| {
                let options = SwitchOptions { disabled: self.disabled, name: Some(AUTO), ..SwitchOptions::default() };
                if scaled_switch(ui, &theme, &mut self.on, "", options).changed() {
                    self.changed += 1;
                    self.disabled |= self.off_while_saving;
                }
                ui.button(CLOSE);
            });
        }
    }

    /// CPUI's switch beside Segal's, each in a column with a button after it.
    struct BesideBare {
        theme: SegalTheme,
        values: [bool; 2],
    }

    impl App for BesideBare {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = self.theme;
            let [bare, segal] = &mut self.values;
            ui.row().fill().p(16.0).gap(24.0).children(|ui| {
                ui.column().w(200.0).gap(12.0).children(|ui| {
                    ui.switch(bare, "").aria_label(BARE);
                    ui.button(AFTER_BARE);
                });
                ui.column().w(200.0).gap(12.0).children(|ui| {
                    scaled_switch(
                        ui,
                        &theme,
                        segal,
                        "",
                        SwitchOptions { name: Some(AUTO), ..SwitchOptions::default() },
                    );
                    ui.button(CLOSE);
                });
            });
        }
    }

    fn switch_bench(percent: i64, disabled: bool) -> Bench<ScaledSwitch> {
        let theme = SegalTheme::lilac().with_ui_scaling(percent).with_reduced_motion(true);
        Bench::new(theme, ScaledSwitch { theme, on: false, changed: 0, disabled, off_while_saving: false })
    }

    #[test]
    fn switch_pixels_match_the_knob_and_track_colors_used_for_contrast() {
        use crate::rules::{SWITCH_KNOB_OFF, SWITCH_TRACK_HOVER};

        let mut bench = switch_bench(100, false);
        let theme = bench.app.theme.to_cpui_theme();
        let drawn = switch_scale(&bench.app.theme);
        let rect = rect_of(&bench.node(Role::Switch, AUTO));
        let y = rect.y + rect.h / 2.0;
        let left = rect.x + SWITCH_TRACK.1 * drawn / 2.0;
        let right = rect.x + (SWITCH_TRACK.0 - SWITCH_TRACK.1 / 2.0) * drawn;
        let hovered_off = theme.border_strong.mix(theme.muted_foreground, SWITCH_TRACK_HOVER);
        for (on, hover, expected) in [
            (false, false, [SWITCH_KNOB_OFF, theme.border_strong]),
            (false, true, [SWITCH_KNOB_OFF, hovered_off]),
            (true, false, [theme.accent, theme.accent_foreground]),
            (true, true, [theme.accent_hover, theme.accent_foreground]),
        ] {
            bench.app.on = on;
            bench.ctx.input.pointer = hover.then_some((left, y));
            bench.frames(3);
            let shot = bench.target.snapshot();
            let pixels = [left, right].map(|x| shot.pixels[y as usize * shot.width as usize + x as usize] & 0xffffff);
            assert_eq!(pixels, expected.map(rgb), "on={on}, hover={hover}");
        }
    }

    #[test]
    fn a_switch_takes_a_press_anywhere_on_the_track_it_would_have_at_the_ui_scaling() {
        for percent in [100, 150, 200] {
            let mut bench = switch_bench(percent, false);
            let own = rect_of(&bench.node(Role::Switch, AUTO));
            let factor = percent as f32 / 100.0;
            let (width, height) = ((36.0 * factor).max(44.0), 28.0 * factor);
            // The box the track would fill at this scaling and a little over and under it, from
            // the switch's start and around its middle. Its far corner is outside what is drawn.
            let top = own.y + own.h / 2.0 - height / 2.0;
            let corner = (own.x + width - 1.0, top + height - 1.0);
            assert!(corner.0 > own.x + own.w || corner.1 > own.y + own.h, "{percent}%: {own:?}");
            bench.click_at(corner.0, corner.1);
            assert!(bench.app.on, "{percent}%: a press in the box turns the switch on");
            assert_eq!(bench.app.changed, 1, "{percent}%: and says it changed once");
            // The keyboard is on the switch, as after a press on it.
            let tree = bench.ctx.accessibility();
            let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).map(|(_, n)| (n.role(), n.label()));
            assert_eq!(focused, Some((Role::Switch, Some(AUTO))), "{percent}%");
            // Past the box and the switch, nothing.
            bench.click_at(own.x + own.w.max(width) + 2.0, own.y + own.h / 2.0);
            assert_eq!((bench.app.on, bench.app.changed), (true, 1), "{percent}%: a press past the box");
            // The switch itself still takes its press, once.
            bench.click(Role::Switch, AUTO);
            assert_eq!((bench.app.on, bench.app.changed), (false, 2), "{percent}%: a press on the switch");
            bench.tab_to(Role::Button, CLOSE);
        }
    }

    #[test]
    fn a_press_and_its_release_anywhere_in_the_box_toggle_the_switch_once() {
        let mut bench = switch_bench(200, false);
        let own = rect_of(&bench.node(Role::Switch, AUTO));
        let on_track = (own.x + own.w / 2.0, own.y + own.h / 2.0);
        // In the box the track would fill at 200%, past what CPUI's switch takes.
        let beside = (own.x + 72.0 - 1.0, own.y + own.h / 2.0);
        assert!(beside.0 > own.x + own.w, "{own:?}");
        let past = (own.x + 72.0 + 4.0, own.y + own.h / 2.0);
        // Across the track's edge, either way: one press of the box.
        bench.press_and_release(beside, on_track);
        assert_eq!((bench.app.on, bench.app.changed), (true, 1), "pressed beside, let go on the track");
        bench.press_and_release(on_track, beside);
        assert_eq!((bench.app.on, bench.app.changed), (false, 2), "pressed on the track, let go beside");
        // Let go outside the box: no press, as for CPUI's own switch.
        bench.press_and_release(on_track, past);
        bench.press_and_release(beside, past);
        assert_eq!((bench.app.on, bench.app.changed), (false, 2), "let go outside the box");
        // Pressed outside the box: nothing, wherever it is let go.
        bench.press_and_release(past, on_track);
        bench.press_and_release(past, beside);
        assert_eq!((bench.app.on, bench.app.changed), (false, 2), "pressed outside the box");
    }

    #[test]
    fn a_tap_beside_the_track_leaves_the_keyboard_on_the_switch() {
        let mut bench = switch_bench(200, false);
        let own = rect_of(&bench.node(Role::Switch, AUTO));
        let beside = (own.x + 72.0 - 1.0, own.y + own.h / 2.0);
        assert!(beside.0 > own.x + own.w, "{own:?}");
        // A press and its release in one frame, as a tap or a quick click gives.
        bench.tap_at(beside.0, beside.1);
        assert_eq!((bench.app.on, bench.app.changed), (true, 1), "the tap toggles the switch once");
        let tree = bench.ctx.accessibility();
        let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).map(|(_, n)| (n.role(), n.label()));
        assert_eq!(focused, Some((Role::Switch, Some(AUTO))), "and the keyboard stays on the switch");
        // The next press elsewhere is not followed by the switch taking the keyboard back.
        bench.click(Role::Button, CLOSE);
        let tree = bench.ctx.accessibility();
        let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).map(|(_, n)| (n.role(), n.label()));
        assert_eq!(focused, Some((Role::Button, Some(CLOSE))));
    }

    #[test]
    fn consecutive_touches_in_the_padding_each_toggle_once_in_the_same_frame() {
        let mut bench = switch_bench(200, false);
        let own = rect_of(&bench.node(Role::Switch, AUTO));
        bench.ctx.input.pointer = Some((own.x + 71.0, own.y + own.h / 2.0));
        for changed in 1..=2 {
            bench.ctx.input.touch = true;
            bench.ctx.input.pressed = true;
            bench.ctx.input.released = true;
            bench.frames(1);
            assert_eq!((bench.app.on, bench.app.changed), (changed == 1, changed));
        }
    }

    #[test]
    fn a_tapped_switch_turned_off_while_it_saves_keeps_the_keyboard_as_a_tap_on_its_track_does() {
        type Focused = Option<(Role, Option<String>)>;
        type Meanwhile = dyn Fn(&mut Bench<ScaledSwitch>);
        let focused = |bench: &Bench<ScaledSwitch>| -> Focused {
            let tree = bench.ctx.accessibility();
            tree.nodes.iter().find(|(id, _)| *id == tree.focus).map(|(_, n)| (n.role(), n.label().map(str::to_owned)))
        };
        // Where the keyboard is once the switch is on again, after a tap on its track or beside
        // it, a change saved with the switch off, and `meanwhile` while it is off.
        let after_saving = |on_track: bool, meanwhile: &Meanwhile| -> Focused {
            let mut bench = switch_bench(200, false);
            bench.app.off_while_saving = true;
            let own = rect_of(&bench.node(Role::Switch, AUTO));
            let x = if on_track { own.x + own.w / 2.0 } else { own.x + 72.0 - 1.0 };
            bench.tap_at(x, own.y + own.h / 2.0);
            assert_eq!((bench.app.on, bench.app.changed), (true, 1), "on its track: {on_track}");
            assert!(bench.node(Role::Switch, AUTO).is_disabled());
            meanwhile(&mut bench);
            bench.frames(3);
            bench.app.disabled = false;
            bench.frames(2);
            focused(&bench)
        };
        let switch = Some((Role::Switch, Some(AUTO.to_owned())));
        let close = Some((Role::Button, Some(CLOSE.to_owned())));
        let cases: [(&str, &Meanwhile, Option<&Focused>); 5] = [
            ("nothing", &|_| {}, Some(&switch)),
            ("a press elsewhere", &|bench| bench.click(Role::Button, CLOSE), Some(&close)),
            ("Tab", &|bench| bench.key(Key::Tab), None),
            (
                "typed text",
                &|bench| {
                    bench.ctx.input.text.push('a');
                    bench.frames(2);
                },
                Some(&switch),
            ),
            (
                "assistive technology",
                &|bench| {
                    let tree = bench.ctx.accessibility();
                    let found = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(CLOSE));
                    let request = ActionRequest {
                        action: Action::Focus,
                        target_tree: TreeId::ROOT,
                        target_node: found.expect("close button").0,
                        data: None,
                    };
                    assert!(bench.ctx.accessibility_action(request));
                    bench.frames(2);
                },
                Some(&close),
            ),
        ];
        for (what, meanwhile, expected) in cases {
            let beside = after_saving(false, meanwhile);
            assert_eq!(beside, after_saving(true, meanwhile), "a tap beside the track and on it, then {what}");
            if let Some(expected) = expected {
                assert_eq!(&beside, expected, "after {what}");
            }
        }
        // Tab moves the keyboard on from the switch while it is off, and it stays there.
        assert_ne!(after_saving(false, &|bench| bench.key(Key::Tab)), switch, "after Tab");
    }

    #[test]
    fn a_disabled_switch_takes_no_press_on_its_box() {
        let mut bench = switch_bench(200, true);
        let own = rect_of(&bench.node(Role::Switch, AUTO));
        assert!(bench.node(Role::Switch, AUTO).is_disabled());
        bench.click_at(own.x + 70.0, own.y + own.h / 2.0);
        bench.click(Role::Switch, AUTO);
        assert_eq!((bench.app.on, bench.app.changed), (false, 0));
    }

    /// How much smaller than CPUI's own a switch is drawn at each UI scaling.
    const DRAWN: [(i64, f32); 6] = [(40, 0.8), (75, 0.8), (100, 0.8), (110, 0.88), (125, 1.0), (200, 1.0)];

    #[test]
    fn up_to_100_percent_the_switch_takes_the_room_of_cpuis_own() {
        for (percent, drawn) in DRAWN.into_iter().filter(|(percent, _)| *percent <= 100) {
            let theme = SegalTheme::lilac().with_ui_scaling(percent).with_reduced_motion(true);
            let bench = Bench::new(theme, BesideBare { theme, values: [false; 2] });
            let (bare, segal) = (rect_of(&bench.node(Role::Switch, BARE)), rect_of(&bench.node(Role::Switch, AUTO)));
            let (after_bare, after) =
                (rect_of(&bench.node(Role::Button, AFTER_BARE)), rect_of(&bench.node(Role::Button, CLOSE)));
            assert!(
                (segal.w - bare.w * drawn).abs() < 0.01 && segal.h <= bare.h,
                "{percent}%: {segal:?} beside {bare:?}"
            );
            assert!(
                (segal.y + segal.h / 2.0 - bare.y - bare.h / 2.0).abs() < 0.01,
                "{percent}%: {segal:?} beside {bare:?}"
            );
            assert_eq!(after.y, after_bare.y, "{percent}%: what follows it");
        }
    }

    #[test]
    fn the_words_of_a_switch_keep_their_size() {
        struct Words(SegalTheme, [bool; 2]);
        impl App for Words {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let Self(theme, [bare, segal]) = self;
                ui.column().p(16.0).gap(12.0).items_start().children(|ui| {
                    ui.switch(bare, "Choose by itself").aria_label(BARE);
                    scaled_switch(
                        ui,
                        theme,
                        segal,
                        "Choose by itself",
                        SwitchOptions { name: Some(AUTO), ..SwitchOptions::default() },
                    );
                });
            }
        }
        for (percent, drawn) in DRAWN {
            let theme = SegalTheme::lilac().with_ui_scaling(percent).with_reduced_motion(true);
            let mut bench = Bench::new(theme, Words(theme, [false; 2]));
            let (bare, segal) = (rect_of(&bench.node(Role::Switch, BARE)), rect_of(&bench.node(Role::Switch, AUTO)));
            // Only the track and the room after it are smaller. The text may be a pixel wider.
            let (words, own) = (bare.w - 44.0, segal.w - 44.0 * drawn);
            assert!(words > 40.0 && (own - words).abs() <= 1.0, "{percent}%: {own} for {words}");
            bench.click_at(segal.x + segal.w - 4.0, segal.y + segal.h / 2.0);
            assert_eq!(bench.app.1, [false, true], "{percent}%: a press on the words");
        }
    }

    #[test]
    fn at_a_rows_end_the_switch_ends_where_cpuis_does_and_is_no_harder_to_press() {
        /// CPUI's switch and Segal's, each at the end of a row after its name.
        struct AtRowEnd(SegalTheme, [bool; 2]);
        impl App for AtRowEnd {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let Self(theme, [bare, segal]) = self;
                ui.column().w(320.0).p(16.0).gap(40.0).children(|ui| {
                    ui.row().w_fill().items_center().children(|ui| {
                        ui.text(AFTER_BARE).w_fill();
                        ui.switch(bare, "").aria_label(BARE);
                    });
                    ui.row().w_fill().items_center().children(|ui| {
                        ui.text(CLOSE).w_fill();
                        scaled_switch(
                            ui,
                            theme,
                            segal,
                            "",
                            SwitchOptions { name: Some(AUTO), at_row_end: true, ..SwitchOptions::default() },
                        );
                    });
                });
            }
        }
        for (percent, drawn) in DRAWN {
            let theme = SegalTheme::lilac().with_ui_scaling(percent).with_reduced_motion(true);
            let mut bench = Bench::new(theme, AtRowEnd(theme, [false; 2]));
            let (bare, own) = (rect_of(&bench.node(Role::Switch, BARE)), rect_of(&bench.node(Role::Switch, AUTO)));
            // The track and the room after it, at the size they are drawn.
            assert!((own.w - 44.0 * drawn).abs() < 0.01, "{percent}%: {own:?}");
            // Both end their track at the same place.
            let track_end = if cfg!(feature = "cpui-05") { 40.0 } else { 36.0 };
            let end = |r: Rect| r.x + r.w * track_end / 44.0;
            assert!((end(own) - end(bare)).abs() < 0.01, "{percent}%: {own:?} under {bare:?}");
            // At its middle, and just inside each side of its target.
            let (right, middle, factor) = (end(own), own.y + own.h / 2.0, percent as f32 / 100.0);
            let (left, reach) = (bare.x + bare.w - (36.0 * factor).max(44.0), 14.0 * factor.max(1.0));
            assert!(left <= bare.x && reach > bare.h / 2.0, "{percent}%: {own:?} under {bare:?}");
            let mut on = false;
            for (x, y) in [
                (right - 5.0, middle),
                (left + 1.0, middle),
                (right - 10.0, middle - reach + 1.0),
                (right - 10.0, middle + reach - 1.0),
            ] {
                bench.click_at(x, y);
                on = !on;
                assert_eq!(bench.app.1, [false, on], "{percent}%: a press at {x}, {y} with the switch at {own:?}");
            }
            for (x, y) in [(right - 10.0, middle - reach - 2.0), (left - 2.0, middle)] {
                bench.click_at(x, y);
                assert_eq!(bench.app.1, [false, on], "{percent}%: a press past the target at {x}, {y}");
            }
            bench.key(Key::Space);
            assert_eq!(bench.app.1[1], on, "{percent}%: that press took the keyboard away");
        }
    }

    const STOP: &str = "停止";

    /// A stop that has nothing to stop, then a button after it.
    struct IdleStop {
        theme: SegalTheme,
        idle: bool,
        pressed: u32,
    }

    impl App for IdleStop {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = self.theme;
            ui.column().fill().p(16.0).gap(12.0).bg(theme.palette.surface).children(|ui| {
                let stop = DangerButton { idle: self.idle, ..DangerButton::default() };
                if danger_button(ui, &theme, STOP, stop).clicked() {
                    self.pressed += 1;
                }
                ui.button(CLOSE);
            });
        }
    }

    #[test]
    fn an_idle_danger_button_is_its_look_at_half_strength() {
        for preset in ALL_PRESETS.iter().filter(|preset| preset.id != CUSTOM_PRESET) {
            let segal = SegalTheme::from_colors(preset.colors);
            let base = segal.to_cpui_theme();
            let (danger, idle) = (danger_theme(&base, &segal), idle_danger_theme(&base, &segal));
            let half = base.disabled_opacity;
            // The words, the edge and the fill are the danger button's at half strength, as
            // CPUI draws a disabled button.
            for (what, full, at_half) in [
                ("words", danger.foreground, idle.foreground),
                ("edge", danger.border_strong, idle.border_strong),
                ("fill", danger.surface, idle.surface),
            ] {
                assert_eq!(at_half, full.alpha(full.a * half), "{}: {what}", preset.id);
            }
            // Under the pointer nothing changes, and the focus ring keeps its strength.
            assert_eq!(idle.muted, idle.surface, "{}", preset.id);
            assert_eq!(idle.ring, base.ring, "{}", preset.id);
        }
    }

    #[test]
    fn an_idle_danger_button_keeps_the_keyboard_and_its_press() {
        let theme = SegalTheme::lilac().with_reduced_motion(true);
        let mut bench = Bench::new(theme, IdleStop { theme, idle: true, pressed: 0 });
        // Unlike a disabled button it stays in the Tab order and is not read as disabled: what
        // a press does is the caller's.
        assert!(!bench.node(Role::Button, STOP).is_disabled());
        bench.tab_to(Role::Button, STOP);
        bench.key(Key::Enter);
        bench.click(Role::Button, STOP);
        assert_eq!(bench.app.pressed, 2);
        bench.tab_to(Role::Button, CLOSE);
    }

    struct Sample<T>(T, fn(&mut Ui<'_>, &SegalTheme, &mut T));
    impl<T: 'static> App for Sample<T> {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            (self.1)(ui, &SegalTheme::default(), &mut self.0);
        }
    }
    #[test]
    fn toggle_keeps_its_value_and_icon_name() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(false, |ui, t, v| {
                toggle(
                    ui,
                    t,
                    "Details",
                    v,
                    ToggleOptions { icon: Some(IconName::Search), icon_only: true, ghost: true, ..Default::default() },
                );
            }),
        );
        b.click(Role::Button, "Details");
        assert!(b.app.0);
        b.tab_to(Role::Button, "Details");
        b.key(Key::Space);
        assert!(!b.app.0);
    }
    #[test]
    fn select_skips_unavailable_values_and_cancels() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(0, |ui, t, v| {
                select(ui, t, "Output", v, &[(0, "A"), (1, "B"), (2, "C")], &[1]);
            }),
        );
        b.tab_to(Role::ComboBox, "Output");
        b.key(Key::Down);
        assert_eq!(b.app.0, 2);
        b.key(Key::Enter);
        assert_eq!(b.node(Role::ComboBox, "Output").is_expanded(), Some(true));
        b.key(Key::Escape);
        assert_eq!(b.node(Role::ComboBox, "Output").is_expanded(), Some(false));
        assert_eq!(b.app.0, 2);
    }
    #[test]
    fn segmented_moves_between_enabled_values() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(0, |ui, t, v| {
                let items =
                    [Segment::new(0, "A"), Segment { disabled: true, ..Segment::new(1, "B") }, Segment::new(2, "C")];
                segmented(ui, t, "Mode", v, &items, true);
            }),
        );
        assert!(b.node(Role::RadioButton, "B").is_disabled());
        b.tab_to(Role::RadioButton, "A");
        b.key(Key::Right);
        assert_eq!(b.app.0, 2);
        b.click(Role::RadioButton, "A");
        assert_eq!(b.app.0, 0);
    }
    #[test]
    fn field_hint_visibility_tracks_the_error_and_option() {
        for (error, show_hint_on_error, visible) in
            [(None, false, true), (Some("Missing"), false, false), (Some("Missing"), true, true)]
        {
            let b = Bench::new(
                SegalTheme::default(),
                Sample((error, show_hint_on_error), |ui, t, (error, show)| {
                    let options = FieldOptions {
                        hint: Some("Hint"),
                        error: *error,
                        show_hint_on_error: *show,
                        ..Default::default()
                    };
                    field(ui, t, "Name", options, |ui| input(ui, t, "Name", &mut String::new(), EditMode::Editable));
                }),
            );
            let tree = b.ctx.accessibility();
            assert_eq!(tree.nodes.iter().any(|(_, n)| n.value() == Some("Hint")), visible);
            assert_eq!(tree.nodes.iter().any(|(_, n)| n.value() == Some("Missing")), error.is_some());
            assert_eq!(b.node(Role::TextInput, "Name").description(), error.or(Some("Hint")));
        }
    }

    #[test]
    fn field_links_validation_and_preserves_edit_modes() {
        let b = Bench::new(
            SegalTheme::default(),
            Sample(String::new(), |ui, t, v| {
                field(
                    ui,
                    t,
                    "Name",
                    FieldOptions { required: true, hint: Some("Hint"), error: Some("Missing"), ..Default::default() },
                    |ui| input(ui, t, "Name", v, EditMode::ReadOnly),
                );
                field(ui, t, "Path", FieldOptions { hint: Some("Managed"), ..Default::default() }, |ui| {
                    input(ui, t, "Path", v, EditMode::Disabled)
                });
            }),
        );
        let name = b.node(Role::TextInput, "Name");
        assert!(name.is_required() && name.is_read_only());
        assert!(name.invalid().is_some());
        assert_eq!(name.description(), Some("Missing"));
        let path = b.node(Role::TextInput, "Path");
        assert!(path.is_disabled());
        assert_eq!(path.description(), Some("Managed"));
    }
    #[test]
    fn empty_defaults_to_the_search_layout() {
        let render = |kind| {
            let b = Bench::new(
                SegalTheme::default(),
                Sample(kind, |ui, t, kind| {
                    if let Some(kind) = *kind {
                        empty(ui, t, kind, "No results", "Try again", |ui| ui.button("Clear").outline().response());
                    } else {
                        crate::empty_search(ui, t, "No results", "Try again", "Clear");
                    }
                }),
            );
            b.target.snapshot().pixels.clone()
        };
        let search = render(None);
        assert!(search == render(Some(EmptyKind::default())));
        assert!(search != render(Some(EmptyKind::Unconfigured { icon: IconName::Settings, compact: false })));
    }

    #[test]
    fn empty_offers_a_keyboard_action_in_both_layouts() {
        for compact in [true, false] {
            let mut b = Bench::new(
                SegalTheme::default(),
                Sample((compact, 0), |ui, t, v| {
                    if empty(
                        ui,
                        t,
                        EmptyKind::Unconfigured { icon: IconName::Settings, compact: v.0 },
                        "No output",
                        "Add a device",
                        |ui| ui.button("Add").outline().clicked(),
                    ) {
                        v.1 += 1;
                    }
                }),
            );
            assert!(b.has(Role::Heading, "No output"));
            b.tab_to(Role::Button, "Add");
            b.key(Key::Enter);
            assert_eq!(b.app.0.1, 1);
        }
    }
    #[test]
    fn popover_fits_content_unless_the_caller_sets_a_width() {
        let measure = |width: Option<f32>| {
            let mut b = Bench::new(
                SegalTheme::default().with_reduced_motion(true),
                Sample(width, |ui, t, width| {
                    let trigger = ui.button("Open").response();
                    popover(ui, t, &trigger, *width, |ui| {
                        ui.button("Apply");
                    });
                }),
            );
            b.click(Role::Button, "Open");
            let tree = b.ctx.accessibility();
            let panel = tree.nodes.iter().find(|(_, n)| n.role() == Role::Group).unwrap();
            rect_of(&panel.1).w
        };
        let auto = measure(None);
        assert!(auto > 0. && auto < 220.);
        assert_eq!(measure(Some(220.)), 220.);
    }

    #[test]
    fn popover_restores_focus_on_escape_and_dismisses_outside() {
        let mut b = Bench::new(
            SegalTheme::default().with_reduced_motion(true),
            Sample(false, |ui, t, open| {
                let trigger = ui.button("Filters").response();
                *open = popover(ui, t, &trigger, 220., |ui| {
                    assert_eq!(ui.theme().tooltip, t.palette.secondary_hover);
                    let apply = ui.button("Apply").response();
                    focus_when_shown(ui, &apply);
                })
                .is_some();
            }),
        );
        b.tab_to(Role::Button, "Filters");
        b.key(Key::Enter);
        assert!(b.app.0);
        b.key(Key::Escape);
        assert!(!b.app.0);
        let tree = b.ctx.accessibility();
        assert!(tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.label() == Some("Filters")));
        b.key(Key::Enter);
        assert!(b.app.0);
        b.click_at(680., 380.);
        assert!(!b.app.0);
    }
    #[test]
    fn vertical_separator_fills_only_the_settings_row() {
        let theme = SegalTheme::default();
        for height in [26, 30] {
            let b = Bench::new(
                theme,
                Sample(height, |ui, t, h| {
                    ui.column().fill().bg(t.palette.canvas).children(|ui| {
                        ui.row().h(*h as f32).pl(8.).children(|ui| vertical_separator(ui, t));
                    });
                }),
            );
            let shot = b.target.snapshot();
            for y in 0..=height {
                for x in 7..=9 {
                    let color = if x == 8 && y < height { theme.palette.border } else { theme.palette.canvas };
                    assert!(close(shot.pixels[y * shot.width as usize + x], rgb(color), 2), "at {x},{y}");
                }
            }
        }
    }
    #[test]
    fn badge_only_requests_removal_when_its_named_button_is_activated() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample((false, 0., 0.), |ui, t, (removed, passive, removable)| {
                ui.with_theme(t.to_settings_cpui_theme(), |ui| {
                    let (_, tag) = ui.row().children_with_response(|ui| {
                        assert!(!crate::badge(ui, t, "12", crate::BadgeStyle::Brand, None));
                    });
                    *passive = tag.rect().h;
                    if !*removed {
                        let (clicked, tag) = ui.row().children_with_response(|ui| {
                            crate::badge(ui, t, "Rust", crate::BadgeStyle::Outline, Some("Remove Rust"))
                        });
                        *removed = clicked;
                        *removable = tag.rect().h;
                    }
                });
            }),
        );
        assert_eq!(rect_of(&b.node(Role::Button, "Remove Rust")).h, 26.);
        assert_eq!(b.app.0, (false, 21., 26.));
        b.click(Role::Button, "Remove Rust");
        assert!(b.app.0.0);
        assert!(!b.has(Role::Button, "Remove Rust"));
    }
    #[test]
    fn context_menu_opens_on_secondary_click_and_runs_a_command() {
        let mut b = Bench::new(
            SegalTheme::default().with_reduced_motion(true),
            Sample(false, |ui, t, chosen| {
                ui.with_theme(t.to_settings_cpui_theme(), |ui| {
                    let target = ui.button("Report").response();
                    context_menu(ui, t, &target, |ui| {
                        if menu_item(ui, t, "Copy", Default::default()).clicked() {
                            *chosen = true;
                        }
                    });
                });
            }),
        );
        b.click(Role::Button, "Report");
        assert!(!b.has(Role::MenuItem, "Copy"));
        let r = rect_of(&b.node(Role::Button, "Report"));
        assert_eq!(r.h, 30.);
        b.ctx.input.pointer = Some((r.x + 5., r.y + 5.));
        b.ctx.input.secondary = true;
        b.frames(3);
        assert_eq!(rect_of(&b.node(Role::MenuItem, "Copy")).h, 26.);
        b.click(Role::MenuItem, "Copy");
        assert!(b.app.0);
        assert!(!b.has(Role::MenuItem, "Copy"));
    }
    #[test]
    fn dropdown_menu_explains_disabled_items_and_activates_commands() {
        let mut b = Bench::new(
            SegalTheme::default().with_reduced_motion(true),
            Sample(false, |ui, t, chosen| {
                let trigger = ui.button("Options").response();
                dropdown_menu(ui, t, &trigger, |ui| {
                    menu_heading(ui, t, "Actions", &["Ctrl", "K"]);
                    let delete = menu_item(
                        ui,
                        t,
                        "Delete",
                        MenuItemOptions { destructive: true, disabled_reason: Some("Locked"), ..Default::default() },
                    );
                    assert!(!delete.clicked());
                    menu_separator(ui, t);
                    if menu_item(
                        ui,
                        t,
                        "Copy",
                        MenuItemOptions { shortcut: Some(cpui::Shortcut::command('c')), ..Default::default() },
                    )
                    .clicked()
                    {
                        *chosen = true;
                    }
                });
            }),
        );
        b.click(Role::Button, "Options");
        let delete = b.node(Role::MenuItem, "Delete");
        assert!(delete.is_disabled());
        assert_eq!(delete.description(), Some("Locked"));
        let row = rect_of(&delete);
        assert_eq!(row.h, rect_of(&b.node(Role::MenuItem, "Copy")).h);
        let visible = |b: &Bench<Sample<bool>>| {
            b.ctx.accessibility().nodes.iter().any(|(_, node)| node.value() == Some("Locked"))
        };
        assert!(!visible(&b));
        b.ctx.input.pointer = Some((row.x + row.w / 2., row.y + row.h / 2.));
        b.frames(12);
        assert!(visible(&b));
        assert!(b.ctx.accessibility().nodes.iter().any(|(_, n)| n.role() == Role::Tooltip));
        b.ctx.input.pointer = None;
        b.frames(3);
        assert!(!visible(&b));
        b.click(Role::MenuItem, "Delete");
        assert!(b.has(Role::MenuItem, "Copy"));
        b.key(Key::Down);
        b.key(Key::Enter);
        assert!(b.app.0);
        assert!(!b.has(Role::MenuItem, "Copy"));
    }
    #[test]
    fn sheet_dims_the_workspace_and_restores_focus_on_both_edges() {
        for edge in [SheetEdge::Left, SheetEdge::Right] {
            let theme = SegalTheme::default().with_reduced_motion(true);
            let mut b = Bench::new(
                theme,
                Sample(edge, |ui, t, edge| {
                    ui.column().fill().bg(t.palette.canvas).children(|ui| {
                        if ui.button("Review").clicked() {
                            ui.open_dialog("review");
                        }
                        sheet(ui, t, "review", "Terms", *edge, 260., |ui| {
                            let close = ui.button("Close").response();
                            focus_when_shown(ui, &close);
                        });
                    });
                }),
            );
            b.tab_to(Role::Button, "Review");
            b.key(Key::Enter);
            let panel = rect_of(&b.node(Role::Dialog, "Terms"));
            assert_eq!(panel.x < 350., edge == SheetEdge::Left);
            let x = if edge == SheetEdge::Left { 680 } else { 20 };
            let p = theme.palette;
            assert!(close(b.target.snapshot().pixels[350 * 700 + x], rgb(on(p.canvas, p.scrim)), 2));
            b.key(Key::Escape);
            assert!(!b.has(Role::Dialog, "Terms"));
            let tree = b.ctx.accessibility();
            assert!(tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.label() == Some("Review")));
            b.key(Key::Enter);
            assert!(b.has(Role::Dialog, "Terms"));
            b.click_at(x as f32, 350.);
            assert!(!b.has(Role::Dialog, "Terms"));
        }
    }
    #[test]
    fn slider_steps_and_stops_at_the_bounds() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(0.5, |ui, t, v| {
                slider(ui, t, "Gain", v, 0.25..=1., Some(0.25), false);
                slider(ui, t, "Locked", v, 0.25..=1., None, true);
            }),
        );
        let gain = b.node(Role::Slider, "Gain");
        assert_eq!(gain.numeric_value(), Some(0.5));
        assert_eq!(gain.min_numeric_value(), Some(0.25));
        assert_eq!(gain.max_numeric_value(), Some(1.));
        assert_eq!(gain.numeric_value_step(), Some(0.25));
        let locked = b.node(Role::Slider, "Locked");
        assert!(locked.is_disabled());
        assert_eq!(locked.numeric_value_step(), None);
        b.key(Key::Tab);
        for (key, expected) in [
            (Key::Right, 0.75),
            (Key::Home, 0.25),
            (Key::Left, 0.25),
            (Key::Right, 0.5),
            (Key::End, 1.),
            (Key::Right, 1.),
            (Key::Left, 0.75),
        ] {
            b.key(key);
            assert_eq!(b.app.0, expected);
            assert_eq!(b.node(Role::Slider, "Gain").numeric_value(), Some(expected));
        }
        for preset in ALL_PRESETS {
            let p = SegalTheme::from_colors(preset.colors).palette;
            assert!(contrast_ratio(p.text, p.track) >= 4.5);
        }
    }

    #[test]
    fn radio_arrows_skip_disabled_choices_in_both_layouts() {
        for layout in [RadioLayout::Horizontal, RadioLayout::Vertical] {
            let mut b = Bench::new(
                SegalTheme::default(),
                Sample((layout, 1, 0), |ui, t, (layout, v, changes)| {
                    let items = [(1, "A", false), (2, "B", true), (3, "C", false), (4, "D", false)];
                    if radio_group(ui, t, "Mode", v, &items, *layout) {
                        *changes += 1;
                    }
                }),
            );
            assert!(b.has(Role::RadioGroup, "Mode"));
            assert!(b.node(Role::RadioButton, "B").is_disabled());
            let bounds = ["A", "B", "C", "D"].map(|label| b.node(Role::RadioButton, label).bounds().unwrap());
            for [a, b] in bounds.array_windows() {
                match layout {
                    RadioLayout::Horizontal => assert!(a.x1 <= b.x0 && a.y0 == b.y0),
                    RadioLayout::Vertical => assert!(a.y1 <= b.y0 && a.x0 == b.x0),
                }
            }
            b.key(Key::Tab);
            assert_eq!(b.app.0.2, 0);
            b.key(if layout == RadioLayout::Horizontal { Key::Right } else { Key::Down });
            assert_eq!(b.app.0.1, 3);
            assert_eq!(b.app.0.2, 1);
            b.key(if layout == RadioLayout::Horizontal { Key::Left } else { Key::Up });
            assert_eq!(b.app.0.1, 1);
            assert_eq!(b.app.0.2, 2);
        }
    }

    #[test]
    fn disabled_choices_keep_readable_labels() {
        for preset in ALL_PRESETS {
            let theme = SegalTheme::from_colors(preset.colors);
            let t = choice_theme(theme.to_cpui_theme(), &theme);
            for bg in [theme.palette.canvas, theme.palette.surface] {
                assert!(contrast_ratio(crate::tint_over(t.foreground.alpha(t.disabled_opacity), bg), bg) >= 4.5);
            }
        }
    }
    #[test]
    fn mixed_checkbox_selects_all_and_items_remain_independent() {
        use cpui::accesskit::Toggled;

        let mut b = Bench::new(
            SegalTheme::default(),
            Sample([true, false], |ui, t, items| {
                let mut all = items[0] && items[1];
                if checkbox(ui, t, "All", &mut all, items[0] != items[1], false).changed() {
                    items.fill(all);
                }
                checkbox(ui, t, "First", &mut items[0], false, false);
                checkbox(ui, t, "Last", &mut items[1], false, true);
            }),
        );
        assert_eq!(b.node(Role::CheckBox, "All").toggled(), Some(Toggled::Mixed));
        b.click(Role::CheckBox, "All");
        assert_eq!(b.app.0, [true, true]);
        assert_eq!(b.node(Role::CheckBox, "All").toggled(), Some(Toggled::True));
        let last = b.node(Role::CheckBox, "Last");
        assert!(last.is_disabled());
        assert_eq!(last.toggled(), Some(Toggled::True));
        b.click(Role::CheckBox, "First");
        b.click(Role::CheckBox, "Last");
        assert_eq!(b.app.0, [false, true]);
        assert_eq!(b.node(Role::CheckBox, "All").toggled(), Some(Toggled::Mixed));
        b.click(Role::CheckBox, "All");
        b.click(Role::CheckBox, "All");
        assert_eq!(b.app.0, [false, false]);
        assert_eq!(b.node(Role::CheckBox, "All").toggled(), Some(Toggled::False));
        assert_eq!(b.node(Role::CheckBox, "Last").toggled(), Some(Toggled::False));
    }

    #[test]
    fn empty_keycaps_leave_no_extra_gap() {
        let b = Bench::new(
            SegalTheme::default(),
            Sample((), |ui, t, _| {
                ui.column().gap(12.).children(|ui| {
                    ui.button("Before");
                    kbd(ui, t, &[]);
                    ui.button("After");
                });
            }),
        );
        let before = rect_of(&b.node(Role::Button, "Before"));
        let after = rect_of(&b.node(Role::Button, "After"));
        assert_eq!(after.y - (before.y + before.h), 12.);
    }

    #[test]
    fn keycaps_fit_a_narrow_column_at_large_scale() {
        let theme = SegalTheme::default().with_ui_scaling(200);
        let b = Bench::new(
            theme,
            Sample(theme, |ui, _, t| {
                ui.column().w(220).children(|ui| {
                    kbd(ui, t, &["Ctrl", "Shift", "Enter"]);
                });
            }),
        );
        let tree = b.ctx.accessibility();
        let keys: Vec<_> = tree.nodes.iter().filter_map(|(_, n)| Some((n.value()?, n.bounds()?))).collect();
        assert_eq!(keys.iter().map(|k| k.0).collect::<Vec<_>>(), ["Ctrl", "Shift", "Enter"]);
        for (label, bounds) in keys {
            assert!(bounds.x0 >= 0. && bounds.x1 <= 220., "{label} {bounds:?}");
        }
    }

    #[test]
    fn keycaps_preserve_the_order_and_the_literal_plus_key() {
        let b = Bench::new(
            SegalTheme::default(),
            Sample((), |ui, t, _| {
                kbd(ui, t, &["Esc"]);
                kbd(ui, t, &["Ctrl", "+"]);
            }),
        );
        let tree = b.ctx.accessibility();
        let keys: Vec<_> = tree.nodes.iter().filter_map(|(_, n)| n.value()).collect();
        assert_eq!(keys, ["Esc", "Ctrl", "+"]);
        for preset in ALL_PRESETS {
            let p = SegalTheme::from_colors(preset.colors).palette;
            assert!(contrast_ratio(p.secondary_text, p.surface) >= 4.5);
        }
    }

    #[test]
    fn textarea_reserves_one_row_when_given_zero() {
        let b = Bench::new(
            SegalTheme::default(),
            Sample(String::new(), |ui, t, v| {
                ui.column().w(260).children(|ui| {
                    textarea(ui, t, "Zero", v, 0, EditMode::Editable);
                    textarea(ui, t, "One", v, 1, EditMode::Editable);
                    textarea(ui, t, "Two", v, 2, EditMode::Editable);
                });
            }),
        );
        let role = Role::MultilineTextInput;
        let [zero, one, two] = ["Zero", "One", "Two"].map(|label| rect_of(&b.node(role, label)).h);
        assert_eq!(zero, one);
        assert!(one > 0.0 && one < two);
    }

    #[test]
    fn editable_textarea_inserts_a_newline_on_enter() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(String::new(), |ui, t, v| {
                textarea(ui, t, "Notes", v, 3, EditMode::Editable);
            }),
        );
        b.key(Key::Tab);
        b.ctx.input.text.push_str("First");
        b.frames(2);
        b.key(Key::Enter);
        b.ctx.input.text.push_str("Second");
        b.frames(2);
        assert_eq!(b.app.0, "First\nSecond");
    }

    #[test]
    fn textarea_reserves_rows_and_protects_read_only_text() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(String::from("Hello"), |ui, t, v| {
                ui.column().w(260).children(|ui| {
                    textarea(ui, t, "Notes", v, 3, EditMode::ReadOnly);
                    textarea(ui, t, "Locked", v, 1, EditMode::Disabled);
                    input(ui, t, "Name", v, EditMode::ReadOnly);
                });
            }),
        );
        let role = Role::MultilineTextInput;
        assert!(rect_of(&b.node(role, "Notes")).h > rect_of(&b.node(role, "Locked")).h);
        assert!(b.node(role, "Locked").is_disabled());
        for (role, label) in [(role, "Notes"), (Role::TextInput, "Name")] {
            let node = b.node(role, label);
            assert!(node.is_read_only(), "{label}");
            assert!(!node.is_disabled(), "{label}");
            b.click(role, label);
            b.key(Key::SelectAll);
            b.ctx.input.keys.push(Key::Copy);
            let output = b.ctx.frame(&mut b.target, &mut b.app);
            assert_eq!(output.clipboard.as_deref(), Some("Hello"), "{label}");
            b.ctx.input.text.push('x');
            b.frames(2);
            assert_eq!(b.app.0, "Hello", "{label}");
        }
    }

    #[test]
    fn input_skips_disabled_fields_and_keeps_enter_out_of_the_value() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(String::new(), |ui, t, v| {
                ui.column().w(240).children(|ui| {
                    input(ui, t, "Locked", v, EditMode::Disabled);
                    input(ui, t, "Name", v, EditMode::Editable);
                });
            }),
        );
        assert!(b.node(Role::TextInput, "Locked").is_disabled());
        b.key(Key::Tab);
        b.ctx.input.text.push_str("Kei");
        b.frames(2);
        b.key(Key::Enter);
        assert_eq!(b.app.0, "Kei");
        for preset in ALL_PRESETS {
            let theme = SegalTheme::from_colors(preset.colors);
            let t = editor_theme(theme.to_cpui_theme(), &theme);
            assert!(
                contrast_ratio(crate::tint_over(t.muted_foreground.alpha(t.disabled_opacity), t.surface), t.surface)
                    >= 4.5
            );
        }
    }

    #[test]
    fn spinner_color_override_matches_a_local_primary_and_preserves_alpha() {
        for pattern in SpinnerPattern::ALL {
            let theme = SegalTheme::default().with_reduced_motion(true);
            let mut b = Bench::new(
                theme,
                Sample((pattern, false), |ui, t, (pattern, custom)| {
                    let color = Color::hex(0x0088ff).alpha(0.5);
                    if *custom {
                        crate::view!(ui, t, {
                            <spinner label="Loading" size={SpinnerSize::Large} pattern={*pattern} color={color} />
                            <spinner label="Working" size={SpinnerSize::Small} color={color} />
                        });
                    } else {
                        let mut local = *t;
                        local.palette.primary = color;
                        spinner_with_pattern(ui, &local, "Loading", SpinnerSize::Large, *pattern);
                        spinner(ui, &local, "Working", SpinnerSize::Small);
                    }
                }),
            );
            let expected = b.target.snapshot().pixels.to_vec();
            b.app.0.1 = true;
            b.frames(2);
            assert!(expected == b.target.snapshot().pixels, "{pattern:?}");
        }
    }

    #[test]
    fn spinner_sizes_are_distinct_and_reduced_motion_holds_still() {
        for pattern in SpinnerPattern::ALL {
            let mut b = Bench::new(
                SegalTheme::default(),
                Sample((true, pattern), |ui, t, (still, pattern)| {
                    let t = t.with_ui_scaling(150).with_reduced_motion(*still);
                    spinner_with_pattern(ui, &t, "Sync", SpinnerSize::Small, *pattern);
                    spinner_with_pattern(ui, &t, "Update", SpinnerSize::Medium, *pattern);
                    spinner_with_pattern(ui, &t, "Load", SpinnerSize::Large, *pattern);
                }),
            );
            let role = Role::ProgressIndicator;
            for (label, diameter) in [("Sync", 24.), ("Update", 36.), ("Load", 54.)] {
                let bounds = rect_of(&b.node(role, label));
                assert_eq!((bounds.w, bounds.h), (diameter, diameter), "{label}");
            }
            let first = b.target.snapshot().pixels.to_vec();
            b.frames(10);
            assert!(first == b.target.snapshot().pixels);
            b.app.0.0 = false;
            b.frames(10);
            assert!(first != b.target.snapshot().pixels);
            b.ctx.set_theme(SegalTheme::default().with_reduced_motion(true).to_cpui_theme());
            b.frames(10);
            assert!(first == b.target.snapshot().pixels);
        }
    }

    #[test]
    fn skeleton_scales_shapes_and_stops_pulsing() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(true, |ui, t, still| {
                let t = t.with_ui_scaling(150).with_reduced_motion(*still);
                ui.column().w(300).children(|ui| {
                    skeleton(ui, &t, "Icon", SkeletonShape::Circle(40.));
                    skeleton(ui, &t, "Bio", SkeletonShape::Line);
                    skeleton(ui, &t, "Card", SkeletonShape::Card(80.));
                });
            }),
        );
        let bounds = |label: &str| rect_of(&b.node(Role::ProgressIndicator, label));
        assert_eq!((bounds("Icon").w, bounds("Icon").h), (60., 60.));
        assert_eq!((bounds("Bio").w, bounds("Card").h), (300., 120.));
        let pixels = b.target.snapshot().pixels.to_vec();
        b.frames(30);
        assert!(pixels == b.target.snapshot().pixels);
        b.app.0 = false;
        b.frames(2);
        let pixels = b.target.snapshot().pixels.to_vec();
        b.frames(30);
        assert!(pixels != b.target.snapshot().pixels);
        b.ctx.set_theme(SegalTheme::default().with_reduced_motion(true).to_cpui_theme());
        b.frames(2);
        let pixels = b.target.snapshot().pixels.to_vec();
        b.frames(30);
        assert!(pixels == b.target.snapshot().pixels);
    }

    #[test]
    fn tooltip_grows_on_entry_and_fades_after_escape() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample((), |ui, t, _| {
                ui.column().fill().center().children(|ui| {
                    let button = ui.button("Help").response();
                    tooltip(ui, t, &button, "Open the user guide");
                });
            }),
        );
        let bounds = |b: &Bench<Sample<()>>| {
            b.ctx.accessibility().nodes.iter().find(|(_, n)| n.role() == Role::Tooltip).map(|(_, n)| rect_of(n))
        };
        let background = rgb(SegalTheme::default().palette.canvas);
        let visible = |b: &Bench<Sample<()>>| {
            let shot = b.target.snapshot();
            shot.pixels[..shot.width as usize * 170].iter().any(|p| p & 0xffffff != background)
        };
        assert!(!visible(&b));
        b.key(Key::Tab);
        let opening = bounds(&b).unwrap();
        b.frames(12);
        let opened = bounds(&b).unwrap();
        assert!(opened.w > opening.w);
        let button = rect_of(&b.node(Role::Button, "Help"));
        let center = |r: Rect| r.x + r.w / 2.;
        assert!((center(opened) - center(button)).abs() <= 1., "{opened:?} {button:?}");
        b.key(Key::Escape);
        assert!(bounds(&b).is_none());
        assert!(visible(&b), "only the fading pixels remain");
        b.frames(12);
        assert!(!visible(&b));
    }

    #[test]
    fn tooltip_flips_at_the_top_and_points_at_the_trigger_without_a_hover_delay() {
        let theme = SegalTheme::default();
        let mut b = Bench::new(
            theme,
            Sample((), |ui, t, _| {
                let button = ui.button("Help").response();
                tooltip(ui, &t.with_reduced_motion(true), &button, "A longer explanation for this control");
            }),
        );
        let r = rect_of(&b.node(Role::Button, "Help"));
        let x = r.x + r.w / 2.;
        b.ctx.input.pointer = Some((x, r.y + r.h / 2.));
        b.frames(2);
        assert!(b.ctx.accessibility().nodes.iter().any(|(_, n)| n.role() == Role::Tooltip));
        let shot = b.target.snapshot();
        let pixel = |x: f32, y: f32| shot.pixels[(y as u32 * shot.width + x as u32) as usize] & 0xffffff;
        // The clamped bubble extends to the right. Only the tip reaches into the gap.
        let y = r.bottom() + 11.;
        assert_eq!(pixel(x, y), rgb(theme.palette.text));
        assert_eq!(pixel(x + 14., y), rgb(theme.palette.canvas));
        assert_eq!(pixel(x + 14., y + 7.), rgb(theme.palette.text));
        b.ctx.input.pointer = None;
        b.frames(2);
        assert!(!b.ctx.accessibility().nodes.iter().any(|(_, n)| n.role() == Role::Tooltip));
    }

    #[cfg(feature = "cpui-05")]
    #[test]
    fn chat_prompt_suggestions_edit_without_sending_and_stop_preserves_the_draft() {
        use crate::{PromptAction, PromptInput, prompt_input};
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample((String::new(), false, Vec::new()), |ui, t, (draft, sending, events)| {
                let options = PromptInput {
                    label: "Question",
                    send: "Send",
                    stop: "Stop",
                    suggestions: &["Translate"],
                    sending: *sending,
                };
                if let Some(action) = prompt_input(ui, t, draft, options) {
                    *sending = action == PromptAction::Send;
                    events.push(action);
                }
            }),
        );
        assert!(b.node(Role::Button, "Send").is_disabled());
        b.click(Role::Button, "Translate");
        assert_eq!(b.app.0.0, "Translate");
        assert!(b.app.0.2.is_empty());
        assert!(!b.has(Role::Button, "Translate"));
        b.ctx.input.preedit = "ka".into();
        b.frames(1);
        assert!(b.node(Role::Button, "Send").is_disabled());
        b.ctx.input.preedit.clear();
        b.key(Key::Enter);
        assert!(b.app.0.2.is_empty());
        let text = b.app.0.0.clone();
        b.click(Role::Button, "Send");
        b.click(Role::Button, "Stop");
        assert_eq!(b.app.0.2, [PromptAction::Send, PromptAction::Stop]);
        assert_eq!(b.app.0.0, text);
    }

    #[cfg(feature = "cpui-05")]
    #[test]
    fn chat_speech_keeps_interim_text_separate_and_reports_preview_controls() {
        use crate::{SpeechAction as A, SpeechLabels, SpeechState as S, speech_input};
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample((S::Idle, Vec::new()), |ui, t, (state, events)| {
                let labels = SpeechLabels {
                    start: "Record",
                    listening: "Listening",
                    finish: "Finish",
                    processing: "Transcribing",
                    retry: "Retry",
                    cancel: "Cancel",
                    play: "Play",
                    stop: "Stop",
                    insert: "Insert",
                };
                if let Some(event) = speech_input(ui, t, *state, labels) {
                    events.push(event);
                }
            }),
        );
        b.click(Role::Button, "Record");
        b.app.0.0 = S::Listening("Partial");
        b.frames(3);
        assert!(!b.has(Role::Button, "Insert"));
        b.click(Role::Button, "Finish");
        b.app.0.0 = S::Processing;
        b.frames(3);
        b.click(Role::Button, "Cancel");
        b.app.0.0 = S::Failed("No audio");
        b.frames(3);
        b.click(Role::Button, "Retry");
        for (playing, button) in [(false, "Play"), (true, "Stop"), (false, "Insert")] {
            b.app.0.0 = S::Review { transcript: "Ready", playing };
            b.frames(3);
            assert_eq!(b.node(Role::Button, "Insert").is_disabled(), playing);
            b.click(Role::Button, button);
        }
        b.app.0.0 = S::Unavailable("Disconnected");
        b.frames(3);
        assert!(b.node(Role::Button, "Record").is_disabled());
        assert_eq!(b.app.0.1, [A::Start, A::Finish, A::Cancel, A::Start, A::Play, A::Stop, A::Insert]);
    }

    #[cfg(feature = "cpui-05")]
    #[test]
    fn chat_mic_loss_never_selects_another_input_and_search_uses_device_ids() {
        use crate::{MicStatus, Microphone, mic_selector};
        let mic = |id: &str, name: &str| Microphone { id: id.into(), name: name.into() };
        let devices = vec![mic("a", "Desk"), mic("b", "Headset")];
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample((Some(devices[1].clone()), devices, MicStatus::Unselected), |ui, t, (selected, devices, status)| {
                *status = mic_selector(ui, t, "Microphone", "Choose", "Disconnected", selected, devices);
            }),
        );
        assert_eq!(b.app.0.2, MicStatus::Available);
        let removed = b.app.0.1.pop().unwrap();
        b.frames(3);
        assert_eq!(b.app.0.2, MicStatus::Missing);
        assert_eq!(b.app.0.0.as_ref(), Some(&removed));
        b.app.0.1.push(mic("c", "USB"));
        b.key(Key::Tab);
        b.ctx.input.text.push_str("USB");
        b.frames(2);
        b.key(Key::Enter);
        assert_eq!(b.app.0.0, Some(mic("c", "USB")));
        b.app.0.1.clear();
        b.frames(3);
        assert_eq!(b.app.0.2, MicStatus::Missing);
        b.app.0.1.push(mic("c", "Renamed"));
        b.frames(3);
        assert_eq!(b.app.0.0, Some(mic("c", "Renamed")));
        assert_eq!(b.app.0.2, MicStatus::Available);
    }

    #[test]
    fn calendar_skips_weekends_and_disabled_days_and_respects_the_end_date() {
        let day = |n| cpui::Date::new(2027, 1, n);
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample(day(8), |ui, t, value| {
                let holidays = [cpui::Date::new(2027, 1, 11).unwrap()];
                let options = crate::DateOptions {
                    max: cpui::Date::new(2027, 1, 12),
                    disabled_dates: &holidays,
                    disabled_weekdays: &[5, 6],
                    ..Default::default()
                };
                crate::calendar(ui, t, "Arrival", value, options);
            }),
        );
        // Tab past the previous and next month buttons to the grid.
        for _ in 0..3 {
            b.key(Key::Tab);
        }
        b.key(Key::Right);
        assert_eq!(b.app.0, day(12));
        b.key(Key::Right);
        assert_eq!(b.app.0, day(12));
        b.key(Key::Left);
        assert_eq!(b.app.0, day(8));
    }

    #[test]
    fn tooltip_uses_control_focus_without_waiting_for_hover() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample((), |ui, t, _| {
                ui.column().fill().center().children(|ui| {
                    let label = ui.text("Destination").response();
                    let button = ui.button("Archive").response();
                    tooltip(ui, &t.with_reduced_motion(true), &label, "Archive (E)")
                        .side(cpui::Side::Right)
                        .align(cpui::Align::Start)
                        .delay(std::time::Duration::from_secs(30))
                        .focus_trigger(&button)
                        .children(|ui| {
                            ui.text("Move to archive");
                            kbd(ui, t, &["E"]);
                        });
                });
            }),
        );
        let visible = |b: &Bench<Sample<()>>, text: &str| {
            b.ctx.accessibility().nodes.iter().any(|(_, n)| n.value() == Some(text))
        };
        assert!(!visible(&b, "Move to archive"));
        b.key(Key::Tab);
        assert!(visible(&b, "Move to archive") && visible(&b, "E"));
        b.key(Key::Escape);
        assert!(!visible(&b, "Move to archive"));
    }

    #[test]
    fn tooltip_opens_on_focus_and_escape_closes_it() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample((), |ui, t, _| {
                ui.column().fill().center().children(|ui| {
                    let button = ui.button("Help").response();
                    tooltip(ui, &t.with_reduced_motion(true), &button, "Open guide");
                });
            }),
        );
        let visible =
            |b: &Bench<Sample<()>>| b.ctx.accessibility().nodes.iter().any(|(_, n)| n.value() == Some("Open guide"));
        assert!(!visible(&b));
        b.key(Key::Tab);
        assert!(visible(&b));
        b.key(Key::Escape);
        assert!(!visible(&b));
        for preset in ALL_PRESETS {
            let p = SegalTheme::from_colors(preset.colors).palette;
            assert!(contrast_ratio(p.text, p.canvas) >= 4.5);
        }
    }

    #[test]
    fn avatar_uses_the_picture_inside_the_disc_and_preserves_the_name() {
        let image = cpui::Bitmap::from_rgba(1, 1, vec![255, 0, 0, 255]).unwrap();
        let b = Bench::new(
            SegalTheme::default(),
            Sample(image, |ui, t, image| {
                let sizes =
                    Theme { control_height_sm: 32.0, control_height: 40.0, control_height_lg: 48.0, ..ui.theme() };
                ui.with_theme(sizes, |ui| {
                    ui.row().gap(12).children(|ui| {
                        avatar(ui, t, "Mika Tan", None, AvatarSize::Small);
                        avatar(ui, t, "Ren Ito", None, AvatarSize::Medium);
                        avatar(ui, t, "Studio", Some(image), AvatarSize::Large);
                    });
                });
            }),
        );
        let small = rect_of(&b.node(Role::Image, "Mika Tan"));
        let medium = rect_of(&b.node(Role::Image, "Ren Ito"));
        let large = rect_of(&b.node(Role::Image, "Studio"));
        assert_eq!((small.w, medium.w, large.w), (32.0, 40.0, 48.0));
        let shot = b.target.snapshot();
        let pixel = |x: f32, y: f32| shot.pixels[y as usize * shot.width as usize + x as usize] & 0xffffff;
        for face in [small, medium] {
            assert_eq!(pixel(face.x + face.w / 2., face.y + 3.), rgb(SegalTheme::default().palette.track));
        }
        assert_eq!(pixel(large.x + large.w / 2., large.y + large.h / 2.), 0xff0000);
        assert_ne!(pixel(large.x, large.y), 0xff0000);
    }

    #[test]
    fn table_row_height_follows_ui_scaling() {
        for (percent, expected) in [(100, 38.), (150, 57.), (200, 76.)] {
            let theme = SegalTheme::default().with_ui_scaling(percent);
            let b = Bench::new(
                theme,
                Sample(theme, |ui, _, theme| {
                    let columns = [cpui::TableColumn::new("Service")];
                    table(ui, theme, &columns, 1, &mut None, |row, _| {
                        row.text("Audio");
                    });
                }),
            );
            let tree = b.ctx.accessibility();
            let (_, row) = tree.nodes.iter().find(|(_, n)| n.role() == Role::Row).unwrap();
            assert_eq!(rect_of(row).h, expected, "{percent}%");
        }
    }

    #[test]
    fn table_exposes_headings_and_tracks_keyboard_selection() {
        let mut b = Bench::new(
            SegalTheme::default(),
            Sample((2, None), |ui, t, (rows, selected)| {
                let columns = [cpui::TableColumn::new("Service"), cpui::TableColumn::new("State")];
                table(ui, t, &columns, *rows, selected, |row, i| {
                    row.text(["Audio", "Video"][i]);
                    row.cell(|ui| crate::status_badge(ui, t, ReadoutTone::Active, "Ready"));
                });
            }),
        );
        let tree = b.ctx.accessibility();
        for text in ["Service", "State", "Ready"] {
            assert!(tree.nodes.iter().any(|(_, n)| n.value() == Some(text)), "{text}");
        }
        b.key(Key::Tab);
        for (index, expected) in [(0, [Some(true), Some(false)]), (1, [Some(false), Some(true)])] {
            b.key(Key::Down);
            assert_eq!(b.app.0.1, Some(index));
            let tree = b.ctx.accessibility();
            let selected: Vec<_> =
                tree.nodes.iter().filter(|(_, n)| n.role() == Role::Row).map(|(_, n)| n.is_selected()).collect();
            assert_eq!(selected, expected);
        }

        b.app.0.0 = 1;
        b.frames(2);
        assert_eq!(b.app.0.1, None);
        let tree = b.ctx.accessibility();
        let mut rows = tree.nodes.iter().filter(|(_, n)| n.role() == Role::Row);
        assert_eq!(rows.next().unwrap().1.is_selected(), Some(false));
        assert!(rows.next().is_none());

        b.key(Key::Down);
        assert_eq!(b.app.0.1, Some(0));
        b.app.0.0 = 0;
        b.frames(2);
        assert_eq!(b.app.0.1, None);
        assert!(!b.ctx.accessibility().nodes.iter().any(|(_, n)| n.role() == Role::Row));
    }

    /// The same group with and without a button beside its name.
    struct Groups(SegalTheme, u32);
    impl App for Groups {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = self.0;
            sidebar(ui, &theme, NAV_LABEL, 150., |ui| {
                let mut page = 0;
                sidebar_group(ui, &theme, "一覧", |ui| {
                    sidebar_item(ui, &theme, &mut page, 0, "一つ目", None);
                });
                let add = (IconName::Plus, "追加");
                let label = "とても長くて一行に収まらない一覧の名前";
                let (button, ()) = sidebar_group_with_action(ui, &theme, label, add, |ui| {
                    sidebar_item(ui, &theme, &mut page, 1, "二つ目", None);
                });
                self.1 += u32::from(button.clicked());
            });
        }
    }

    #[test]
    fn a_group_button_stands_in_the_row_of_the_name_and_moves_nothing() {
        for scale in [40, 100, 200] {
            let theme = SegalTheme::default().with_ui_scaling(scale).with_reduced_motion(true);
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let mut target = Offscreen::new(300., 400., 1.).unwrap();
            let mut app = Groups(theme, 0);
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
            let nodes = ctx.accessibility().nodes;
            let find = |role, label: &str| {
                let node = nodes.iter().find(|(_, n)| n.role() == role && n.label() == Some(label));
                node.unwrap_or_else(|| panic!("no {label}")).1.bounds().unwrap()
            };
            let plain = find(Role::Group, "一覧");
            let group = find(Role::Group, "とても長くて一行に収まらない一覧の名前");
            let button = find(Role::Button, "追加");
            assert!(button.width() >= 24. && button.height() >= 24., "{button:?} at {scale}%");
            assert!(button.x1 <= group.x1 && button.y0 >= group.y0, "{button:?} in {group:?} at {scale}%");
            if scale >= 100 {
                assert_eq!(group.height(), plain.height(), "{scale}%");
            }
            ctx.input.pointer = Some(((button.x0 + button.x1) as f32 / 2., (button.y0 + button.y1) as f32 / 2.));
            ctx.frame(&mut target, &mut app);
            (ctx.input.down, ctx.input.pressed) = (true, true);
            ctx.frame(&mut target, &mut app);
            (ctx.input.down, ctx.input.released) = (false, true);
            ctx.frame(&mut target, &mut app);
            assert_eq!(app.1, 1);
        }
    }

    #[test]
    fn dialog_with_supports_sizes_close_button_and_dialog_footer() {
        let base = SegalTheme::default().with_reduced_motion(true);
        assert_eq!(DialogSize::Small.width(&base), 420.0);
        assert_eq!(DialogSize::Medium.width(&base), 512.0);
        assert_eq!(DialogSize::Large.width(&base), 680.0);
        assert_eq!(DialogSize::Custom(360.0).width(&base), 360.0);
        let scaled = base.with_ui_scaling(150);
        assert_eq!(DialogSize::Small.width(&scaled), 630.0);
        assert_eq!(DialogSize::Custom(360.0).width(&scaled), 360.0);

        struct DialogApp {
            theme: SegalTheme,
            options: DialogOptions<'static>,
            open_now: bool,
            with_footer: bool,
        }
        impl App for DialogApp {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                if std::mem::take(&mut self.open_now) {
                    ui.open_dialog("modal");
                }
                ui.button("Trigger");
                dialog_with(ui, &self.theme, "modal", "Modal title", self.options, |ui| {
                    ui.text("Body copy inside the dialog.");
                    if self.with_footer {
                        dialog_footer(ui, &self.theme, |ui| {
                            ui.button("Cancel").outline();
                            ui.button("Confirm").primary();
                        });
                    }
                });
            }
        }

        // Viewing modal: close_button = true renders a top-right close button that closes the dialog.
        let mut viewer = Bench::new(
            base,
            DialogApp {
                theme: base,
                options: DialogOptions {
                    size: DialogSize::Large,
                    close_button: true,
                    close_label: Some("Dismiss modal"),
                },
                open_now: true,
                with_footer: false,
            },
        );
        let panel = rect_of(&viewer.node(Role::Dialog, "Modal title"));
        let close = rect_of(&viewer.node(Role::Button, "Dismiss modal"));
        assert!(close.x > panel.x + panel.w * 0.5, "close button sits on the right: {close:?} in {panel:?}");
        assert!(close.y >= panel.y && close.y < panel.y + panel.h * 0.5, "close button sits near the top: {close:?}");
        assert!(
            close.x + close.w <= panel.x + panel.w + 0.5,
            "close button stays inside panel: {close:?} in {panel:?}"
        );
        #[cfg(feature = "cpui-05")]
        assert!((panel.w - 668.0).abs() <= 16.0 || panel.w >= 640.0, "large dialog uses wide panel: {panel:?}");

        viewer.click(Role::Button, "Dismiss modal");
        assert!(!viewer.has(Role::Dialog, "Modal title"), "clicking close button closes the dialog");

        // Confirmation/consent/input modal: close_button = false + right-aligned horizontal footer.
        let confirm = Bench::new(
            base,
            DialogApp {
                theme: base,
                options: DialogOptions { size: DialogSize::Small, close_button: false, close_label: None },
                open_now: true,
                with_footer: true,
            },
        );
        let panel = rect_of(&confirm.node(Role::Dialog, "Modal title"));
        #[cfg(feature = "cpui-05")]
        assert!((panel.w - 420.0).abs() <= 2.0, "small dialog width matches 420 px: {panel:?}");
        assert!(!confirm.has(Role::Button, "Dismiss modal"));
        assert!(!confirm.has(Role::Button, "Close"));
        let cancel = rect_of(&confirm.node(Role::Button, "Cancel"));
        let ok = rect_of(&confirm.node(Role::Button, "Confirm"));
        assert!((cancel.y - ok.y).abs() <= 1.0, "footer buttons sit on one row: {cancel:?} {ok:?}");
        assert!(ok.x > cancel.x + cancel.w, "confirm button follows cancel: {cancel:?} {ok:?}");
        assert!(ok.x + ok.w > panel.x + panel.w * 0.5, "footer buttons are right-aligned: {ok:?} in {panel:?}");
    }

    #[test]
    fn checkbox_wraps_long_labels_and_toggles_from_anywhere_on_the_row() {
        const CONSENT: &str =
            "I agree to send anonymized diagnostic telemetry so failures can be diagnosed and resolved faster.";

        struct ConsentApp {
            theme: SegalTheme,
            agreed: bool,
            disabled: bool,
            changes: usize,
        }
        impl App for ConsentApp {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(220.0).p(8.0).children(|ui| {
                    if checkbox(ui, &self.theme, CONSENT, &mut self.agreed, false, self.disabled).changed() {
                        self.changes += 1;
                    }
                });
            }
        }

        let theme = SegalTheme::default().with_reduced_motion(true);
        let mut bench = Bench::new(theme, ConsentApp { theme, agreed: false, disabled: false, changes: 0 });
        let box_rect = rect_of(&bench.node(Role::CheckBox, CONSENT));
        let label_rect = rect_of(
            &bench
                .ctx
                .accessibility()
                .nodes
                .into_iter()
                .find(|(_, n)| n.role() == Role::Label && n.value() == Some(CONSENT))
                .expect("wrapped checkbox label")
                .1,
        );
        assert!(label_rect.x + label_rect.w <= 220.5, "wrapped label stays inside container: {label_rect:?}");
        assert!(
            label_rect.h > 2.0 * theme.typography.body,
            "long consent label wraps across multiple lines: {label_rect:?}"
        );
        assert!(
            (box_rect.y - label_rect.y).abs() <= 4.0,
            "checkbox aligns with the first line: box={box_rect:?}, label={label_rect:?}"
        );

        // Clicking near the bottom of the wrapped label toggles once.
        bench.click_at(label_rect.x + 24.0, label_rect.y + label_rect.h - 4.0);
        assert!(bench.app.agreed);
        assert_eq!(bench.app.changes, 1);

        // Clicking the checkbox square itself toggles once (no double toggle).
        bench.click_at(box_rect.x + 6.0, box_rect.y + 6.0);
        assert!(!bench.app.agreed);
        assert_eq!(bench.app.changes, 2);

        // Single-frame tap on the label toggles once.
        bench.tap_at(label_rect.x + 24.0, label_rect.y + label_rect.h - 4.0);
        assert!(bench.app.agreed);
        assert_eq!(bench.app.changes, 3);

        // Disabled wrapped checkbox ignores clicks on both label and box.
        bench.app.disabled = true;
        bench.frames(2);
        bench.click_at(label_rect.x + 24.0, label_rect.y + label_rect.h - 4.0);
        bench.click_at(box_rect.x + 6.0, box_rect.y + 6.0);
        assert!(bench.app.agreed);
        assert_eq!(bench.app.changes, 3);
    }

    #[test]
    fn fold_with_hint_places_info_icon_after_title_and_opens_tooltip() {
        const TITLE: &str = "Advanced";
        const HINT: &str = "Options for custom endpoints and timeouts.";

        struct FoldHintApp {
            theme: SegalTheme,
            open: bool,
        }
        impl App for FoldHintApp {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(480.0).p(16.0).children(|ui| {
                    fold_with_hint(ui, &self.theme, TITLE, Some(HINT), &mut self.open, |ui| {
                        ui.button("Reset");
                    });
                });
            }
        }

        let theme = SegalTheme::default().with_reduced_motion(true);
        let mut bench = Bench::new(theme, FoldHintApp { theme, open: false });

        let tree = bench.ctx.accessibility();
        let fold_btn = &tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Button && n.label() == Some(TITLE) && n.is_expanded().is_some())
            .expect("fold toggle button")
            .1;
        let info_btn = &tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Button && n.label() == Some(TITLE) && n.description() == Some(HINT))
            .expect("fold hint info button")
            .1;
        let bar_rect = rect_of(fold_btn);
        let info_rect = rect_of(info_btn);

        // Info icon sits directly after the short title (left half of the wide bar), not at the far right.
        assert!(info_rect.x > bar_rect.x + 32.0, "info icon follows title: {info_rect:?} in {bar_rect:?}");
        assert!(
            info_rect.x + info_rect.w < bar_rect.x + bar_rect.w * 0.5,
            "info icon stays close to title rather than drifting to the chevron: {info_rect:?} in {bar_rect:?}"
        );
        assert!(info_rect.y >= bar_rect.y && info_rect.y + info_rect.h <= bar_rect.y + bar_rect.h + 0.5);

        // Clicking the info icon does not toggle the fold.
        bench.click_at(info_rect.x + info_rect.w * 0.5, info_rect.y + info_rect.h * 0.5);
        assert!(!bench.app.open, "clicking info icon must not expand the fold");

        // Clicking the title area expands the fold.
        bench.click_at(bar_rect.x + 16.0, bar_rect.y + bar_rect.h * 0.5);
        assert!(bench.app.open, "clicking the fold bar expands it");

        // Focusing the info icon opens the inverted arrowed tooltip with HINT; Escape closes it.
        bench.app.open = false;
        bench.frames(2);
        for _ in 0..8 {
            let tree = bench.ctx.accessibility();
            if tree
                .nodes
                .iter()
                .any(|(id, n)| *id == tree.focus && n.role() == Role::Button && n.description() == Some(HINT))
            {
                break;
            }
            bench.key(Key::Tab);
        }
        let has_tip = |b: &Bench<FoldHintApp>| {
            let tree = b.ctx.accessibility();
            tree.nodes.iter().any(|(_, n)| n.role() == Role::Tooltip)
                && tree.nodes.iter().any(|(_, n)| n.value() == Some(HINT))
        };
        assert!(has_tip(&bench), "focusing fold info icon opens tooltip");
        bench.key(Key::Escape);
        assert!(!has_tip(&bench), "Escape closes fold info tooltip");
    }
}
