//! The parts around a canvas: tools that float over it, a panel beside it and a bar under it.
//!
//! None of them opens over the window or takes the keyboard from it, so the canvas stays usable
//! while they are shown. The application decides where each one goes.

use cpui::accesskit::Role;
use cpui::{BoxShadow, FontWeight, IconName, Rect, Response, Side, Style, Ui};

use crate::widgets::{region, scale, separator};
use crate::{IconTools, SegalTheme};

/// Space between the edge of a [`tool_panel`] and its square tools. A focus ring fits in it.
const TOOL_PANEL_PADDING: f32 = 4.0;
/// Smallest square side of a tool in [`tool_panel`].
const TOOL_PANEL_MIN_CELL: f32 = 32.0;
/// Largest square side of a tool in [`tool_panel`].
const TOOL_PANEL_MAX_CELL: f32 = 56.0;
/// Space taken along the panel axis by [`tool_panel_divider`].
const TOOL_PANEL_DIVIDER: f32 = 9.0;

/// Square side (logical px) of each tool inside [`tool_panel`] for `theme`'s UI scaling.
///
/// 36 px at 100% scaling, clamped to `32..=56` px and rounded down to an even pixel so centered
/// text stays off half pixels.
pub fn tool_panel_cell(theme: &SegalTheme) -> f32 {
    let full = (36.0 * scale(theme)).clamp(TOOL_PANEL_MIN_CELL, TOOL_PANEL_MAX_CELL);
    (full / 2.0).floor() * 2.0
}

/// Inset hairline divider between groups of tools inside [`tool_panel`].
pub fn tool_panel_divider(ui: &mut Ui<'_>, theme: &SegalTheme, axis: ToolAxis) {
    let cell = tool_panel_cell(theme);
    let (w, h) = match axis {
        ToolAxis::Vertical => (cell, TOOL_PANEL_DIVIDER),
        ToolAxis::Horizontal => (TOOL_PANEL_DIVIDER, cell),
    };
    ui.canvas(w, h).pointer_events_none().paint(move |p| {
        let line = match axis {
            ToolAxis::Vertical => Rect::new(6.0, 4.0, w - 12.0, 1.0),
            ToolAxis::Horizontal => Rect::new(4.0, 6.0, 1.0, h - 12.0),
        };
        p.rect(line, theme.palette.border);
    });
}

/// Which way the tools of a [`tool_panel`] run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolAxis {
    #[default]
    Horizontal,
    Vertical,
}

/// A small panel of tools that floats over a canvas, named `label` for assistive technology.
///
/// Renders an elevated strip (`surface_elevated`) with tight square tools (`36 px` at 100% UI
/// scaling, clamped to `32..=56 px`) and parallel inner corners. Declare the tools with the
/// [`IconTools`] the closure receives. It shows their hints when the closure returns, so do not
/// call `finish` there. In a vertical panel each hint opens beside its own tool and never covers
/// the next one. Put [`tool_panel_divider`] between groups.
///
/// The panel is as large as its tools. Place it with an absolutely positioned container after
/// the canvas in the same stack:
///
/// ```
/// use segal_cpui::{SegalTheme, ToolAxis, tool_panel};
/// use cpui::IconName;
/// let theme = SegalTheme::default();
/// cpui::doctest::show(move |ui| {
///     ui.stack().fill().children(|ui| {
///         // The canvas goes here.
///         ui.row().absolute().right(16).bottom(16).children(|ui| {
///             tool_panel(ui, &theme, "View", ToolAxis::Vertical, |ui, tools| {
///                 tools.command(ui, IconName::ZoomIn, "Zoom in", None);
///                 tools.command(ui, IconName::ZoomOut, "Zoom out", None);
///             });
///         });
///     });
/// });
/// ```
pub fn tool_panel<R>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    axis: ToolAxis,
    tools: impl FnOnce(&mut Ui<'_>, &mut IconTools) -> R,
) -> R {
    let p = theme.palette;
    let cell = tool_panel_cell(theme);
    let mut colors = ui.theme();
    colors.control_height_sm = cell;
    // Keep icons proportional with breathing room inside the square tool cell.
    colors.font_size_sm = theme.typography.description.min(cell / 2.8).floor();
    // Inner hover corners run parallel to the outer strip corners.
    colors.radius = (theme.radii.control - TOOL_PANEL_PADDING).max(0.0);
    let style = match axis {
        ToolAxis::Horizontal => Style::row(),
        ToolAxis::Vertical => Style::column(),
    };
    let style = style
        .items_center()
        .p(TOOL_PANEL_PADDING)
        .bg(p.surface_elevated)
        .border(1.0, p.border)
        .rounded(theme.radii.control)
        .box_shadow(BoxShadow::new(12.0, p.shadow).offset(0.0, 4.0));
    region(ui, style, Role::Toolbar, label, |ui| {
        ui.with_theme(colors, |ui| {
            let mut hints = IconTools::default();
            let result = tools(ui, &mut hints);
            match axis {
                ToolAxis::Horizontal => hints.finish(ui),
                ToolAxis::Vertical => hints.finish_beside(ui, Side::Left),
            }
            result
        })
    })
}

