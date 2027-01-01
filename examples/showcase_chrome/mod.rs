//! Compose the showcase chrome in Segal. The browser uses the measured rectangles
//! for selectable text, native links, IME input and separately focused live canvases.
use cpui::{App, Context, Offscreen, Rect, Style, Ui};
use segal_cpui::cpui;
use segal_cpui::*;

#[derive(Default)]
struct Slots(Vec<f32>);

impl Slots {
    fn push(&mut self, r: Rect) {
        self.0.extend([r.x, r.y, r.w, r.h]);
    }
    fn place(&mut self, ui: &mut Ui<'_>, style: Style) {
        self.push(ui.container(style).children_with_response(|_| {}).1.rect());
    }
}

struct Frame {
    kind: String,
    theme: SegalTheme,
    active: usize,
    choice: usize,
    slots: Slots,
    bar: TitleBarState,
}

fn rail(ui: &mut Ui<'_>, theme: &SegalTheme, slots: &mut Slots, active: usize, home: bool) {
    let count = if home { 5 } else { 8 };
    let width = if home && ui.window_size().0 >= 960. { 224. } else { ui.window_size().0 - 2. };
    sidebar(ui, theme, "Navigation", width, |ui| {
        let mut current = active;
        ui.column().w_fill().gap(2.).children(|ui| {
            slots.place(ui, Style::row().w_fill().h(27));
            for i in 0..count {
                slots.push(sidebar_item(ui, theme, &mut current, i, " ", None).rect());
            }
        });
        separator(ui, theme);
        slots.place(ui, Style::row().w_fill().h(22));
        if home {
            ui.column().w_fill().gap(6.).children(|ui| {
                for presets in ALL_PRESETS.chunks(3) {
                    ui.row().w_fill().gap(6.).children(|ui| {
                        for preset in presets {
                            let colors = SegalTheme::from_colors(preset.colors).palette;
                            let selected =
                                colors.canvas == theme.palette.canvas && colors.primary == theme.palette.primary;
                            let fill = if selected { theme.palette.selected } else { theme.palette.surface };
                            let border = if selected { theme.palette.primary } else { theme.palette.border };
                            let tile = ui
                                .column()
                                .w_fill()
                                .h(39)
                                .p(5)
                                .rounded(theme.radii.control)
                                .bg(fill)
                                .border(1., border);
                            let (_, response) = tile.children_with_response(|ui| {
                                ui.row().w_fill().h(10).rounded(2).overflow_hidden().children(|ui| {
                                    ui.column().fill().bg(colors.canvas).children(|_| {});
                                    ui.column().w(17).h_fill().bg(colors.primary).children(|_| {});
                                });
                            });
                            slots.push(response.rect());
                        }
                        for _ in presets.len()..3 {
                            ui.column().w_fill().children(|_| {});
                        }
                    });
                }
            });
        } else {
            for key in ["/", "Ctrl K", "Esc"] {
                ui.row().w_fill().items_center().children(|ui| {
                    slots.place(ui, Style::row().w_fill().h(22));
                    kbd(ui, theme, &[key]);
                });
            }
        }
    });
}

