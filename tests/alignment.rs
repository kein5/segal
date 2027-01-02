//! Draw parts offscreen and measure where their ink lands.
//!
//! Layout tests compare rectangles, and a rectangle can be right while the mark inside it
//! is not: an icon 3 px left of its fill, a label 1.5 px below its dot. These tests read the
//! pixels instead. They draw with the catalog's embedded font at its scale, through CPUI's
//! software renderer, so every machine measures the same image.

use cpui::accesskit::Role;
use cpui::{App, Color, Context, FontSet, FontSpec, IconName, Offscreen, Rect, Ui};
use segal_cpui::cpui;
use segal_cpui::node_card::*;
use segal_cpui::*;

const FONT: &[u8] = include_bytes!("../assets/showcase-jp.otf");
/// Two device pixels per logical pixel, as in the catalog images.
const SCALE: f32 = 2.;
/// One device pixel in logical pixels. CPUI snaps baselines and icon strokes to the device
/// grid, so a centered mark cannot be held closer than this. The faults these tests were
/// written for were 3 and 6 device pixels.
const PIXEL: f32 = 1. / SCALE;

struct Stage<F>(F);

impl<F: FnMut(&mut Ui<'_>) + 'static> App for Stage<F> {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        (self.0)(ui);
    }
}

/// One frame's pixels and the bounds of its named controls, all in logical pixels.
struct Shot {
    width: usize,
    height: usize,
    pixels: Vec<[f32; 3]>,
    named: Vec<(Role, String, Rect)>,
}