/// A bar across the bottom of a window: what is going on at the start, what to do about it at
/// the end. `label` names it for assistive technology.
///
/// `actions` keep their full width. `status` gets what is left and is cut off there, so end its
/// text with `truncate()`. In a narrow window, declare fewer actions.
pub fn bottom_bar<A, B>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    label: &str,
    status: impl FnOnce(&mut Ui<'_>) -> A,
    actions: impl FnOnce(&mut Ui<'_>) -> B,
) -> (A, B) {
    let style = Style::column().w_fill().bg(theme.palette.rail);
    region(ui, style, Role::Group, label, |ui| {
        separator(ui, theme);
        let row = ui.row().w_fill().px(theme.spacing.medium).py(theme.spacing.small);
        row.items_center().gap(theme.spacing.medium).children(|ui| {
            let status = ui.row().w_fill().items_center().gap(theme.spacing.small).overflow_hidden().children(status);
            let actions = ui.row().items_center().gap(theme.spacing.small).children(actions);
            (status, actions)
        })
    })
}

/// Width of a [`DetailPanel`] at 100% UI scaling.
pub const DETAIL_PANEL_WIDTH_BASE: f32 = 320.0;

/// The width of a [`DetailPanel`] at the theme's UI scaling, at most `available`.
pub fn detail_panel_width(theme: &SegalTheme, available: f32) -> f32 {
    (DETAIL_PANEL_WIDTH_BASE * scale(theme)).round().min(available.max(0.0))
}

/// A panel beside a canvas with the details of what is selected there.
///
/// The title and the footer stay in place while the content between them scrolls. The panel is
/// not modal: the canvas keeps working, and the application takes the panel away when
/// [`DetailPanelResponse::closed`] says so.
///
/// ```
/// use segal_cpui::{DetailPanel, SegalTheme, detail_panel_width, setting_group};
/// let theme = SegalTheme::default();
/// cpui::doctest::show(move |ui| {
///     let panel = DetailPanel { title: "Resize", subtitle: Some("Geometry"), icon: None, close: "Close details" };
///     let width = detail_panel_width(&theme, 640.0);
///     let shown = panel.show(ui, &theme, width, |ui| {
///         setting_group(ui, &theme, "Size", |ui| {
///             ui.text("Fields go here");
///         });
///     });
///     let _ = shown.closed;
/// });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DetailPanel<'a> {
    /// The name of what is shown, which also names the panel for assistive technology.
    pub title: &'a str,
    /// A second line under the title, such as the kind of thing it is.
    pub subtitle: Option<&'a str>,
    pub icon: Option<IconName>,
    /// The name and tooltip of the button that closes the panel.
    pub close: &'a str,
}