fn workbench(ui: &mut Ui<'_>, f: &mut Frame) {
    let t = &f.theme;
    let width = ui.window_size().0;
    let narrow = width < 960.;
    let config = TitleBarConfig {
        title: "SEGAL Live Workbench",
        workspace_top_padding: 0.,
        icon: None,
        labels: TitleBarLabels { minimize: "Minimize", maximize: "Maximize", close: "Close" },
        native_pointer: None,
        corner_radius: t.radii.group,
    };
    let slots = &mut f.slots;
    let bar = TitleBarMetrics::new(t, width, false, 1.);
    for i in [3., 2., 1.] {
        slots.push(Rect::new(
            width - bar.frame_inset - i * bar.button_width,
            bar.frame_inset,
            bar.button_width,
            bar.bar_height,
        ));
    }
    window_frame(ui, t, config, &mut f.bar, |ui| {
        if narrow {
            ui.row().w_fill().h(46).p(6).children(|ui| {
                slots.place(ui, Style::row().fill());
            });
        }
        ui.row().fill().children(|ui| {
            if !narrow || f.choice == 0 {
                rail(ui, t, slots, f.active, true);
                if !narrow {
                    vertical_separator(ui, t);
                }
            }
            if !narrow || f.choice == 1 {
                slots.place(ui, Style::column().fill());
            }
            if !narrow || f.choice == 2 {
                if !narrow {
                    vertical_separator(ui, t);
                }
                let panel = Style::column().h_fill().bg(t.palette.rail);
                let panel = if narrow { panel.w_fill() } else { panel.w((width * 0.24).clamp(280., 345.)) };
                ui.container(t.panel_background(panel)).children(|ui| {
                    slots.place(ui, Style::row().w_fill().h(48));
                    separator(ui, t);
                    slots.place(ui, t.panel_background(Style::column().fill().bg(t.palette.canvas)));
                    separator(ui, t);
                    slots.place(ui, Style::row().w_fill().h(90).bg(t.palette.surface));
                });
            }
        });
        bottom_bar(
            ui,
            t,
            "Session",
            |ui| {
                slots.place(ui, Style::row().w_fill().h(32));
            },
            |_| {},
        );
    });
}

impl App for Frame {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.slots.0.clear();
        let t = &self.theme;
        let p = t.palette;
        let s = &mut self.slots;
        match self.kind.as_str() {
            "workbench" => workbench(ui, self),
            "categories" => rail(ui, t, s, self.active, false),
            "preview" => {
                let height = self.active as f32;
                preview_card(
                    ui,
                    t,
                    "Example",
                    height,
                    |ui| ui.column().fill().children(|_| {}),
                    |ui| {
                        ui.column().fill().children(|_| {});
                        ui.row().w_fill().h(26).bg(p.rail).rounded(t.radii.small).border(1., p.border).children(|_| {});
                    },
                );
            }
            "format-tabs" => {
                // Equal blank labels reserve space for the browser's selectable text.
                let labels = [(0, "              "), (1, "              ")];
                let bar = tabs(ui, t, "Copy format", &mut self.active, &labels).rect();
                for i in 0..2 {
                    s.push(Rect { x: bar.x + i as f32 * bar.w / 2., w: bar.w / 2., ..bar });
                }
            }
            "segments" | "code-style" => {
                // The workbench header already uses the regular segment track color.
                let mut track = *t;
                if self.kind == "code-style" {
                    track.palette.rail = p.border;
                    if !p.is_light() {
                        track.palette.surface_elevated = p.rail;
                    }
                }
                let entries: Vec<_> = (0..self.choice).map(|i| Segment::new(i, " ")).collect();
                segmented(ui, &track, "Options", &mut self.active, &entries, true);
            }
            "primary" => {
                ui.button(" ").w_fill().small().primary();
            }
            "button" => {
                ui.button(" ").w_fill().small().outline();
            }
            "search" => {
                search_field(ui, t, &mut String::new(), " ", Some("/"));
            }
            "metrics" | "surface" | "code" | "grid" => {
                let bg = if self.kind == "code" { p.rail } else { p.surface };
                let radius = if self.kind == "grid" { t.radii.group } else { t.radii.control };
                let style = Style::column().fill().bg(bg).rounded(radius).border(1., p.border).overflow_hidden();
                group(ui, t.panel_background(style), "Panel", |ui| {
                    if self.kind == "grid" {
                        let columns = self.choice;
                        for row in 0..4 / columns {
                            if row > 0 {
                                separator(ui, t);
                            }
                            ui.row().fill().children(|ui| {
                                for col in 0..columns {
                                    if col > 0 {
                                        vertical_separator(ui, t);
                                    }
                                    s.place(ui, Style::column().fill());
                                }
                            });
                        }
                    }
                });
            }
            _ => {}
        }
    }
}