fn rgb(color: Color) -> [f32; 3] {
    [color.r, color.g, color.b].map(|v| v * 255.)
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

fn draw(theme: SegalTheme, size: (f32, f32), ui: impl FnMut(&mut Ui<'_>) + 'static) -> Shot {
    let mut fonts = FontSet::default();
    fonts.ui = vec![FontSpec::Bytes(FONT)];
    fonts.mono = fonts.ui.clone();
    let mut target = Offscreen::with_fonts(size.0, size.1, SCALE, &fonts).unwrap();
    let mut ctx = Context::new(theme.to_cpui_theme());
    ctx.set_window_focused(true);
    let mut app = Stage(ui);
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }
    let shot = target.snapshot();
    let pixels = shot
        .pixels
        .iter()
        .map(|pixel| {
            let [_, r, g, b] = pixel.to_be_bytes();
            [r, g, b].map(f32::from)
        })
        .collect();
    let named = ctx
        .accessibility()
        .nodes
        .iter()
        .filter_map(|(_, node)| {
            let b = node.bounds()?;
            // Layout leaves float noise far below a device pixel. Keep it out of comparisons.
            let [x, y, w, h] = [b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0].map(|v| (v * 64.).round() as f32 / 64.);
            let rect = Rect::new(x, y, w, h);
            Some((node.role(), node.label()?.to_owned(), rect))
        })
        .collect();
    Shot { width: shot.width as usize, height: shot.height as usize, pixels, named }
}

fn center(rect: Rect) -> (f32, f32) {
    (rect.x + rect.w / 2., rect.y + rect.h / 2.)
}

impl Shot {
    fn bounds(&self, role: Role, label: &str) -> Rect {
        let found = self.named.iter().find(|(r, l, _)| *r == role && l == label);
        found.unwrap_or_else(|| panic!("no {role:?} named {label}")).2
    }

    /// The device pixels `area` covers.
    fn span(&self, area: Rect) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let edge = |v: f32, max: usize| ((v * SCALE).round().max(0.) as usize).min(max);
        (
            edge(area.x, self.width)..edge(area.x + area.w, self.width),
            edge(area.y, self.height)..edge(area.y + area.h, self.height),
        )
    }

    fn at(&self, x: usize, y: usize) -> [f32; 3] {
        self.pixels[y * self.width + x]
    }

    /// Bounds of the device pixels in `area` for which `ink` holds.
    fn extent(&self, area: Rect, ink: impl Fn([f32; 3]) -> bool) -> Rect {
        let (xs, ys) = self.span(area);
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        for y in ys {
            for x in xs.clone() {
                if ink(self.at(x, y)) {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                }
            }
        }
        assert!(x0 < x1 && y0 < y1, "nothing drawn in {area:?}");
        Rect::new(x0 as f32 / SCALE, y0 as f32 / SCALE, (x1 - x0) as f32 / SCALE, (y1 - y0) as f32 / SCALE)
    }

    /// Bounds of what is painted in exactly `color`. Antialiased edges are left out on every
    /// side alike, so the middle of a symmetric shape stays where it is.
    fn solid(&self, area: Rect, color: Color) -> Rect {
        let color = rgb(color);
        self.extent(area, |pixel| distance(pixel, color) < 3.)
    }

    /// The color most of `area` has: the ground a mark is drawn on.
    fn ground(&self, area: Rect) -> [f32; 3] {
        let (xs, ys) = self.span(area);
        let mut counts = std::collections::HashMap::new();
        for y in ys {
            for x in xs.clone() {
                *counts.entry(self.at(x, y).map(|v| v as u32)).or_insert(0usize) += 1;
            }
        }
        counts.into_iter().max_by_key(|&(_, count)| count).unwrap().0.map(|v| v as f32)
    }

    /// Bounds of the mark in `area`: the pixels at least halfway from the ground to the
    /// color farthest from it. Use an area that holds one mark on one ground.
    fn mark(&self, area: Rect) -> Rect {
        let ground = self.ground(area);
        let (xs, ys) = self.span(area);
        let mut ink = ground;
        for y in ys {
            for x in xs.clone() {
                if distance(self.at(x, y), ground) > distance(ink, ground) {
                    ink = self.at(x, y);
                }
            }
        }
        assert!(distance(ink, ground) > 24., "no mark stands out in {area:?}");
        self.extent(area, |pixel| covered(pixel, ground, ink) >= 0.5)
    }

    /// How many separate pieces the mark in `area` is drawn in.
    fn pieces(&self, area: Rect) -> usize {
        let ground = self.ground(area);
        let (xs, ys) = self.span(area);
        let ink = xs.clone().flat_map(|x| ys.clone().map(move |y| (x, y)));
        let ink = ink.map(|(x, y)| self.at(x, y)).max_by(|a, b| distance(*a, ground).total_cmp(&distance(*b, ground)));
        let ink = ink.unwrap();
        let mut open: std::collections::HashSet<(usize, usize)> = xs
            .clone()
            .flat_map(|x| ys.clone().map(move |y| (x, y)))
            .filter(|&(x, y)| covered(self.at(x, y), ground, ink) >= 0.5)
            .collect();
        let mut pieces = 0;
        while let Some(&start) = open.iter().next() {
            pieces += 1;
            let mut edge = vec![start];
            open.remove(&start);
            while let Some((x, y)) = edge.pop() {
                for (dx, dy) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let next = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                    if open.remove(&next) {
                        edge.push(next);
                    }
                }
            }
        }
        pieces
    }

    /// The radius of the top left corner of the shape that stands out from `ground` in
    /// `area`, with the shape's bounds.
    ///
    /// Each device row of the corner gives one point of the arc: its height below the top,
    /// and how much of the row is uncovered before the shape begins. A circle of radius r
    /// through a point x from the left and y from the top has r = x + y + sqrt(2xy).
    fn corner(&self, area: Rect, ground: Color) -> (Rect, f32) {
        let ground = rgb(ground);
        let shape = self.extent(area, |pixel| distance(pixel, ground) > 6.);
        let (xs, ys) = self.span(shape);
        // The edge color: the left edge at mid height, where no corner reaches.
        let edge = self.at(xs.start, (ys.start + ys.end) / 2);
        let mut radii = vec![];
        for (row, y) in ys.clone().enumerate() {
            let mut gap = 0.;
            for x in xs.start..xs.end.min(xs.start + (shape.h * SCALE) as usize) {
                let cover = covered(self.at(x, y), ground, edge);
                gap += 1. - cover;
                if cover > 0.99 {
                    break;
                }
            }
            let height = row as f32 + 0.5;
            // A nearly vertical piece of the arc gives a poor estimate.
            if gap < 1. {
                break;
            }
            radii.push(gap + height + (2. * gap * height).sqrt());
        }
        if radii.is_empty() {
            return (shape, 0.);
        }
        radii.sort_by(f32::total_cmp);
        (shape, radii[radii.len() / 2] / SCALE)
    }
}

