//! Regenerate the static showcase with cargo run --locked --example showcase.
//!
//! The images must not depend on the machine that draws them: CI regenerates them and fails
//! when a committed file differs. So the native run draws every sample with the font the
//! web build embeds, at a fixed size and scale, into CPUI's software renderer.
#[cfg(not(target_arch = "wasm32"))]
use std::{fmt::Write, fs, path::Path};

use cpui::{App, IconName, Ui};
#[cfg(not(target_arch = "wasm32"))]
use cpui::{Bitmap, ClipboardImage, Context, Offscreen};
use segal_cpui::*;

/// A Noto Sans CJK JP Regular subset, the font the web build embeds. The native images draw
/// interface and monospaced text with it and nothing else.
const FONT: &[u8] = include_bytes!("../assets/showcase-jp.otf");

#[cfg(not(target_arch = "wasm32"))]
fn fonts() -> cpui::FontSet {
    let mut fonts = cpui::FontSet::default();
    fonts.ui = vec![cpui::FontSpec::Bytes(FONT)];
    fonts.mono = fonts.ui.clone();
    fonts
}

type Draw = fn(&mut Ui<'_>, &SegalTheme);
struct Sample(Draw, SegalTheme, f32);

/// The column a sample is drawn in, 16 px inside the 300 px image on both sides. A part that
/// fills its container is this wide, and a smaller part sits in the middle.
///
/// Two samples show what a part does only when it has room, so they get the room: a toggle row
/// keeps its label beside the switch from 280 px, and the search field shows its shortcut from
/// 298 px, which leaves it no margin in a 300 px image.
fn column(id: &str) -> f32 {
    match id {
        "toggle-row" => 284.,
        "search" => 300.,
        _ => 268.,
    }
}

/// The height of a sample's image. A sample fits in 144 px unless it shows a part of a graph
/// screen that is taller by nature, and then it gets as much as the part needs.
#[cfg(not(target_arch = "wasm32"))]
fn height(id: &str) -> f32 {
    match id {
        "graph-canvas" => 200.,
        "node-card-settings" => 272.,
        "tool-panel" => 212.,
        "detail-panel" => 336.,
        "command-list" => 336.,
        _ => 144.,
    }
}

impl App for Sample {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        #[cfg(target_arch = "wasm32")]
        web::apply_theme(ui, &mut self.1);
        ui.column().fill().center().children(|ui| {
            ui.column().w(self.2).items_center().children(|ui| (self.0)(ui, &self.1));
        });
    }
}

// Lilac was the default when its images were first published at the root. They stay there, so a
// shared link still shows the picture it was shared for.
#[cfg(not(target_arch = "wasm32"))]
fn directory(preset: ThemePreset) -> &'static str {
    if preset.id == "dark_plum" { "" } else { preset.id }
}

#[cfg(not(target_arch = "wasm32"))]
fn render(out: &Path, preset: ThemePreset, id: &str, draw: Draw) {
    let theme = SegalTheme::from_colors(preset.colors)
        .with_reduced_motion(matches!(id, "spinner" | "skeleton" | "bottom-bar" | "state-mark" | "working-field"));
    let mut app = Sample(draw, theme, column(id));
    let mut ctx = Context::new(theme.to_cpui_theme());
    // One thread and explicit hinting, so neither the number of cores nor the platform's
    // default can change a pixel.
    let mut target = Offscreen::with_fonts(300., height(id), 2., &fonts()).unwrap().with_threads(1).with_hinting(true);
    if matches!(id, "tooltip" | "command-list") {
        // Settle the focus ring at the same instant on every run.
        let start = std::time::Instant::now();
        ctx.input.time = Some(start);
        ctx.set_window_focused(true);
        ctx.frame(&mut target, &mut app);
        // The command list takes the keyboard by itself.
        if id == "tooltip" {
            ctx.input.keys.push(cpui::Key::Tab);
        }
        ctx.input.time = Some(start + std::time::Duration::from_millis(16));
        ctx.frame(&mut target, &mut app);
        // Advance in frame-sized steps because CPUI caps the animation delta.
        for frame in 2..=20 {
            ctx.input.time = Some(start + std::time::Duration::from_millis(frame * 16));
            ctx.frame(&mut target, &mut app);
        }
    }
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }
    let shot = target.snapshot();
    let rgba: Vec<_> = shot
        .pixels
        .iter()
        .flat_map(|&pixel| {
            let [_, r, g, b] = pixel.to_be_bytes();
            [r, g, b, 255]
        })
        .collect();
    let bitmap = Bitmap::from_rgba(shot.width, shot.height, rgba).unwrap();
    let image = ClipboardImage::from_bitmap(&bitmap).unwrap();
    fs::write(out.join(directory(preset)).join(format!("{id}.png")), image.png()).unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