pub(super) fn render(
    kind: &str,
    theme: SegalTheme,
    width: u32,
    height: u32,
    active: usize,
    choice: usize,
) -> Option<(Vec<u32>, Vec<f32>)> {
    if width == 0
        || height == 0
        || width > 4096
        || height > 4096
        || (kind == "grid" && !matches!(choice, 1 | 2))
        || (kind == "segments" && !(1..=8).contains(&choice))
        || (kind == "code-style" && choice != 2)
    {
        return None;
    }
    let theme = theme.with_reduced_motion(true);
    let mut ctx = Context::new(theme.to_cpui_theme());
    ctx.set_window_focused(true);
    let mut frame =
        Frame { kind: kind.into(), theme, active, choice, slots: Slots::default(), bar: TitleBarState::default() };
    let mut target = Offscreen::with_fonts(width as f32, height as f32, 1., &super::fonts()).ok()?.with_threads(1);
    for _ in 0..3 {
        ctx.frame(&mut target, &mut frame);
    }
    Some((target.snapshot().pixels.clone(), frame.slots.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_use_the_requested_preview_height_in_every_theme() {
        for preset in ALL_PRESETS {
            let theme = SegalTheme::from_colors(preset.colors);
            for height in [112, 168] {
                let (pixels, _) = render("preview", theme, 320, height + 76, height as usize, 0).unwrap();
                let center = |y: u32| pixels[(y * 320 + 160) as usize];
                assert_eq!(center(20), center(height - 2));
                assert_ne!(center(20), center(height + 12));
            }
        }
    }

    #[test]
    fn glass_repaints_panels_without_moving_browser_controls() {
        let theme = SegalTheme::default();
        for (kind, width, height, active, choice) in [
            ("workbench", 1320, 616, 0, 1),
            ("workbench", 292, 560, 0, 2),
            ("categories", 208, 536, 0, 0),
            ("preview", 320, 220, 144, 0),
            ("grid", 960, 680, 0, 2),
            ("code", 320, 238, 0, 0),
        ] {
            let frame = |glass| render(kind, theme.with_glass(glass), width, height, active, choice).unwrap();
            let (plain, slots) = frame(false);
            let (tinted, glass_slots) = frame(true);
            assert_eq!(slots, glass_slots, "{kind}");
            let changed = plain.iter().zip(tinted).filter(|(a, b)| **a != *b).count();
            assert!(changed > plain.len() / 10, "{kind}: {changed} pixels");
        }
    }

    #[test]
    fn code_style_has_one_track_behind_both_options() {
        for id in ["graphite", "paper"] {
            let theme = SegalTheme::for_setting(id, "#123456", "#abcdef");
            let pixels = |active| render("code-style", theme, 180, 32, active, 2).unwrap().0;
            let (left, right) = (pixels(0), pixels(1));
            let (a, b) = (16 * 180 + 40, 16 * 180 + 140);
            assert_eq!(left[a], right[b]);
            assert_eq!(left[b], right[a]);
            assert_ne!(left[a], left[b]);
            let normal = render("segments", theme, 180, 32, 0, 2).unwrap().0;
            assert_ne!(left[b], normal[b]);
        }
    }

    #[test]
    fn browser_slots_follow_the_segal_layout() {
        for (kind, w, h, choice, n) in [
            ("workbench", 1320, 616, 1, 15 + ALL_PRESETS.len()),
            ("workbench", 292, 616, 0, 12 + ALL_PRESETS.len()),
            ("workbench", 292, 326, 1, 6),
            ("workbench", 292, 560, 2, 8),
            ("categories", 208, 536, 0, 13),
            ("grid", 1200, 680, 2, 4),
            ("grid", 300, 1420, 1, 4),
        ] {
            let (_, rects) = render(kind, SegalTheme::default(), w, h, 0, choice).unwrap();
            assert_eq!(rects.len(), n * 4);
            for r in rects.as_chunks::<4>().0 {
                assert!(
                    r[2] > 0. && r[3] > 0. && r[0] + r[2] <= w as f32 + 1. && r[1] + r[3] <= h as f32 + 1.,
                    "{r:?}"
                );
            }
        }
    }
}