/// How far `pixel` has moved from `ground` toward `ink`, from 0 to 1.
fn covered(pixel: [f32; 3], ground: [f32; 3], ink: [f32; 3]) -> f32 {
    let along: f32 = (0..3).map(|i| (pixel[i] - ground[i]) * (ink[i] - ground[i])).sum();
    let whole: f32 = (0..3).map(|i| (ink[i] - ground[i]).powi(2)).sum();
    (along / whole).clamp(0., 1.)
}

fn assert_close(what: &str, measured: f32, expected: f32) {
    assert!((measured - expected).abs() <= PIXEL, "{what}: measured {measured}, expected {expected}");
}

#[test]
fn every_icon_tool_centers_its_glyph_on_a_square_of_one_size() {
    for scaling in [100, 150] {
        let theme = SegalTheme::lilac().with_ui_scaling(scaling).with_reduced_motion(true);
        let mut search = true;
        let shot = draw(theme, (320., 120.), move |ui| {
            ui.column().fill().center().children(|ui| {
                ui.row().gap(6.).children(|ui| {
                    let mut tools = IconTools::default();
                    tools.toggle(ui, &theme, IconName::Search, "Search", &mut search);
                    tools.command(ui, IconName::Plus, "Add", None);
                    tools.command(ui, IconName::Undo, "Undo", None);
                    tools.command(ui, IconName::Redo, "Redo", Some("No changes to redo"));
                    tools.finish(ui);
                });
            });
        });
        let square = shot.bounds(Role::Button, "Add");
        assert_eq!(square.w, square.h, "a command is a square");
        for label in ["Search", "Add", "Undo", "Redo"] {
            let button = shot.bounds(Role::Button, label);
            let glyph = center(shot.mark(button));
            assert_close(&format!("{label} glyph x at {scaling}%"), glyph.0, center(button).0);
            assert_close(&format!("{label} glyph y at {scaling}%"), glyph.1, center(button).1);
            assert_eq!((button.w, button.h), (square.w, square.h), "{label} at {scaling}%");
        }
        // The selected fill is the square itself, so the glyph is centered on what is seen.
        let search = shot.bounds(Role::Button, "Search");
        let around = Rect::new(search.x - 4., search.y - 4., search.w + 8., search.h + 8.);
        let canvas = rgb(theme.palette.canvas);
        let fill = shot.extent(around, |pixel| distance(pixel, canvas) > 6.);
        assert_eq!((fill.x, fill.y, fill.w, fill.h), (search.x, search.y, search.w, search.h));
    }
}

#[test]
fn the_unread_dot_rests_on_the_bell() {
    for scaling in [100, 150] {
        let theme = SegalTheme::lilac().with_ui_scaling(scaling).with_reduced_motion(true);
        let pieces = |unread: bool| {
            let shot = draw(theme, (200., 140.), move |ui| {
                ui.column().fill().center().children(|ui| {
                    notification_button(ui, &theme, "Messages", unread, false, false);
                });
            });
            let button = shot.bounds(Role::Button, "Messages");
            shot.pieces(Rect::new(button.x - 8., button.y - 8., button.w + 16., button.h + 16.))
        };
        // A ghost button shows no box, so the dot must touch the bell to belong to it.
        // A dot adrift would be one more piece of ink than the bell alone.
        assert_eq!(pieces(true), pieces(false), "{scaling}%");
    }
}

/// A card whose every label is made of capitals with flat tops and feet, so the ink of a
/// line is exactly the band CPUI centers.
fn card(theme: SegalTheme, width: f32, selected: bool, resize_active: bool) -> Shot {
    let tile = Color::hex(0x00ffff);
    let height = card_height(1, 1);
    draw(theme, (width + 2. * PORT_OVERHANG + 24., height + 24.), move |ui| {
        ui.column().fill().p(12.).children(|ui| {
            let fonts = ui.font_system().clone();
            ui.canvas(width + 2. * PORT_OVERHANG, height).paint(|p| {
                let port = |label, color| CardPortSpec {
                    id: label,
                    label,
                    color,
                    state: PortVisualState::Normal,
                    multi: false,
                };
                let spec = CardFrameSpec {
                    width,
                    title: "TILE",
                    icon_color: tile,
                    confirmed: None,
                    toggle_on: true,
                    inactive_dimmed: false,
                    selected,
                    multi_selected: false,
                    hovered: true,
                    focused: false,
                    resize_active,
                    show_detail: true,
                    mark: ItemMark::Running,
                    turn: 0.0,
                    status_text: "LIFT",
                    level_meter: Some(1.),
                    in_ports: &[port("LEFT", PORT_AUDIO_COLOR)],
                    out_ports: &[port("EXIT", PORT_TEXT_COLOR)],
                    settings: None,
                };
                paint_card_frame(p, &fonts, &theme, &spec, CardFeedback::immediate(&spec), |p, (x, y), color| {
                    p.rect(Rect::new(x - 9., y - 9., 18., 18.), color);
                });
            });
        });
    })
}