/// What a [`DetailPanel`] returned this frame.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct DetailPanelResponse<R> {
    /// The close button was pressed.
    pub closed: bool,
    /// What the closure that declares the content returned.
    pub content: R,
}

impl DetailPanel<'_> {
    /// Declares the panel, `width` wide and as tall as its container. [`detail_panel_width`]
    /// gives the usual width.
    pub fn show<R>(
        self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        width: f32,
        content: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> DetailPanelResponse<R> {
        self.declare(ui, theme, width, content, None::<fn(&mut Ui<'_>)>).0
    }

    /// [`DetailPanel::show`] with a row of actions that stays at the bottom. They stand at the
    /// end of the row, the last one in the corner.
    pub fn show_with_footer<R, F>(
        self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        width: f32,
        content: impl FnOnce(&mut Ui<'_>) -> R,
        footer: impl FnOnce(&mut Ui<'_>) -> F,
    ) -> (DetailPanelResponse<R>, F) {
        let (response, footer) = self.declare(ui, theme, width, content, Some(footer));
        (response, footer.expect("the footer was declared"))
    }

    fn declare<R, F>(
        self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        width: f32,
        content: impl FnOnce(&mut Ui<'_>) -> R,
        footer: Option<impl FnOnce(&mut Ui<'_>) -> F>,
    ) -> (DetailPanelResponse<R>, Option<F>) {
        let p = theme.palette;
        let style = Style::row().w(width.max(0.0)).h_fill().bg(p.rail);
        region(ui, style, Role::Complementary, self.title, |ui| {
            // One hairline between the canvas and the panel.
            ui.column().w(1.0).h_fill().bg(p.border).children(|_| {});
            ui.column().fill().children(|ui| {
                let closed = self.header(ui, theme).clicked();
                separator(ui, theme);
                let area = ui.scroll().fill().p(theme.spacing.medium).gap(theme.spacing.large);
                let content = area.children(content);
                let footer = footer.map(|footer| {
                    separator(ui, theme);
                    let row = ui.row().w_fill().px(theme.spacing.medium).py(theme.spacing.small);
                    row.justify_end().items_center().gap(theme.spacing.small).children(footer)
                });
                (DetailPanelResponse { closed, content }, footer)
            })
        })
    }

    fn header(&self, ui: &mut Ui<'_>, theme: &SegalTheme) -> Response {
        let p = theme.palette;
        let row = ui.row().w_fill().px(theme.spacing.medium).py(theme.spacing.small);
        row.items_center().gap(theme.spacing.small).children(|ui| {
            if let Some(icon) = self.icon {
                let size = (18.0 * scale(theme)).round();
                ui.canvas(size, size)
                    .pointer_events_none()
                    .paint(|painter| painter.icon(icon, cpui::Rect::new(0.0, 0.0, size, size), p.secondary_text));
            }
            ui.column().w_fill().children(|ui| {
                ui.text(self.title)
                    .aria_role(Role::Heading)
                    .aria_label(self.title)
                    .text_size(theme.typography.subheading)
                    .font_weight(FontWeight::SEMIBOLD)
                    .truncate();
                if let Some(subtitle) = self.subtitle {
                    let line = ui.text(subtitle).text_size(theme.typography.description);
                    line.text_color(p.description_text).truncate();
                }
            });
            let button = ui.button("").small().ghost().icon(IconName::Close).icon_only();
            button.aria_label(self.close).tooltip(self.close).response()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::accesskit::Node;
    use cpui::{App, Context, Key, Offscreen};

    struct Demo {
        theme: SegalTheme,
        axis: ToolAxis,
        under: usize,
        closed: usize,
        width: f32,
    }
    impl App for Demo {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = self.theme;
            ui.column().fill().children(|ui| {
                ui.row().fill().children(|ui| {
                    ui.stack().fill().children(|ui| {
                        let canvas = ui.canvas(cpui::Sizing::FILL, cpui::Sizing::FILL).paint(|_| {});
                        self.under += usize::from(canvas.clicked());
                        ui.row().absolute().right(16).bottom(16).children(|ui| {
                            tool_panel(ui, &theme, "View", self.axis, |ui, tools| {
                                tools.command(ui, IconName::Plus, "Zoom in", None);
                                tools.command_with_value(ui, "100%", "400%", "Reset the zoom");
                                tools.command(ui, IconName::Minus, "Zoom out", Some("This is the smallest zoom"));
                            });
                        });
                    });
                    let panel = DetailPanel { title: "Export", subtitle: None, icon: None, close: "Close details" };
                    let long = |ui: &mut Ui<'_>| {
                        for i in 0..40 {
                            ui.text(format_args!("Line {i}"));
                        }
                    };
                    let width = detail_panel_width(&theme, self.width);
                    let (shown, _) = panel.show_with_footer(ui, &theme, width, long, |ui| {
                        ui.button("Delete").small();
                    });
                    self.closed += usize::from(shown.closed);
                });
                let status = |ui: &mut Ui<'_>| {
                    ui.text("A status that is far too long for the room beside the two buttons").truncate();
                };
                bottom_bar(ui, &theme, "Run", status, |ui| {
                    ui.button("Stop").small();
                    ui.button("Run").primary().small();
                });
            });
        }
    }

    struct Stage(Context, Offscreen, Demo);
    impl Stage {
        fn new(scale: i64, size: (f32, f32), axis: ToolAxis) -> Self {
            let theme = SegalTheme::default().with_ui_scaling(scale).with_reduced_motion(true);
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let demo = Demo { theme, axis, under: 0, closed: 0, width: size.0 };
            let mut stage = Self(ctx, Offscreen::new(size.0, size.1, 1.).unwrap(), demo);
            stage.frame();
            stage
        }
        fn frame(&mut self) {
            for _ in 0..4 {
                self.0.frame(&mut self.1, &mut self.2);
            }
        }
        fn node(&self, role: Role, label: &str) -> Node {
            let nodes = self.0.accessibility().nodes;
            let found = nodes.into_iter().map(|(_, n)| n).find(|n| n.role() == role && n.label() == Some(label));
            found.unwrap_or_else(|| panic!("no {role:?} {label}"))
        }
        fn click_at(&mut self, x: f64, y: f64) {
            self.0.input.pointer = Some((x as f32, y as f32));
            self.frame();
            (self.0.input.down, self.0.input.pressed) = (true, true);
            self.frame();
            (self.0.input.down, self.0.input.released) = (false, true);
            self.frame();
        }
    }

    #[test]
    fn the_hint_of_a_vertical_panel_opens_beside_its_tool_and_covers_no_other() {
        for axis in [ToolAxis::Vertical, ToolAxis::Horizontal] {
            let mut s = Stage::new(100, (900., 500.), axis);
            let panel = s.node(Role::Toolbar, "View").bounds().unwrap();
            s.0.input.keys.push(Key::Tab);
            s.frame();
            let tip = s.0.accessibility().nodes.into_iter().map(|(_, n)| n).find(|n| n.role() == Role::Tooltip);
            let tip = tip.expect("a hint for the focused tool").bounds().unwrap();
            match axis {
                // The panel is as wide as its widest value, which depends on the font. The hint
                // of a narrower tool may reach over the edge of the panel, but not over a tool.
                ToolAxis::Vertical => {
                    let own = s.node(Role::Button, "Zoom in").bounds().unwrap();
                    assert!(tip.x1 <= own.x0 && tip.y0 < own.y1 && tip.y1 > own.y0, "{tip:?} beside {own:?}");
                    for name in ["Reset the zoom, 100%", "Zoom out"] {
                        let tool = s.node(Role::Button, name).bounds().unwrap();
                        let apart = tip.x1 <= tool.x0 || tip.y1 <= tool.y0 || tip.y0 >= tool.y1;
                        assert!(apart, "{tip:?} covers {name} at {tool:?}");
                    }
                }
                ToolAxis::Horizontal => {
                    assert!(tip.y1 <= panel.y0 + 4. || tip.y0 >= panel.y1 - 4., "{tip:?} {panel:?}")
                }
            }
        }
    }

    #[test]
    fn tool_panel_uses_tight_square_cells_across_ui_scales() {
        for (scale, expected_cell) in [(40, 32.0), (100, 36.0), (125, 44.0), (150, 54.0), (200, 56.0)] {
            let s = Stage::new(scale, (900., 500.), ToolAxis::Vertical);
            let plus = s.node(Role::Button, "Zoom in").bounds().unwrap();
            let value = s.node(Role::Button, "Reset the zoom, 100%").bounds().unwrap();
            let minus = s.node(Role::Button, "Zoom out").bounds().unwrap();
            for (name, b) in [("plus", plus), ("value", value), ("minus", minus)] {
                assert_eq!((b.width(), b.height()), (expected_cell, expected_cell), "{name} at {scale}%: {b:?}");
            }
            assert_eq!(value.y0, plus.y1, "tight vertical packing at {scale}%");
            assert_eq!(minus.y0, value.y1, "tight vertical packing at {scale}%");
        }
    }

    #[test]
    fn a_press_between_the_tools_does_not_reach_the_canvas() {
        let mut s = Stage::new(100, (900., 500.), ToolAxis::Vertical);
        let panel = s.node(Role::Toolbar, "View").bounds().unwrap();
        s.click_at(panel.x0 + 2., panel.y0 + 30.);
        assert_eq!(s.2.under, 0);
        s.click_at(panel.x0 - 20., panel.y0 + 30.);
        assert_eq!(s.2.under, 1, "the canvas beside it still works");
    }

    #[test]
    fn a_long_status_gives_way_to_the_actions() {
        for (scale, width) in [(100, 900.), (100, 360.), (200, 420.)] {
            let s = Stage::new(scale, (width, 600.), ToolAxis::Vertical);
            let (stop, run) = (s.node(Role::Button, "Stop"), s.node(Role::Button, "Run"));
            let (stop, run) = (stop.bounds().unwrap(), run.bounds().unwrap());
            assert!(stop.x0 > 0. && stop.x1 <= run.x0 && run.x1 <= width as f64, "{stop:?} {run:?}");
            assert_eq!((stop.y0, stop.y1), (run.y0, run.y1));
            assert!(run.y1 <= 600.);
        }
    }

    #[test]
    fn the_title_and_the_footer_stay_while_the_content_scrolls() {
        let mut s = Stage::new(100, (900., 500.), ToolAxis::Vertical);
        let bounds = |s: &Stage| {
            let close = s.node(Role::Button, "Close details").bounds().unwrap();
            (close, s.node(Role::Button, "Delete").bounds().unwrap())
        };
        let before = bounds(&s);
        let panel = s.node(Role::Complementary, "Export").bounds().unwrap();
        assert_eq!((panel.width(), panel.x1), (DETAIL_PANEL_WIDTH_BASE as f64, 900.));
        assert!(before.1.y1 <= panel.y1);
        s.0.input.pointer = Some((800., 200.));
        s.0.input.scroll = 200.;
        s.frame();
        assert_eq!(bounds(&s), before);
        let close = before.0;
        s.click_at((close.x0 + close.x1) / 2., (close.y0 + close.y1) / 2.);
        assert_eq!(s.2.closed, 1);
        // The panel never gets wider than the room it has.
        assert_eq!(detail_panel_width(&SegalTheme::default().with_ui_scaling(200), 400.), 400.);
        assert_eq!(detail_panel_width(&SegalTheme::default(), 0.), 0.);
    }
}