fn hex(c: cpui::Color) -> String {
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("showcase");
    let theme = SegalTheme::default();
    for preset in PRESETS {
        fs::create_dir_all(out.join(directory(preset))).unwrap();
    }
    let mut data = String::from("// Generated by examples/showcase.rs\nconst components = [\n");
    samples(|id, name, purpose, draw, code| {
        for preset in PRESETS {
            render(&out, preset, id, draw);
        }
        // The page assumes 144 px, so only a taller image says its height.
        let tall = if height(id) == 144. { String::new() } else { format!(",{}", height(id)) };
        writeln!(data, "[{id:?},{name:?},{purpose:?},{code:?}{tall}],").unwrap();
    });
    data.push_str("];\nconst themes = [\n");
    for preset in PRESETS {
        let p = SegalTheme::from_colors(preset.colors).palette;
        let dir = directory(preset);
        let path = if dir.is_empty() { String::new() } else { format!("{dir}/") };
        writeln!(
            data,
            "{{id:{:?},name:{:?},path:{path:?},canvas:{:?},primary:{:?},colors:[",
            preset.id,
            preset.name(),
            hex(p.canvas),
            hex(p.primary)
        )
        .unwrap();
        for step in Step::ALL {
            writeln!(data, "[{},{:?},{:?}],", step.number(), hex(p.brand.get(step)), hex(p.neutral.get(step))).unwrap();
        }
        data.push_str("]},\n");
    }
    data.push_str("];\nconst tokens = {\n");
    macro_rules! group {
        ($name:literal, $set:ident, $($field:ident),+) => {{
            write!(data, "{}:{{", $name).unwrap();
            $(write!(data, "{}:{},", stringify!($field), theme.$set.$field).unwrap();)+
            data.push_str("},\n");
        }};
    }
    group!("Spacing", spacing, xsmall, small, medium, large, section);
    group!("Radii", radii, hairline, small, control, group, dialog);
    group!("Typography", typography, description, readout, body, subheading, body_large, title, heading, display);
    data.push_str("};\nconst motion = [\n");
    for preset in MotionPreset::ALL {
        write!(data, "[\"{preset:?}\",{:?}", preset.intent()).unwrap();
        for reduced in [false, true] {
            let spec = theme.with_reduced_motion(reduced).motion.preset(preset);
            write!(data, ",[{},\"{:?}\",[", spec.duration_ms, spec.playback).unwrap();
            for i in 0..=40 {
                let v = spec.sample(i as f32 / 40.);
                write!(data, "[{:.4},{:.4},{:.2}],", v.opacity, v.scale, v.offset_x).unwrap();
            }
            data.push_str("]]");
        }
        data.push_str("],\n");
    }
    data.push_str("];\n");
    fs::write(out.join("samples.js"), data).unwrap();
}