#[test]
fn node_card_text_is_centered_on_the_shape_beside_it() {
    for scaling in [100, 150] {
        let theme = SegalTheme::lilac().with_ui_scaling(scaling).with_reduced_motion(true);
        let width = 260.;
        let shot = card(theme, width, true, false);
        // The canvas sits 12 px inside the window, and the card body one overhang further in.
        let (left, top) = (12. + PORT_OVERHANG, 12.);
        let area = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::new(left + x0, top + y0, x1 - x0, y1 - y0);
        let at = |what: &str| format!("{what} at {scaling}%");
        let toggle_x = width - 12. - TOGGLE_W;

        // Header: the icon, the title and the switch share one line in the 40 px band.
        let icon = center(shot.solid(area(0., 0., TITLE_X, CARD_HEADER_HEIGHT), Color::hex(0x00ffff)));
        let title = center(shot.mark(area(TITLE_X, 4., toggle_x - 8., CARD_HEADER_HEIGHT - 4.)));
        let switch = area(toggle_x - 2., 4., toggle_x + TOGGLE_W + 2., CARD_HEADER_HEIGHT - 4.);
        let track = shot.solid(switch, theme.palette.primary);
        assert_close(&at("icon y"), icon.1, top + HEADER_CENTER_Y);
        assert_close(&at("title y"), title.1, top + HEADER_CENTER_Y);
        assert_close(&at("switch y"), center(track).1, top + HEADER_CENTER_Y);

        // Ports: each label sits on the line through its circle.
        let (_, port_y) = port_center_at(width, PortDirection::In, 0);
        let (y0, y1) = (port_y - PORT_ROW_HEIGHT / 2., port_y + PORT_ROW_HEIGHT / 2.);
        let input = center(shot.solid(area(-PORT_OVERHANG, y0, 9., y1), PORT_AUDIO_COLOR));
        let output = center(shot.solid(area(width - 9., y0, width + PORT_OVERHANG, y1), PORT_TEXT_COLOR));
        let left_label = center(shot.mark(area(12., y0, width / 2., y1)));
        let right_label = center(shot.mark(area(width / 2., y0, width - 12., y1)));
        assert_close(&at("input port x"), input.0, left);
        assert_close(&at("output port x"), output.0, left + width);
        for (what, y) in [("input port", input.1), ("output port", output.1)] {
            assert_close(&at(what), y, top + port_y);
        }
        assert_close(&at("input label y"), left_label.1, top + port_y);
        assert_close(&at("output label y"), right_label.1, top + port_y);

        // Foot (32 px): the state mark, the status text and the level meter share one line.
        let foot_top = card_height(1, 1) - CARD_FOOT_HEIGHT;
        let foot_center = foot_top + CARD_FOOT_HEIGHT * 0.5;
        let (y0, y1) = (foot_top + 2., card_height(1, 1) - 2.);
        let symbol = center(shot.solid(area(8., y0, 30., y1), theme.palette.success));
        let status = center(shot.mark(area(STATUS_TEXT_X, y0, width - 46., y1)));
        let meter = center(shot.solid(area(width - 42., y0, width - 10., y1), theme.palette.success));
        assert_close(&at("status symbol y"), symbol.1, top + foot_center);
        assert_close(&at("status text y"), status.1, top + foot_center);
        assert_close(&at("level meter y"), meter.1, top + foot_center);
    }
}

#[test]
fn the_resize_grip_is_drawn_where_a_press_starts_the_drag() {
    let theme = SegalTheme::lilac().with_reduced_motion(true);
    for width in [220., 260., 400.] {
        for (active, color) in [(false, theme.palette.secondary_text), (true, theme.palette.focus)] {
            // An unselected card: nothing else in the strip has the grip's color.
            let shot = card(theme, width, false, active);
            let (left, top) = (12. + PORT_OVERHANG, 12.);
            let strip = Rect::new(left + width - RESIZE_REACH, top, 2. * RESIZE_REACH, RESIZE_BOTTOM);
            let grip = shot.solid(strip, color);
            let (x, y) = center(grip);
            assert_close("grip x", x, left + width - 3.5);
            assert_close("grip y", y, top + RESIZE_BOTTOM / 2.);
            // Every pixel of the grip takes the drag.
            for (px, py) in [(grip.x, grip.y), (grip.x + grip.w, grip.y + grip.h), (x, y)] {
                assert_eq!(hit_test_at(width, px - left, py - top, 1, 1), CardHitZone::Resize);
            }
            assert!(active == (grip.w > RESIZE_GRIP_W), "the grip widens only while it is grabbed");
        }
    }
}

/// Parts one line high, each alone in a 300 px column, with the corner radius they should have.
/// A closed accordion is the one exception: it is a container, and it keeps the group radius
/// so the body it opens has the same corners as the bar. Change this table with the decision.
#[test]
fn parts_of_the_same_height_share_the_control_radius() {
    let theme = SegalTheme::lilac().with_reduced_motion(true);
    let control = theme.radii.control;
    type Part = (&'static str, f32, fn(&mut Ui<'_>, &SegalTheme));
    let parts: [Part; 6] = [
        ("input", control, |ui, theme| {
            let mut name = String::new();
            input(ui, theme, "Enter a name", &mut name, EditMode::Editable);
        }),
        ("combobox", control, |ui, theme| {
            let mut language = 0;
            combobox(ui, theme, "Language", "Select language", &mut language, &[(0, "English"), (1, "Japanese")]);
        }),
        ("settings command", control, |ui, theme| {
            settings_command(ui, theme, "Find a setting", &[(0, "Audio"), (1, "Display")]);
        }),
        ("outline button", control, |ui, _| {
            ui.button("Cancel").outline().w_fill();
        }),
        ("primary button", control, |ui, _| {
            ui.button("Save changes").primary().w_fill();
        }),
        ("closed accordion", theme.radii.group, |ui, theme| {
            let mut open = false;
            fold(ui, theme, "Audio settings", &mut open, |ui| {
                ui.text("Input device");
            });
        }),
    ];
    for (name, expected, part) in parts {
        let shot = draw(theme, (300., 144.), move |ui| {
            ui.column().fill().p(24.).children(|ui| part(ui, &theme));
        });
        let (shape, radius) = shot.corner(Rect::new(0., 0., 300., 144.), theme.palette.canvas);
        assert_eq!(shape.h, 40., "{name} is one control high");
        assert_close(&format!("{name} radius"), radius, expected);
    }
}

#[test]
fn all_badge_variants_share_the_group_corner_radius() {
    let theme = SegalTheme::lilac().with_reduced_motion(true);
    type BadgePart = (&'static str, fn(&mut Ui<'_>, &SegalTheme));
    let parts: [BadgePart; 5] = [
        ("badge neutral", |ui, theme| {
            badge(ui, theme, "Draft", BadgeStyle::Neutral, None);
        }),
        ("badge brand", |ui, theme| {
            badge(ui, theme, "12", BadgeStyle::Brand, None);
        }),
        ("badge state", |ui, theme| {
            badge(ui, theme, "Online", BadgeStyle::State(ReadoutTone::Active), None);
        }),
        ("status_badge", |ui, theme| {
            status_badge(ui, theme, ReadoutTone::Active, "Online");
        }),
        ("state_chip", |ui, theme| {
            state_chip(ui, theme, "Online", ReadoutTone::Active);
        }),
    ];
    for (name, part) in parts {
        let shot = draw(theme, (240., 96.), move |ui| {
            ui.column().fill().center().children(|ui| part(ui, &theme));
        });
        let (shape, radius) = shot.corner(Rect::new(0., 0., 240., 96.), theme.palette.canvas);
        // Radii larger than half the pill height clamp to a full pill arc (shape.h / 2).
        let expected = theme.radii.group.min(shape.h / 2.0);
        assert_close(&format!("{name} radius"), radius, expected);
    }
}