fn samples(mut register: impl FnMut(&str, &str, &str, Draw, &str)) {
    macro_rules! sample {
        ($id:literal, $name:literal, $purpose:literal, |$ui:ident, $theme:ident| $body:block) => {{
            let code = stringify!($body).trim_matches(['{', '}']).trim();
            register($id, $name, $purpose, |$ui, $theme| $body, code);
        }};
    }

    sample!("buttons", "Buttons", "Trigger an action with a text label or a compact icon.", |ui, _theme| {
        ui.row().gap(8).children(|ui| {
            ui.button("Save changes").primary();
            ui.button("Cancel").outline();
            round_action(ui, IconName::Plus, "Add", false);
        });
    });
    sample!("badge", "Status badge", "Show the current connection state in a few words.", |ui, theme| {
        ui.row().gap(theme.spacing.small).children(|ui| {
            status_badge(ui, theme, ReadoutTone::Active, "Online");
            status_badge(ui, theme, ReadoutTone::Warning, "Retrying");
            status_badge(ui, theme, ReadoutTone::Failed, "Offline");
        });
    });
    sample!("alert", "Status alert", "Explain a failure and the next step.", |ui, theme| {
        status_alert(ui, theme, ReadoutTone::Failed, "Connection failed", "Check your network and try again.");
    });
    sample!("search", "Search field", "Find conversations and show the assigned shortcut.", |ui, theme| {
        let mut query = ui.local("query", String::new);
        search_field(ui, theme, &mut query, "Search messages", Some("Ctrl K"));
        ui.local_mut("query", String::new, |value| *value = query);
    });
    sample!("items", "Item list", "Select, toggle or reorder items independently.", |ui, theme| {
        let init = || (ItemList::default(), 1, [(1, "Notes", true), (2, "Photos", false)]);
        let (mut list, mut selected, mut items) = ui.local_mut("items", init, |state| std::mem::replace(state, init()));
        // Secondary click, long press and Shift+F10 open the row's menu, so no button is drawn.
        list.context_actions();
        let rows = items.map(|(id, name, on)| ItemRow {
            id,
            name,
            on,
            detail: if on { "On" } else { "Off" },
            busy: false,
            toggle_disabled_reason: None,
            commands: &[],
        });
        let labels = ItemLabels {
            open: "Open",
            selected: "Selected",
            pending: "Saving",
            menu: "Actions (Shift+F10)",
            reorder: "Reorder",
            moving: "Move with arrows, Enter to finish, Esc to cancel",
        };
        ui.column().w_fill().h(104).children(|ui| {
            match list.show::<()>(ui, theme, &rows, Some(selected), false, labels) {
                Some(ItemEvent::Select(id)) => selected = id,
                Some(ItemEvent::Toggle { id, on }) => {
                    if let Some(item) = items.iter_mut().find(|item| item.0 == id) {
                        item.2 = on;
                    }
                    list.finish_toggle(id);
                }
                Some(ItemEvent::Move { .. }) => items.swap(0, 1),
                _ => {}
            }
        });
        ui.local_mut("items", init, |state| *state = (list, selected, items));
    });
    sample!("status-card", "Status card", "Keep an action beside the current status.", |ui, theme| {
        let paused = ui.local("paused", || false);
        let card = StatusCard {
            title: "Sync",
            lines: &[],
            fallback: StatusLine { icon: IconName::Folder, text: if paused { "Paused" } else { "Shared folder" } },
            alert: paused,
            action: !paused,
            label: if paused { "Resume" } else { "Pause" },
            action_icon: if paused { IconName::RotateCcw } else { IconName::Pause },
            destructive: false,
        };
        if let Some(next) = card.show(ui, theme, false, |p, i, r, c| p.icon(i, r, c)) {
            ui.local_mut("paused", || false, |value| *value = next);
        }
    });
    sample!("switch", "Switch", "Turn a setting on or off immediately.", |ui, theme| {
        let mut enabled = ui.local("enabled", || true);
        scaled_switch(ui, theme, &mut enabled, "Live captions", SwitchOptions::default());
        ui.local_mut("enabled", || true, |value| *value = enabled);
    });
    sample!("slider", "Slider", "Adjust a value within a range.", |ui, theme| {
        let mut volume = ui.local("volume", || 65);
        ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
            ui.text(format!("Volume · {volume}%"));
            slider(ui, theme, "Volume", &mut volume, 0..=100, Some(5), false);
        });
        ui.local_mut("volume", || 65, |value| *value = volume);
    });
    sample!("radio-group", "Radio group", "Choose one option from a set.", |ui, theme| {
        let mut selected = ui.local("alert-filter", || "mentions");
        let choices = [("all", "All", false), ("mentions", "Mentions", false), ("none", "None", true)];
        radio_group(ui, theme, "Alerts", &mut selected, &choices, RadioLayout::Horizontal);
        ui.local_mut("alert-filter", || "mentions", |value| *value = selected);
    });
    sample!("checkbox", "Checkbox", "Toggle one item or select a whole list.", |ui, theme| {
        let mut items = ui.local("items", || [true, false]);
        ui.column().gap(theme.spacing.small).children(|ui| {
            let mut all = items.iter().all(|v| *v);
            let mixed = !all && items.iter().any(|v| *v);
            if checkbox(ui, theme, "Select all", &mut all, mixed, false).changed() {
                items.fill(all);
            }
            for (item, label) in items.iter_mut().zip(["Audio", "Video"]) {
                checkbox(ui, theme, label, item, false, false);
            }
        });
        ui.local_mut("items", || [true, false], |value| *value = items);
    });
    sample!("kbd", "Kbd", "Display a single key or a keyboard shortcut.", |ui, theme| {
        ui.row().items_center().gap(theme.spacing.large).children(|ui| {
            kbd(ui, theme, &["Esc"]);
            kbd(ui, theme, &["Ctrl", "Shift", "P"]);
        });
    });
    sample!("textarea", "Textarea", "Edit several lines of text.", |ui, theme| {
        let mut notes = ui.local("notes", || String::from("Meeting notes\nReview the transcript."));
        textarea(ui, theme, "Notes", &mut notes, 3, EditMode::Editable);
        ui.local_mut("notes", || String::from("Meeting notes\nReview the transcript."), |value| *value = notes);
    });
    sample!("input", "Input", "Enter a single line of text.", |ui, theme| {
        let mut name = ui.local("name", String::new);
        ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
            ui.text("Display name");
            input(ui, theme, "Enter a name", &mut name, EditMode::Editable);
        });
        ui.local_mut("name", String::new, |value| *value = name);
    });
    sample!("spinner", "Spinner", "Show that work is in progress without a percentage.", |ui, theme| {
        ui.row().items_center().gap(theme.spacing.large).children(|ui| {
            for size in [SpinnerSize::Small, SpinnerSize::Medium, SpinnerSize::Large] {
                spinner(ui, theme, "Loading", size);
            }
        });
    });
    sample!("skeleton", "Skeleton", "Reserve space for content while it loads.", |ui, theme| {
        ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
            ui.row().w_fill().items_center().gap(theme.spacing.small).children(|ui| {
                skeleton(ui, theme, "Profile", SkeletonShape::Circle(36.));
                skeleton(ui, theme, "Name", SkeletonShape::Line);
            });
            skeleton(ui, theme, "Details", SkeletonShape::Card(52.));
        });
    });
    sample!("tooltip", "Tooltip", "Explain a control on hover or keyboard focus.", |ui, theme| {
        let button = ui.button("Archive").outline().response();
        tooltip(ui, theme, &button, "Move to archive");
    });
    sample!("avatar", "Avatar", "Show a profile image or initials.", |ui, theme| {
        let image = cpui::Bitmap::from_rgba(
            2,
            2,
            vec![53, 70, 158, 255, 104, 202, 198, 255, 235, 160, 124, 255, 155, 92, 190, 255],
        )
        .unwrap();
        ui.row().items_center().gap(theme.spacing.medium).children(|ui| {
            avatar(ui, theme, "Mika Tan", None, AvatarSize::Small);
            avatar(ui, theme, "Studio", Some(&image), AvatarSize::Medium);
            avatar(ui, theme, "Kei", None, AvatarSize::Large);
        });
    });
    sample!("table", "Table", "Compare rows and inspect their status.", |ui, theme| {
        let mut selected = ui.local("service-row", || Some(0));
        let columns = [cpui::TableColumn::new("Service"), cpui::TableColumn::new("Status")];
        let rows = [("Audio", ReadoutTone::Active, "Ready"), ("Video", ReadoutTone::Warning, "Retry")];
        table(ui, theme, &columns, rows.len(), &mut selected, |row, i| {
            let (name, tone, state) = rows[i];
            row.text(name);
            row.cell(|ui| status_badge(ui, theme, tone, state));
        });
        ui.local_mut("service-row", || Some(0), |value| *value = selected);
    });
    sample!("tabs", "Tabs", "Switch between related views in place.", |ui, theme| {
        let mut page = ui.local("settings-tab", || 0);
        let pages = [(0, "Overview"), (1, "Audio"), (2, "Display")];
        tabs(ui, theme, "Settings", &mut page, &pages);
        ui.local_mut("settings-tab", || 0, |value| *value = page);
    });
    sample!("message", "Message bubble", "Pair a speaker’s words with their translation.", |ui, theme| {
        message_bubble(ui, theme, "Mika", "10:24", "See you tomorrow!", &["À demain !"], false);
    });
    sample!("history", "Message history", "Page through messages and return to live updates.", |ui, theme| {
        // The scroller fills its container, so the caller bounds the height: two whole lines
        // above the buttons, with the earlier ones a page up.
        ui.column().w_fill().h(106).children(|ui| {
            message_scroller(ui, theme, "chat", ["Older", "Newer", "Latest"], |ui| {
                for line in ["Mika · Ready?", "Ren · Yes!", "Mika · Meet at the café?", "Ren · See you there!"] {
                    ui.text(line);
                }
            });
        });
    });
    sample!("toggle-row", "Toggle row", "Keep the label beside a switch when both fit.", |ui, theme| {
        ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
            let mut preview = ui.local("preview", || true);
            let mut timestamps = ui.local("timestamps", || false);
            setting_toggle_row(ui, theme, "Show previews", None, |ui| {
                ui.switch(&mut preview, "").aria_label("Show previews").response().focused()
            });
            ui.local_mut("preview", || true, |value| *value = preview);
            let lead = "Use local time.";
            let details = "Show the time beside each message.";
            setting_toggle_row_with_lead(ui, theme, "Timestamps", lead, details, |ui| {
                ui.switch(&mut timestamps, "")
                    .aria_label("Timestamps")
                    .row_description(Some(&lead_description(lead, details)))
                    .response()
                    .focused()
            });
            ui.local_mut("timestamps", || false, |value| *value = timestamps);
        });
    });

    sample!("node-card", "Node card", "Size a node without moving its input ports.", |ui, theme| {
        use node_card::*;
        let (widest, fonts) = (ui.available_width() - 2. * PORT_OVERHANG, ui.font_system().clone());
        // What the application keeps: the width once it is chosen, the drag under way as
        // (where the edge was grabbed, the width to go back to), whether the button was down
        // a frame ago, and whether the pointer was on the resize strip.
        let (chosen, drag, held, on_strip) = ui.local("node", || (None::<f32>, None::<(f32, f32)>, false, false));
        let width = chosen.unwrap_or(widest).min(widest);
        let card = ui.canvas(widest + 2. * PORT_OVERHANG, card_height(1, 1)).track_pointer().paint(|p| {
            let input = CardPortSpec {
                id: "sound",
                label: "Sound",
                color: theme.palette.primary,
                state: PortVisualState::Normal,
                multi: true,
            };
            let output = CardPortSpec {
                id: "sound",
                label: "Sound",
                color: theme.palette.primary,
                state: PortVisualState::Normal,
                multi: false,
            };
            let spec = CardFrameSpec {
                width,
                title: "Studio monitor",
                icon_color: theme.palette.primary,
                confirmed: None,
                toggle_on: true,
                inactive_dimmed: false,
                selected: true,
                multi_selected: false,
                hovered: p.response().hovered(),
                focused: false,
                resize_active: drag.is_some() || on_strip,
                show_detail: true,
                mark: ItemMark::Running,
                turn: 0.0,
                status_text: "Monitoring",
                level_meter: Some(0.6),
                in_ports: std::slice::from_ref(&input),
                out_ports: std::slice::from_ref(&output),
                settings: None,
            };
            paint_card_frame(p, &fonts, theme, &spec, CardFeedback::immediate(&spec), |p, (x, y), color| {
                p.icon(IconName::VolumeHigh, cpui::Rect::new(x - 9., y - 9., 18., 18.), color)
            });
        });
        // Ask the card which part is under the pointer. A press on the strip starts the drag,
        // the pointer then sets the width, and Escape puts the width back.
        let at = card.rect();
        let pointer = ui.pointer().map(|(x, y)| (x - at.x - PORT_OVERHANG, y - at.y));
        let zone = pointer.filter(|_| card.hovered()).map(|(x, y)| hit_test_at(width, x, y, 1, 1));
        let (down, cancel) = (card.pressed(), ui.key_pressed(cpui::Key::Escape));
        let (chosen, drag) = match (drag, pointer) {
            (Some((_, before)), _) if cancel => (Some(before), None),
            (Some((grab, _)), Some((x, _))) if down => (Some((x - grab).clamp(200., widest)), drag),
            (None, Some((x, _))) if down && !held && zone == Some(CardHitZone::Resize) => {
                (chosen, Some((x - width, width)))
            }
            _ => (chosen, None),
        };
        if let Some(cursor) = drag.map(|_| CardHitZone::Resize).or(zone).and_then(CardHitZone::cursor) {
            ui.set_cursor(cursor);
        }
        let state = (chosen, drag, down, zone == Some(CardHitZone::Resize));
        ui.local_mut("node", || state, |value| *value = state);
    });
    sample!(
        "node-card-settings",
        "Node card settings",
        "Show a node’s settings under its ports, and fold them away.",
        |ui, theme| {
            use node_card::*;
            let init = || (true, true, 1600, 0.8_f32, "Lanczos");
            let (mut on, mut open, mut size, mut sharpen, mut filter) = ui.local("resize", init);
            let port = |label| CardPortSpec {
                id: label,
                label,
                color: theme.palette.primary,
                state: PortVisualState::Normal,
                multi: false,
            };
            let (input, output) = (port("Image"), port("Image"));
            let spec = CardFrameSpec {
                width: ui.available_width() - 2. * PORT_OVERHANG,
                title: "Resize",
                icon_color: theme.palette.primary,
                confirmed: None,
                toggle_on: on,
                inactive_dimmed: !on,
                selected: false,
                multi_selected: false,
                hovered: false,
                focused: false,
                resize_active: false,
                show_detail: true,
                mark: ItemMark::Stopped,
                turn: 0.0,
                status_text: "Ready",
                level_meter: None,
                in_ports: std::slice::from_ref(&input),
                out_ports: std::slice::from_ref(&output),
                settings: None,
            };
            let icon = |p: &mut cpui::Painter<'_>, (x, y): (f32, f32), color| {
                p.icon(IconName::Expand, cpui::Rect::new(x - 9., y - 9., 18., 18.), color)
            };
            let fields = [CardField::Number, CardField::Number, CardField::Words];
            let card = NodeCard::new(&spec, "Use Resize").settings("Resize settings", &fields, &mut open);
            let shown = card.show(ui, theme, icon, |ui, theme, layout| {
                card_setting_row(ui, theme, layout, spec.width, "Long edge", CardField::Number, |ui| {
                    card_stepper(ui, |ui| {
                        ui.number_input(&mut size, 16..=8192)
                            .step(16)
                            .decimals(0)
                            .steppers_around()
                            .small()
                            .w_fill()
                            .aria_label("Long edge")
                            .response()
                    });
                });
                card_setting_row(ui, theme, layout, spec.width, "Sharpen", CardField::Number, |ui| {
                    card_stepper(ui, |ui| {
                        ui.number_input(&mut sharpen, 0.0..=2.0)
                            .step(0.1)
                            .decimals(1)
                            .steppers_around()
                            .small()
                            .w_fill()
                            .aria_label("Sharpen")
                            .response()
                    });
                });
                card_setting_row(ui, theme, layout, spec.width, "Filter", CardField::Words, |ui| {
                    let filters = ["Nearest", "Bilinear", "Lanczos"].map(|name| (name, name));
                    ui.select(&mut filter, &filters).small().w_fill().aria_label("Filter");
                });
                card_settings_foot(ui, layout, spec.width, "All settings", "Resize: All settings", true);
            });
            on = shown.switched.unwrap_or(on);
            ui.local_mut("resize", init, |state| *state = (on, open, size, sharpen, filter));
        }
    );
    sample!("graph-canvas", "Graph canvas", "Pan and zoom over cards and the wires between them.", |ui, theme| {
        let mut view = ui.local("view", GraphView::default);
        let p = theme.palette;
        let card = |ui: &mut Ui<'_>, (x, y): (f32, f32), name: &str| {
            let card = ui.row().absolute().left(x).top(y).w(84).h(40).center();
            card.bg(p.surface).border(1, p.border).rounded(theme.radii.control).children(|ui| {
                ui.text(name);
            });
        };
        let wires = [
            Wire::new((100., 44.), (168., 44.), p.secondary_text).state(WireState::Selected),
            Wire::new((100., 44.), (168., 124.), p.secondary_text),
            Wire::new((100., 124.), (168., 124.), p.secondary_text).state(WireState::Draft),
        ];
        ui.column().w_fill().h(168).children(|ui| {
            let graph = GraphCanvas::new("Photo pipeline").wires(&wires).content(cpui::Rect::new(16., 24., 236., 120.));
            graph.show(ui, theme, &mut view, |ui| {
                card(ui, (16., 24.), "Load");
                card(ui, (16., 104.), "Mask");
                card(ui, (168., 24.), "Preview");
                card(ui, (168., 104.), "Export");
            });
        });
        ui.local_mut("view", GraphView::default, |kept| *kept = view);
    });
    sample!("property-row", "Property row", "Name a compact field in a narrow panel.", |ui, theme| {
        let init = || (35, String::from("web/preview"));
        let (mut quality, mut folder) = ui.local("export", init);
        ui.column().w_fill().gap(theme.spacing.xsmall).children(|ui| {
            property_row(ui, theme, "Quality", |ui| {
                NumberField { label: "Quality", range: 1..=100, step: 1, decimals: 0 }.show(ui, theme, &mut quality);
            });
            property_row(ui, theme, "Folder", |ui| {
                input(ui, theme, "Folder", &mut folder, EditMode::Editable);
            });
        });
        ui.local_mut("export", init, |state| *state = (quality, folder));
    });
    sample!("tool-panel", "Tool panel", "Keep a few tools floating over a canvas.", |ui, theme| {
        let mut zoom = ui.local("zoom", || 100);
        tool_panel(ui, theme, "View", ToolAxis::Vertical, |ui, tools| {
            if tools.command(ui, IconName::Plus, "Zoom in", None).clicked() {
                zoom = (zoom + 25).min(400);
            }
            if tools.command_with_value(ui, &format!("{zoom}%"), "400%", "Reset the zoom").clicked() {
                zoom = 100;
            }
            let smallest = (zoom == 25).then_some("This is the smallest zoom");
            if tools.command(ui, IconName::Minus, "Zoom out", smallest).clicked() {
                zoom = (zoom - 25).max(25);
            }
            tool_panel_divider(ui, theme, ToolAxis::Vertical);
            tools.command(ui, IconName::Expand, "Fit the graph", None);
        });
        ui.local_mut("zoom", || 100, |value| *value = zoom);
    });
    sample!("tool-island", "Tool island", "Group related actions beside a primary command.", |ui, theme| {
        let mut steps = ui.local("island", || (1usize, 0usize));
        ui.row().gap(theme.spacing.small).items_center().children(|ui| {
            if island_command(ui, theme, IconName::Plus, "Add", true, None).clicked() {
                steps = (steps.0 + 1, 0);
            }
            tool_island(ui, theme, |ui, tools| {
                let no_undo = (steps.0 == 0).then_some("Nothing to undo");
                if tools.command(ui, IconName::Undo, "Undo", no_undo).clicked() {
                    steps = (steps.0 - 1, steps.1 + 1);
                }
                let no_redo = (steps.1 == 0).then_some("Nothing to redo");
                if tools.command(ui, IconName::Redo, "Redo", no_redo).clicked() {
                    steps = (steps.0 + 1, steps.1 - 1);
                }
                tools.command(ui, IconName::Search, "Find", None);
            });
        });
        ui.local_mut("island", || (1, 0), |value| *value = steps);
    });
    sample!(
        "tool-strip",
        "Tool strip",
        "Anchor zoom controls in a corner and flip to a row when short.",
        |ui, theme| {
            let mut zoom = ui.local("strip-zoom", || 100);
            let frame = ui
                .column()
                .w_fill()
                .h(112.)
                .rounded(theme.radii.control)
                .bg(theme.palette.rail)
                .border(1., theme.palette.border)
                .children_with_response(|_| {})
                .1;
            if let Some(strip) = ToolStrip::lower_left(theme, frame.rect(), 12., &[3, 1]) {
                strip.show(ui, theme, |ui, tools| {
                    if tools.command(ui, IconName::Plus, "Zoom in", None).clicked() {
                        zoom = (zoom + 25).min(400);
                    }
                    if tools.command_with_value(ui, &format!("{zoom}%"), "400%", "Reset zoom").clicked() {
                        zoom = 100;
                    }
                    let smallest = (zoom == 25).then_some("This is the smallest zoom");
                    if tools.command(ui, IconName::Minus, "Zoom out", smallest).clicked() {
                        zoom = (zoom - 25).max(25);
                    }
                    strip.divider(ui, theme);
                    tools.command(ui, IconName::Expand, "Fit", None);
                });
            }
            ui.local_mut("strip-zoom", || 100, |value| *value = zoom);
        }
    );
    sample!("bottom-bar", "Bottom bar", "Show what is running and what to do about it.", |ui, theme| {
        let mut running = ui.local("running", || true);
        let status = |ui: &mut Ui<'_>| {
            if running {
                spinner(ui, theme, "Running", SpinnerSize::Small);
            }
            ui.text(if running { "2 of 4 steps" } else { "Stopped" }).truncate();
        };
        let press = |ui: &mut Ui<'_>| match running {
            true => ui.button("Stop").outline().small().clicked(),
            false => ui.button("Run").primary().small().clicked(),
        };
        if bottom_bar(ui, theme, "Run", status, press).1 {
            running = !running;
        }
        ui.local_mut("running", || true, |value| *value = running);
    });
    sample!("detail-panel", "Detail panel", "Edit the selected item beside the canvas.", |ui, theme| {
        let mut quality = ui.local("quality", || 80);
        let panel = DetailPanel {
            title: "Export",
            subtitle: Some("Writes the result to a file"),
            icon: Some(IconName::Download),
            close: "Close details",
        };
        ui.column().h(304).children(|ui| {
            let content = |ui: &mut Ui<'_>| {
                setting_group(ui, theme, "File", |ui| {
                    property_row(ui, theme, "Quality", |ui| {
                        NumberField { label: "Quality", range: 1..=100, step: 1, decimals: 0 }.show(
                            ui,
                            theme,
                            &mut quality,
                        );
                    });
                });
            };
            panel.show_with_footer(ui, theme, 268., content, |ui| {
                danger_button(ui, theme, "Delete", DangerButton { small: true, ..DangerButton::default() });
            });
        });
        ui.local_mut("quality", || 80, |value| *value = quality);
    });
    sample!("command-list", "Command list", "Search a long list and choose with the keyboard.", |ui, theme| {
        let mut list = ui.local("nodes", CommandList::default);
        let item = |id, label, detail, group, icon| CommandItem {
            id,
            label,
            detail,
            group,
            icon: Some(icon),
            aliases: &[],
            unavailable: None,
        };
        let items = [
            item(1, "Resize", "Change the pixel size", "Geometry", IconName::Expand),
            item(2, "Crop", "Cut the edges off", "Geometry", IconName::Crop),
            CommandItem {
                unavailable: Some("Needs a mask input"),
                ..item(3, "Blend", "Mix two images", "Color", IconName::Layers)
            },
        ];
        let labels = CommandLabels {
            prompt: "Search nodes",
            count: |found, all| format!("{found} of {all}"),
            empty: "No matching node",
            hint: "Try another word.",
            clear: "Clear search",
        };
        ui.column().w_fill().h(304).children(|ui| list.show(ui, theme, &items, labels));
        ui.local_mut("nodes", CommandList::default, |kept| *kept = list);
    });
    sample!("sidebar-group", "Sidebar group", "Add an item from the name of its group.", |ui, theme| {
        let mut page = ui.local("page", || 0);
        ui.column().w_fill().p(theme.spacing.small).bg(theme.palette.rail).children(|ui| {
            sidebar_group_with_action(ui, theme, "Workflows", (IconName::Plus, "New workflow"), |ui| {
                sidebar_item(ui, theme, &mut page, 0, "Product photos", Some(IconName::Image));
                sidebar_item(ui, theme, &mut page, 1, "Contact sheet", Some(IconName::Image));
            });
        });
        ui.local_mut("page", || 0, |value| *value = page);
    });
    sample!("identifier-label", "Identifier label", "Keep the distinguishing suffix of a long name.", |ui, theme| {
        ui.column().w(180.).gap(6.).children(|ui| {
            for end in ["en", "ja"] {
                identifier_label(
                    ui,
                    end,
                    &format!("recordings/event-rehearsal-{end}.wav"),
                    cpui::Font::mono(13.),
                    theme.palette.text,
                );
            }
        });
    });
    sample!(
        "icon-controls",
        "Icon controls",
        "Keep selection, focus and unavailable actions distinct.",
        |ui, theme| {
            let mut search = ui.local("search-open", || true);
            ui.row().gap(6.).children(|ui| {
                let mut tools = IconTools::default();
                tools.toggle(ui, theme, IconName::Search, "Search", &mut search);
                tools.command(ui, IconName::Plus, "Add", None);
                tools.command(ui, IconName::Undo, "Undo", None);
                tools.command(ui, IconName::Redo, "Redo", Some("No changes to redo"));
                tools.finish(ui);
            });
            ui.local_mut("search-open", || true, |value| *value = search);
        }
    );
    sample!(
        "percent-slider",
        "Percentage slider",
        "Adjust a value in one percentage point increments.",
        |ui, theme| {
            let mut value = ui.local("percent", || 100);
            percent_slider(ui, theme, "Scale (%)", &mut value, 25..=200);
            ui.local_mut("percent", || 100, |current| *current = value);
        }
    );
    sample!("notifications", "Notifications", "Mark unread messages without moving the button.", |ui, theme| {
        ui.row().gap(8.).children(|ui| {
            notification_button(ui, theme, "Messages", false, false);
            notification_button(ui, theme, "Unread messages", true, false);
            notification_button(ui, theme, "Close messages", false, true);
        });
    });
    sample!("step-meter", "Step meter", "Compare completed steps with the total.", |ui, theme| {
        ui.column().w_fill().gap(8.).children(|ui| {
            step_meter(ui, theme, "Setup", 0, 4);
            step_meter(ui, theme, "Setup", 2, 4);
            step_meter(ui, theme, "Setup", 4, 4);
        });
    });
    sample!("state-mark", "State mark", "Distinguish item states by shape and color in one ring.", |ui, theme| {
        let states = [
            ItemMark::Off,
            ItemMark::Stopped,
            ItemMark::Starting,
            ItemMark::Running,
            ItemMark::Attention,
            ItemMark::Failed,
        ];
        ui.row().gap(16.).items_center().children(|ui| {
            for mark in states {
                let turn = mark_turn(ui, theme, mark);
                ui.canvas(20., 20.).paint(move |p| paint_item_mark(p, theme, mark, (0., 0.), 20., turn));
            }
        });
    });
    sample!("waterfall", "Waterfall", "See what ran when, what waited and what was slow.", |ui, theme| {
        let palette = theme.palette;
        let span = |kind, start, end, color, label| WaterfallSpan { kind, start, end, color, label };
        let load = [span(SpanKind::Work, 0, 180, palette.speaker_b, "180 ms")];
        let resize = [
            span(SpanKind::Wait, 180, 320, palette.border, "140 ms"),
            span(SpanKind::Work, 320, 760, palette.primary, "440 ms"),
        ];
        let lane = |name, spans, detail| WaterfallLane { name, spans, detail, ..Default::default() };
        let lanes = [
            lane("Load", &load[..], "Load: from 0 to 180 ms"),
            WaterfallLane {
                mark: Some((760, "760 ms")),
                ..lane("Resize", &resize, "Resize: waits 140 ms for its turn, then works until 760 ms")
            },
            WaterfallLane { note: "Turned off", ..lane("Upload", &[], "Upload: turned off") },
        ];
        Waterfall { label: "Photo export", lanes: &lanes, least: 100, format: &|ms| format!("{ms} ms") }
            .show(ui, theme);
    });
    sample!("progress", "Progress", "Show how much of a task is complete.", |ui, theme| {
        ui.column().w_fill().gap(8).children(|ui| {
            ui.text("Downloading · 65%");
            progress(ui, theme, ReadoutTone::Active, "Download", Some(0.65));
        });
    });
    sample!("combobox", "Combobox", "Filter a list and select one option.", |ui, theme| {
        let mut language = ui.local("language", || 0);
        let options = [(0, "English"), (1, "Japanese")];
        combobox(ui, theme, "Language", "Select language", &mut language, &options);
        ui.local_mut("language", || 0, |value| *value = language);
    });
    sample!(
        "named-choice",
        "Named choice",
        "Filter options by hidden aliases as well as visible labels.",
        |ui, _theme| {
            let mut lang = ui.local("named-lang", || 0);
            let option = |value, label: &str, also: &[&str]| NamedOption {
                value,
                label: label.into(),
                also: also.iter().map(|&s| s.into()).collect(),
            };
            let options = [
                option(0, "日本語", &["Japanese", "ja"]),
                option(1, "English", &["英語", "en"]),
                option(2, "Deutsch", &["ドイツ語", "German", "de"]),
            ];
            named_choice(ui, "Language", Some("Search by English or Japanese name"), &mut lang, &options, false);
            ui.local_mut("named-lang", || 0, |value| *value = lang);
        }
    );
    sample!(
        "working-field",
        "Working field",
        "Show in-field loading progress without shifting layout.",
        |ui, theme| {
            let mut voice = ui.local("working-voice", || "Aoi");
            let work = FieldWork {
                words: "Loading voices…".into(),
                fraction: Some(0.45),
                with_amount: Some("Loading voices… (45%)".into()),
                own: true,
            };
            let options = [("Aoi", "Aoi"), ("Sora", "Sora")];
            working_field(ui, theme, Some(&work), |ui| {
                ui.select(&mut voice, &options).w_fill().disabled(true).aria_label("Voice");
            });
            ui.local_mut("working-voice", || "Aoi", |value| *value = voice);
        }
    );
    sample!("command", "Settings command", "Find a settings page and jump to it.", |ui, theme| {
        let pages = [(0, "Audio"), (1, "Display")];
        let request = settings_command(ui, theme, "Find a setting", &pages);
        let page = ui.local_mut(
            "command-page",
            || 0,
            |current| {
                if let Some(&id) = request {
                    *current = id;
                }
                *current
            },
        );
        ui.text(format!("{} settings", pages[page].1));
    });
    sample!("fold", "Accordion", "Reveal details without leaving the current view.", |ui, theme| {
        let mut open = ui.local("open", || false);
        fold(ui, theme, "Audio settings", &mut open, |ui| {
            ui.text("Input device");
        });
        ui.local_mut("open", || false, |value| *value = open);
    });
    sample!(
        "theme-preview",
        "Theme preview",
        "Show a theme in its own colors before the user chooses it.",
        |ui, theme| {
            let mut chosen = ui.local("chosen", || false);
            let card = ThemePreviewCard {
                name: "Lagoon",
                palette: SegalPalette::from_colors(PRESETS[3].colors),
                selected: chosen,
                disabled: false,
                description: Some("Color theme"),
            };
            if theme_preview_card(ui, theme, card).activated {
                chosen = !chosen;
            }
            ui.local_mut("chosen", || false, |value| *value = chosen);
        }
    );
    sample!("status", "Status readout", "Report a connection or task state in words.", |ui, theme| {
        status_readout(ui, theme, ReadoutTone::Warning, "Waiting for microphone access");
    });

    sample!("empty-search", "Empty search", "Offer a way to clear a search with no matches.", |ui, theme| {
        empty_search(ui, theme, "No results", "Try another keyword.", "Clear search");
    });
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;

    thread_local! {
        static PENDING: RefCell<Option<SegalTheme>> = const { RefCell::new(None) };
        static WAKER: RefCell<Option<cpui::Waker>> = const { RefCell::new(None) };
    }

    pub(super) fn apply_theme(ui: &mut Ui<'_>, theme: &mut SegalTheme) {
        WAKER.with_borrow_mut(|slot| {
            slot.get_or_insert_with(|| ui.waker());
        });
        if let Some(next) = PENDING.take() {
            *theme = next;
            ui.set_theme(theme.to_cpui_theme());
        }
    }

    fn theme(id: &str, reduced: bool) -> Result<SegalTheme, JsValue> {
        let preset = PRESETS.iter().find(|p| p.id == id).ok_or("Unknown theme")?;
        Ok(SegalTheme::from_colors(preset.colors).with_reduced_motion(reduced))
    }

    #[wasm_bindgen]
    pub fn configure(preset: &str, reduced: bool) -> Result<(), JsValue> {
        PENDING.set(Some(theme(preset, reduced)?));
        WAKER.with_borrow(|slot| {
            if let Some(waker) = slot {
                waker.wake();
            }
        });
        Ok(())
    }

    #[wasm_bindgen]
    pub fn start(id: &str, preset: &str, reduced: bool) -> Result<(), JsValue> {
        let mut draw = None;
        samples(|key, _, _, sample, _| {
            if key == id {
                draw = Some(sample);
            }
        });
        let theme = theme(preset, reduced)?;
        let options =
            cpui::Options::new("SEGAL").canvas("cpui").theme(theme.to_cpui_theme()).font(cpui::FontSpec::Bytes(FONT));
        cpui::run(options, Sample(draw.ok_or("Unknown component")?, theme, column(id)))
            .map_err(|error| JsValue::from_str(&error.to_string()))
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use cpui::{CursorIcon, Key};

    /// The node card sample in a window like the image, driven by a pointer and keys.
    struct Stage(Context, Offscreen, Sample);

    impl Stage {
        fn frame(&mut self) -> CursorIcon {
            let mut cursor = CursorIcon::Default;
            // The sample keeps its state a frame behind, so let it catch up.
            for _ in 0..3 {
                cursor = self.0.frame(&mut self.1, &mut self.2).cursor;
            }
            cursor
        }

        fn point(&mut self, at: (f32, f32)) -> CursorIcon {
            self.0.input.pointer = Some(at);
            self.frame()
        }

        fn press(&mut self) {
            (self.0.input.down, self.0.input.pressed) = (true, true);
            self.frame();
        }

        fn release(&mut self) {
            (self.0.input.down, self.0.input.released) = (false, true);
            self.frame();
        }

        /// Where the card's right edge is, in logical px: the output port is a circle of the
        /// primary color centered on that edge, 61 px under the card's top at y = 19.
        fn edge(&self) -> f32 {
            let (shot, [r, g, b]) = (self.1.snapshot(), hex_bytes(self.2.1.palette.primary));
            // The circle's last pixel is a shade off the color where its edge is smoothed.
            let port = |pixel: &u32| {
                let [_, pr, pg, pb] = pixel.to_be_bytes();
                pr.abs_diff(r) as u32 + pg.abs_diff(g) as u32 + pb.abs_diff(b) as u32 <= 6
            };
            let width = shot.width as usize;
            let row = (19 + 61) * 2 * width;
            let last = shot.pixels[row..row + width].iter().rposition(port).unwrap();
            (last + 1) as f32 / 2. - node_card::PORT_RADIUS
        }
    }

    fn hex_bytes(c: cpui::Color) -> [u8; 3] {
        [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8)
    }

    #[test]
    fn the_node_card_is_resized_by_its_strip_and_escape_puts_the_width_back() {
        let theme = SegalTheme::default();
        let mut draw = None;
        samples(|id, _, _, sample, _| {
            if id == "node-card" {
                draw = Some(sample);
            }
        });
        let mut ctx = Context::new(theme.to_cpui_theme());
        ctx.set_window_focused(true);
        let target = Offscreen::with_fonts(300., 144., 2., &fonts()).unwrap().with_threads(1).with_hinting(true);
        let mut stage = Stage(ctx, target, Sample(draw.unwrap(), theme, column("node-card")));
        stage.frame();
        // The card fills the 268 px column: 16 to its canvas, 8 to its body, 252 wide.
        assert_eq!(stage.edge(), 276.);

        // Only the header's right-edge strip asks for the resize cursor (card top = 19, header middle = 39).
        assert_eq!(stage.point((150., 60.)), CursorIcon::Default);
        assert_eq!(stage.point((276., 39.)), CursorIcon::ResizeHorizontal);
        assert_eq!(stage.point((283., 39.)), CursorIcon::ResizeHorizontal);
        assert_eq!(stage.point((269., 39.)), CursorIcon::ResizeHorizontal);
        assert_eq!(stage.point((268., 39.)), CursorIcon::Default);

        // A press on the body does not resize, even when the pointer then crosses the strip.
        stage.point((150., 60.));
        stage.press();
        stage.point((276., 39.));
        stage.point((236., 39.));
        stage.release();
        assert_eq!(stage.edge(), 276.);

        // A press on the strip does: the edge follows the pointer, from where it was grabbed.
        stage.point((278., 39.));
        stage.press();
        assert_eq!(stage.point((238., 39.)), CursorIcon::ResizeHorizontal);
        assert_eq!(stage.edge(), 236.);
        // Escape gives the drag up and the width back, though the button is still down.
        stage.0.input.keys.push(Key::Escape);
        stage.frame();
        assert_eq!(stage.edge(), 276.);
        stage.point((200., 39.));
        assert_eq!(stage.edge(), 276.);
        stage.release();

        // Letting go keeps the new width, and the card never gets narrower than 200.
        stage.point((276., 39.));
        stage.press();
        stage.point((236., 39.));
        stage.release();
        assert_eq!(stage.edge(), 236.);
        stage.press();
        stage.point((0., 39.));
        stage.release();
        assert_eq!(stage.edge(), 16. + 8. + 200.);
        // The input ports have not moved: the card still starts where it did.
        assert_eq!(stage.point((236., 39.)), CursorIcon::Default);
        assert_eq!(stage.point((224., 39.)), CursorIcon::ResizeHorizontal);
    }
}
