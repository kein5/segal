//! Regenerate the showcase metadata (`showcase/samples.js`) with
//! `cargo run --locked --example showcase`.
//!
//! Previews on the catalog and detail pages are rendered directly in WebAssembly using CPUI
//! with the embedded Noto Sans CJK JP subset.
#[cfg(not(target_arch = "wasm32"))]
use std::{fmt::Write, fs, path::Path};

use cpui::{App, IconName, Ui};
#[cfg(any(target_arch = "wasm32", test))]
use cpui::{Context, Offscreen};
use segal_cpui::cpui;
use segal_cpui::*;

/// A Noto Sans CJK JP Regular subset, the font the web build embeds for both live canvases
/// and offscreen previews.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
const FONT: &[u8] = include_bytes!("../assets/showcase-jp.otf");

#[cfg(any(target_arch = "wasm32", test))]
mod showcase_chrome;
#[cfg(any(target_arch = "wasm32", test))]
mod templates;

/// Keep the previews flat. Both Segal panels and CPUI controls read this shadow color.
#[cfg(any(target_arch = "wasm32", test))]
fn showcase_theme(colors: ThemeColors) -> SegalTheme {
    let mut theme = SegalTheme::from_colors(colors);
    theme.palette.shadow = theme.palette.shadow.alpha(0.);
    theme
}

#[cfg(any(target_arch = "wasm32", test))]
fn fonts() -> cpui::FontSet {
    let mut fonts = cpui::FontSet::default();
    fonts.ui = vec![cpui::FontSpec::Bytes(FONT)];
    fonts.mono = fonts.ui.clone();
    fonts
}

type Draw = fn(&mut Ui<'_>, &SegalTheme);

#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
struct Sample {
    imperative: Draw,
    declarative: Option<Draw>,
    use_declarative: bool,
    dropdown: bool,
    picker: bool,
    segmented: bool,
    theme: SegalTheme,
    width: Option<f32>,
}

struct SampleSpec<'a> {
    id: &'a str,
    #[cfg(not(target_arch = "wasm32"))]
    name: &'a str,
    #[cfg(not(target_arch = "wasm32"))]
    purpose: &'a str,
    #[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
    imperative: Draw,
    #[cfg(not(target_arch = "wasm32"))]
    imperative_code: &'a str,
    #[cfg(not(target_arch = "wasm32"))]
    declarative: Option<(Draw, &'a str)>,
    #[cfg(target_arch = "wasm32")]
    declarative: Option<Draw>,
}

/// The column a sample is drawn in, 16 px inside the 300 px image on both sides. A part that
/// fills its container is this wide, and a smaller part sits in the middle.
///
/// Two samples show what a part does only when it has room, so they get the room: a toggle row
/// keeps its label beside the switch from 280 px, and the search field shows its shortcut from
/// 298 px, which leaves it no margin in a 300 px image.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn column(id: &str) -> Option<f32> {
    match id {
        // The title bar positions its controls relative to the whole window.
        "window-frame" => None,
        "toggle-row" => Some(284.),
        "search" => Some(300.),
        _ => Some(268.),
    }
}

/// Height in logical pixels, including room for open overlays.
fn height(id: &str) -> f32 {
    match id {
        "calendar" | "calendar-range" => 304.,
        "date-picker" | "date-range-picker" => 384.,
        "popconfirm" => 256.,
        "graph-canvas" => 200.,
        "node-card-settings" => 272.,
        "tool-panel" => 212.,
        "sheet" => 336.,
        "detail-panel" => 336.,
        "command-list" => 352.,
        _ => 144.,
    }
}

#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn glass_backdrop(ui: &mut Ui<'_>, theme: &SegalTheme) {
    let p = theme.palette;
    ui.canvas(cpui::Sizing::FILL, cpui::Sizing::FILL).pointer_events_none().paint(|painter| {
        let (w, h) = painter.size();
        let band = |x: f32| ((w * 0.5 + x) - h * 0.12, -h * 0.1);
        for (offset, width, color) in [(-42., 26., p.text.alpha(0.20)), (32., 24., p.primary.alpha(0.30))] {
            let (x, y) = band(offset);
            painter.line((x, y), (x + h * 0.24, h - y), width, color);
        }
    });
}

impl App for Sample {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        #[cfg(target_arch = "wasm32")]
        if let Some(mode) = web::apply_config(ui, &mut self.theme) {
            self.use_declarative = mode;
        }
        let draw = if self.use_declarative { self.declarative.unwrap_or(self.imperative) } else { self.imperative };
        // Leave room below the trigger for the entire menu in the 144 px preview.
        if self.dropdown {
            ui.with_theme(self.theme.to_settings_cpui_theme(), |ui| {
                let tall = ui.window_size().1 >= 2. * height("dropdown-menu");
                let column = self.theme.panel_background(cpui::Style::column().fill());
                let column = if tall { column.center() } else { column.pt(6.).pl(54.) };
                ui.container(column).children(|ui| draw(ui, &self.theme));
            });
            return;
        }
        let Some(width) = self.width else {
            return draw(ui, &self.theme);
        };
        // A band crossing the selected pill makes its transparency visible.
        if self.segmented && self.theme.glass {
            ui.stack().fill().children(|ui| {
                glass_backdrop(ui, &self.theme);
                ui.column().fill().center().children(|ui| {
                    ui.column().w(width).items_center().children(|ui| draw(ui, &self.theme));
                });
            });
            return;
        }
        // Leave space below the trigger when the viewport has room for the month grid.
        let stage = cpui::Style::column().fill();
        let stage =
            if self.picker && ui.window_size().1 >= 240. { stage.items_center().pt(16.) } else { stage.center() };
        let stage = self.theme.panel_background(stage);
        ui.container(stage).children(|ui| {
            ui.column().w(width).items_center().children(|ui| draw(ui, &self.theme));
        });
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn render_snapshot(theme: SegalTheme, id: &str, draw: Draw, reduced: bool) -> (u32, u32, Vec<u32>) {
    let settle_motion = reduced
        || matches!(
            id,
            "spinner"
                | "skeleton"
                | "bottom-bar"
                | "state-mark"
                | "working-field"
                | "tooltip"
                | "command-list"
                | "dropdown-menu"
        );
    let theme = theme.with_reduced_motion(settle_motion);
    let mut app = Sample {
        imperative: draw,
        declarative: None,
        use_declarative: false,
        dropdown: id == "dropdown-menu",
        picker: matches!(id, "date-picker" | "date-range-picker"),
        segmented: id == "segmented",
        theme,
        width: column(id),
    };
    let mut ctx = Context::new(theme.to_cpui_theme());
    let mut target = Offscreen::with_fonts(300., height(id), 2., &fonts()).unwrap().with_threads(1).with_hinting(true);
    if matches!(id, "tooltip" | "command-list") {
        ctx.set_window_focused(true);
        ctx.frame(&mut target, &mut app);
        if id == "tooltip" {
            ctx.input.keys.push(cpui::Key::Tab);
        }
    }
    if app.dropdown {
        // Only the offscreen preview drives input. The live example starts closed.
        ctx.set_window_focused(true);
        ctx.frame(&mut target, &mut app);
        for key in [cpui::Key::Tab, cpui::Key::Enter] {
            ctx.input.keys.push(key);
            ctx.frame(&mut target, &mut app);
            ctx.frame(&mut target, &mut app);
        }
        let tree = ctx.accessibility();
        let row = tree
            .nodes
            .iter()
            .find(|(_, node)| node.role() == cpui::accesskit::Role::MenuItem && node.is_disabled())
            .and_then(|(_, node)| node.bounds());
        if let Some(r) = row {
            ctx.input.pointer = Some(((r.x0 + r.x1) as f32 / 2., (r.y0 + r.y1) as f32 / 2.));
        }
    }
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }
    #[cfg(test)]
    if app.dropdown {
        let tree = ctx.accessibility();
        assert!(tree.nodes.iter().any(|(_, n)| n.role() == cpui::accesskit::Role::Tooltip));
        assert!(tree.nodes.iter().any(|(_, n)| n.value() == Some("Read only")));
    }
    let shot = target.snapshot();
    (shot.width, shot.height, shot.pixels.clone())
}

fn hex(c: cpui::Color) -> String {
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("showcase");
    let theme = SegalTheme::default();
    let mut data = String::from("// Generated by examples/showcase.rs\nconst components = [\n");
    samples(|spec| {
        let category = match spec.id {
            "copy-button" | "rating" | "calendar" | "calendar-range" | "date-picker" | "date-range-picker"
            | "prompt-input" | "speech-input" | "mic-selector" | "buttons" | "search" | "switch" | "slider"
            | "radio-group" | "checkbox" | "textarea" | "input" | "icon-controls" | "percent-slider" | "toggle"
            | "select" | "segmented" | "combobox" | "named-choice" => "actions",
            "labeled-separator" | "tabs" | "history" | "tool-island" | "tool-strip" | "vertical-separator"
            | "bottom-bar" | "sidebar-group" | "fold" | "window-frame" => "navigation",
            "progress-ring" | "badge" | "alert" | "generic-badge" | "status-card" | "spinner" | "skeleton"
            | "notifications" | "step-meter" | "state-mark" | "progress" | "empty" | "status" | "empty-search" => {
                "feedback"
            }
            "statistic" | "timeline" | "items" | "kbd" | "avatar" | "table" | "message" | "identifier-label"
            | "waterfall" => "data",
            "toggle-row" | "property-row" | "field" | "working-field" | "command" | "theme-preview" => "settings",
            "popconfirm" | "tooltip" | "command-list" | "popover" | "dropdown-menu" | "context-menu" | "sheet" => {
                "overlays"
            }
            "node-card-settings" | "graph-canvas" | "tool-panel" | "detail-panel" => "workspace",
            id => panic!("missing showcase category for {id}"),
        };
        let declarative = match spec.declarative {
            Some((_, code)) => format!("{code:?}"),
            None => String::from("null"),
        };
        writeln!(
            data,
            "[{:?},{:?},{:?},{:?},{declarative},{},{category:?}],",
            spec.id,
            spec.name,
            spec.purpose,
            spec.imperative_code,
            height(spec.id)
        )
        .unwrap();
    });
    data.push_str("];\nconst themes = [\n");
    for &preset in ALL_PRESETS {
        let p = SegalTheme::from_colors(preset.colors).palette;
        writeln!(data, "{{id:{:?},name:{:?},light:{},roles:{{", preset.id, preset.name(), preset.colors.is_light())
            .unwrap();
        for (role, color) in [
            ("canvas", p.canvas),
            ("rail", p.rail),
            ("surface", p.surface),
            ("surface_elevated", p.surface_elevated),
            ("dialog", p.dialog),
            ("dialog_border", p.dialog_border),
            ("border", p.border),
            ("primary", p.primary),
            ("primary_hover", p.primary_hover),
            ("primary_active", p.primary_active),
            ("on_primary", p.on_primary),
            ("selected", p.selected),
            ("focus", p.focus),
            ("text", p.text),
            ("secondary_text", p.secondary_text),
            ("field_border", p.field_border),
            ("description_text", p.description_text),
            ("state_active", p.state_active),
            ("state_warning", p.state_warning),
            ("state_failed", p.state_failed),
        ] {
            write!(data, "{role}:{:?},", hex(color)).unwrap();
        }
        data.push_str("},colors:[\n");
        for step in Step::ALL {
            writeln!(data, "[{},{:?},{:?}],", step.number(), hex(p.brand.get(step)), hex(p.neutral.get(step))).unwrap();
        }
        data.push_str("]},\n");
    }
    let controls = theme.to_cpui_theme();
    writeln!(
        data,
        "];\nconst metrics = {{rail:{},control:{},compact:{}}};\nconst tokens = {{",
        sidebar_width(&theme),
        controls.control_height,
        controls.control_height_sm
    )
    .unwrap();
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
            write!(data, ",[{},\"{:?}\"]", spec.duration_ms, spec.playback).unwrap();
        }
        data.push_str("],\n");
    }
    data.push_str("];\nconst curveNames = [");
    for curve in MotionCurve::ALL {
        write!(data, "\"{curve:?}\",").unwrap();
    }
    writeln!(data, "];\nconst selectionMs = {};", (theme.motion.effective_normal() * 1000.).round()).unwrap();
    write!(data, "const spinnerPatterns = [").unwrap();
    for pattern in SpinnerPattern::ALL {
        write!(data, "\"{pattern:?}\",").unwrap();
    }
    data.push_str("];\n");
    fs::write(out.join("samples.js"), data).unwrap();
}

fn samples(mut register: impl FnMut(SampleSpec<'_>)) {
    macro_rules! sample {
        ($id:literal, $name:literal, $purpose:literal, |$ui:ident, $theme:ident| $body:block) => {{
            #[cfg(not(target_arch = "wasm32"))]
            let code = stringify!($body).trim_matches(['{', '}']).trim();
            register(SampleSpec {
                id: $id,
                #[cfg(not(target_arch = "wasm32"))]
                name: $name,
                #[cfg(not(target_arch = "wasm32"))]
                purpose: $purpose,
                imperative: |$ui, $theme| $body,
                #[cfg(not(target_arch = "wasm32"))]
                imperative_code: code,
                declarative: None,
            });
        }};
        (
            $id:literal,
            $name:literal,
            $purpose:literal,
            imperative: |$ui:ident, $theme:ident| $imp:block,
            declarative: |$dui:ident, $dtheme:ident| $dec:block $(,)?
        ) => {{
            #[cfg(not(target_arch = "wasm32"))]
            let imperative_code = stringify!($imp).trim_matches(['{', '}']).trim();
            #[cfg(not(target_arch = "wasm32"))]
            let declarative_code = stringify!($dec).trim_matches(['{', '}']).trim();
            register(SampleSpec {
                id: $id,
                #[cfg(not(target_arch = "wasm32"))]
                name: $name,
                #[cfg(not(target_arch = "wasm32"))]
                purpose: $purpose,
                imperative: |$ui, $theme| $imp,
                #[cfg(not(target_arch = "wasm32"))]
                imperative_code,
                #[cfg(not(target_arch = "wasm32"))]
                declarative: Some((|$dui, $dtheme| $dec, declarative_code)),
                #[cfg(target_arch = "wasm32")]
                declarative: Some(|$dui, $dtheme| $dec),
            });
        }};
    }

    sample!(
        "buttons",
        "Buttons",
        "Trigger an action with a text label or a compact icon.",
        imperative: |ui, theme| {
            let row = style!(theme, "flex-row gap-sm");
            ui.container(row).children(|ui| {
                ui.button("Save changes").primary();
                ui.button("Cancel").outline();
                round_action(ui, IconName::Plus, "Add", false);
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <row class="gap-2">
                    <button variant="primary">"Save changes"</button>
                    <button variant="outline">"Cancel"</button>
                    <round_action icon={IconName::Plus} label="Add" />
                </row>
            });
        },
    );
    sample!(
        "badge",
        "Status badge",
        "Show the current connection state in a few words.",
        imperative: |ui, theme| {
            let row = style!(theme, "flex-row gap-sm items-center");
            ui.container(row).children(|ui| {
                status_badge(ui, theme, ReadoutTone::Active, "Online");
                status_badge(ui, theme, ReadoutTone::Warning, "Retrying");
                status_badge(ui, theme, ReadoutTone::Failed, "Offline");
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <row class="gap-sm">
                    <status_badge tone={ReadoutTone::Active} label="Online" />
                    <status_badge tone={ReadoutTone::Warning} label="Retrying" />
                    <status_badge tone={ReadoutTone::Failed} label="Offline" />
                </row>
            });
        },
    );
    sample!(
        "generic-badge",
        "Badge",
        "Show a count or remove a filter.",
        imperative: |ui, theme| {
            let mut visible = ui.local("filter", || true);
            ui.row().items_center().gap(theme.spacing.small).children(|ui| {
                badge(ui, theme, "Draft", BadgeStyle::Neutral, None);
                badge(ui, theme, "12", BadgeStyle::Brand, None);
                if visible && badge(ui, theme, "Rust", BadgeStyle::Outline, Some("Remove Rust")) {
                    visible = false;
                }
            });
            ui.local_mut("filter", || true, |v| *v = visible);
        },
        declarative: |ui, theme| {
            let mut visible = ui.local("filter", || true);
            view!(ui, theme, {
                <row class="gap-sm items-center">
                    <badge label="Draft" />
                    <badge label="12" style={BadgeStyle::Brand} />
                    if visible {
                        <badge label="Rust" style={BadgeStyle::Outline} remove="Remove Rust" on_remove={visible = false} />
                    }
                </row>
            });
            ui.local_mut("filter", || true, |v| *v = visible);
        },
    );
    sample!(
        "alert",
        "Status alert",
        "Explain a failure and the next step.",
        imperative: |ui, theme| {
            status_alert(ui, theme, ReadoutTone::Failed, "Connection failed", "Check your network and try again.");
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <status_alert
                    tone={ReadoutTone::Failed}
                    title="Connection failed"
                    message="Check your network and try again."
                />
            });
        },
    );
    sample!(
        "search",
        "Search field",
        "Find conversations and show the assigned shortcut.",
        imperative: |ui, theme| {
            let mut query = ui.local("query", String::new);
            search_field(ui, theme, &mut query, "Search messages", Some("Ctrl K"));
            ui.local_mut("query", String::new, |value| *value = query);
        },
        declarative: |ui, theme| {
            let mut query = ui.local("query", String::new);
            view!(ui, theme, {
                <search_field value={&mut query} label="Search messages" shortcut="Ctrl K" />
            });
            ui.local_mut("query", String::new, |value| *value = query);
        },
    );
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
    sample!(
        "switch",
        "Switch",
        "Turn a setting on or off immediately.",
        imperative: |ui, theme| {
            let mut enabled = ui.local("enabled", || true);
            scaled_switch(ui, theme, &mut enabled, "Live captions", SwitchOptions::default());
            ui.local_mut("enabled", || true, |value| *value = enabled);
        },
        declarative: |ui, theme| {
            let mut enabled = ui.local("enabled", || true);
            view!(ui, theme, {
                <switch value={&mut enabled} label="Live captions" />
            });
            ui.local_mut("enabled", || true, |value| *value = enabled);
        },
    );
    sample!(
        "slider",
        "Slider",
        "Adjust a value within a range.",
        imperative: |ui, theme| {
            let mut volume = ui.local("volume", || 65);
            ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
                ui.text(format!("Volume · {volume}%"));
                slider(ui, theme, "Volume", &mut volume, 0..=100, Some(5), false);
            });
            ui.local_mut("volume", || 65, |value| *value = volume);
        },
        declarative: |ui, theme| {
            let mut volume = ui.local("volume", || 65);
            view!(ui, theme, {
                <col class="w-full gap-sm">
                    <text>{format!("Volume · {volume}%")}</text>
                    <slider label="Volume" value={&mut volume} range={0..=100} step={Some(5)} />
                </col>
            });
            ui.local_mut("volume", || 65, |value| *value = volume);
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "copy-button",
        "Copy button",
        "Copy a tracking number without selecting the text.",
        imperative: |ui, theme| {
            setting_group(ui, theme, "Shipment", |ui| {
                ui.row().gap(theme.spacing.small).items_center().children(|ui| {
                    ui.text("PKG-2048");
                    copy_button(ui, theme, "Copy tracking number", "PKG-2048");
                });
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <setting_group title="Shipment">
                    <row class="gap-sm items-center">
                        <text>"PKG-2048"</text>
                        <copy_button label="Copy tracking number" text="PKG-2048" />
                    </row>
                </setting_group>
            });
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "rating",
        "Rating",
        "Rate a delivery from one to five stars.",
        imperative: |ui, theme| {
            let mut stars = ui.local("stars", || 4_u8);
            rating(ui, theme, "Delivery", &mut stars, 5);
            ui.local_mut("stars", || 4_u8, |value| *value = stars);
        },
        declarative: |ui, theme| {
            let mut stars = ui.local("stars", || 4_u8);
            view!(ui, theme, { <rating label="Delivery" value={&mut stars} max={5} /> });
            ui.local_mut("stars", || 4_u8, |value| *value = stars);
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "statistic",
        "Statistic",
        "Compare response time with the previous measurement.",
        imperative: |ui, theme| {
            setting_group(ui, theme, "Server performance", |ui| {
                statistic(ui, theme, "Response time", "23", Some("ms"), Some(("-5", cpui::Tone::Success)));
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <setting_group title="Server performance">
                    <statistic label="Response time" value="23" unit={Some("ms")}
                        change={Some(("-5", cpui::Tone::Success))} />
                </setting_group>
            });
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "timeline",
        "Timeline",
        "Show the milestones in an order history.",
        imperative: |ui, theme| {
            timeline(ui, theme, |events| {
                events.item("Order placed").description("09:15");
                events.item("Shipped").description("14:20");
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <timeline events={|events| {
                    events.item("Order placed").description("09:15");
                    events.item("Shipped").description("14:20");
                }} />
            });
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "labeled-separator",
        "Labeled separator",
        "Separate shipping details from billing details.",
        imperative: |ui, theme| {
            labeled_separator(ui, theme, "Shipping address");
        },
        declarative: |ui, theme| {
            view!(ui, theme, { <labeled_separator text="Shipping address" /> });
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "progress-ring",
        "Progress ring",
        "Track an export in a small space.",
        imperative: |ui, theme| {
            progress_ring(ui, theme, ReadoutTone::Active, "Export", Some(0.65));
        },
        declarative: |ui, theme| {
            view!(ui, theme, { <progress_ring tone={ReadoutTone::Active} label="Export" fraction={Some(0.65)} /> });
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "popconfirm",
        "Popconfirm",
        "Ask before archiving a draft.",
        imperative: |ui, theme| {
            let dialog = ConfirmDialog {
                title: "Archive this draft?", description: None, cancel: "Cancel", confirm: "Archive", destructive: false,
            };
            let button = ui.button("Archive draft").outline().response();
            let confirmed = popconfirm(ui, theme, &button, dialog);
            if confirmed {
                ui.local_mut("archived", || false, |value| *value = true);
            }
            if ui.local("archived", || false) {
                ui.text("Draft archived");
            }
        },
        declarative: |ui, theme| {
            let dialog = ConfirmDialog {
                title: "Archive this draft?", description: None, cancel: "Cancel", confirm: "Archive", destructive: false,
            };
            let mut button = None;
            let mut confirmed = false;
            view!(ui, theme, {
                <button variant="outline" on_response={|r| button = Some(r)}>"Archive draft"</button>
                if let Some(ref trigger) = button {
                    <popconfirm trigger={trigger} dialog={dialog} on_response={|ok| confirmed = ok} />
                }
            });
            if confirmed {
                ui.local_mut("archived", || false, |value| *value = true);
            }
            if ui.local("archived", || false) {
                ui.text("Draft archived");
            }
        },
    );
    sample!(
        "calendar",
        "Calendar",
        "Choose an appointment day on a month grid.",
        imperative: |ui, theme| {
            let initial = || cpui::Date::new(2027, 1, 12);
            let mut selection = ui.local("selection", initial);
            calendar(ui, theme, "Appointment", &mut selection, DateOptions::default());
            ui.local_mut("selection", initial, |value| *value = selection);
        },
        declarative: |ui, theme| {
            let initial = || cpui::Date::new(2027, 1, 12);
            let mut selection = ui.local("selection", initial);
            view!(ui, theme, {
                <calendar label="Appointment" value={&mut selection}
                    options={DateOptions::default()} />
            });
            ui.local_mut("selection", initial, |value| *value = selection);
        },
    );
    sample!(
        "calendar-range",
        "Calendar range",
        "Select the first and last days of a trip.",
        imperative: |ui, theme| {
            let initial = || cpui::Date::new(2027, 1, 12).zip(cpui::Date::new(2027, 1, 16));
            let mut selection = ui.local("selection", initial);
            calendar_range(ui, theme, "Trip", &mut selection, DateOptions::default());
            ui.local_mut("selection", initial, |value| *value = selection);
        },
        declarative: |ui, theme| {
            let initial = || cpui::Date::new(2027, 1, 12).zip(cpui::Date::new(2027, 1, 16));
            let mut selection = ui.local("selection", initial);
            view!(ui, theme, {
                <calendar_range label="Trip" value={&mut selection}
                    options={DateOptions::default()} />
            });
            ui.local_mut("selection", initial, |value| *value = selection);
        },
    );
    sample!(
        "date-picker",
        "Date picker",
        "Set a deadline without keeping a calendar on screen.",
        imperative: |ui, theme| {
            let initial = || cpui::Date::new(2027, 1, 12);
            let mut selection = ui.local("selection", initial);
            date_picker(ui, theme, "Due date", &mut selection, "Choose a day", DateOptions::default());
            ui.local_mut("selection", initial, |value| *value = selection);
        },
        declarative: |ui, theme| {
            let initial = || cpui::Date::new(2027, 1, 12);
            let mut selection = ui.local("selection", initial);
            view!(ui, theme, {
                <date_picker label="Due date" value={&mut selection} placeholder="Choose a day"
                    options={DateOptions::default()} />
            });
            ui.local_mut("selection", initial, |value| *value = selection);
        },
    );
    sample!(
        "date-range-picker",
        "Date range picker",
        "Choose a reporting period from a compact field.",
        imperative: |ui, theme| {
            let initial = || cpui::Date::new(2027, 1, 12).zip(cpui::Date::new(2027, 1, 16));
            let mut selection = ui.local("selection", initial);
            date_range_picker(ui, theme, "Report period", &mut selection, "Choose dates", DateOptions::default());
            ui.local_mut("selection", initial, |value| *value = selection);
        },
        declarative: |ui, theme| {
            let initial = || cpui::Date::new(2027, 1, 12).zip(cpui::Date::new(2027, 1, 16));
            let mut selection = ui.local("selection", initial);
            view!(ui, theme, {
                <date_range_picker label="Report period" value={&mut selection} placeholder="Choose dates"
                    options={DateOptions::default()} />
            });
            ui.local_mut("selection", initial, |value| *value = selection);
        },
    );
    sample!(
        "radio-group",
        "Radio group",
        "Choose one option from a set.",
        imperative: |ui, theme| {
            let mut selected = ui.local("alert-filter", || "mentions");
            let choices = [("all", "All", false), ("mentions", "Mentions", false), ("none", "None", true)];
            radio_group(ui, theme, "Alerts", &mut selected, &choices, RadioLayout::Horizontal);
            ui.local_mut("alert-filter", || "mentions", |value| *value = selected);
        },
        declarative: |ui, theme| {
            let mut selected = ui.local("alert-filter", || "mentions");
            let choices = [("all", "All", false), ("mentions", "Mentions", false), ("none", "None", true)];
            view!(ui, theme, {
                <radio_group label="Alerts" value={&mut selected} choices={&choices} />
            });
            ui.local_mut("alert-filter", || "mentions", |value| *value = selected);
        },
    );
    sample!(
        "checkbox",
        "Checkbox",
        "Toggle one item or select a whole list.",
        imperative: |ui, theme| {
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
        },
        declarative: |ui, theme| {
            let mut items = ui.local("items", || [true, false]);
            let mut all = items.iter().all(|v| *v);
            let mixed = !all && items.iter().any(|v| *v);
            view!(ui, theme, {
                <col class="gap-sm">
                    <checkbox label="Select all" value={&mut all} mixed={mixed} on_change={items.fill(all)} />
                    for (item, label) in items.iter_mut().zip(["Audio", "Video"]) {
                        <checkbox label={label} value={item} />
                    }
                </col>
            });
            ui.local_mut("items", || [true, false], |value| *value = items);
        },
    );
    sample!(
        "kbd",
        "Kbd",
        "Display a single key or a keyboard shortcut.",
        imperative: |ui, theme| {
            ui.row().items_center().gap(theme.spacing.large).children(|ui| {
                kbd(ui, theme, &["Esc"]);
                kbd(ui, theme, &["Ctrl", "Shift", "P"]);
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <row class="items-center gap-lg">
                    <kbd keys={&["Esc"]} />
                    <kbd keys={&["Ctrl", "Shift", "P"]} />
                </row>
            });
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "prompt-input",
        "Prompt input",
        "Edit a suggestion before sending it. Stop a pending request without losing the draft.",
        imperative: |ui, theme| {
            let mut draft = ui.local("draft", String::new);
            let sending = ui.local("sending", || false);
            let options = PromptInput {
                label: "Ask a question", send: "Send", stop: "Stop",
                suggestions: &["Summarize", "Translate"], sending,
            };
            let action = prompt_input(ui, theme, &mut draft, options);
            if let Some(event) = action {
                ui.local_mut("sending", || false, |s| *s = event == PromptAction::Send);
            }
            ui.local_mut("draft", String::new, |d| *d = draft);
        },
        declarative: |ui, theme| {
            let mut draft = ui.local("draft", String::new);
            let sending = ui.local("sending", || false);
            let options = PromptInput {
                label: "Ask a question", send: "Send", stop: "Stop",
                suggestions: &["Summarize", "Translate"], sending,
            };
            let mut action = None;
            view!(ui, theme, {
                <prompt_input draft={&mut draft} options={options} on_response={|a| action = a} />
            });
            if let Some(event) = action {
                ui.local_mut("sending", || false, |s| *s = event == PromptAction::Send);
            }
            ui.local_mut("draft", String::new, |d| *d = draft);
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "speech-input",
        "Speech input",
        "Review a simulated transcript before inserting it. This demo uses no microphone or audio.",
        imperative: |ui, theme| {
            let labels = SpeechLabels {
                start: "Record", listening: "Listening", finish: "Finish",
                processing: "Transcribing", cancel: "Cancel",
                retry: "Retry", play: "Play", stop: "Stop", insert: "Insert",
            };
            let initial = || SpeechState::Listening("Meet me at the station");
            let state = ui.local("speech", initial);
            let mut draft = ui.local("transcript", String::new);
            if state == SpeechState::Idle {
                input(ui, theme, "Draft", &mut draft, EditMode::Editable);
            }
            let action = speech_input(ui, theme, state, labels);
            if let (Some(SpeechAction::Insert), SpeechState::Review { transcript, .. }) = (action, state) {
                draft.push_str(transcript);
            }
            ui.local_mut("transcript", String::new, |text| *text = draft);
            if let Some(event) = action {
                ui.local_mut("speech", initial, |s| *s = match event {
                    SpeechAction::Start => initial(),
                    SpeechAction::Cancel | SpeechAction::Insert => SpeechState::Idle,
                    _ => SpeechState::Review {
                        transcript: "Meet me at the station.", playing: event == SpeechAction::Play,
                    },
                });
            }
        },
        declarative: |ui, theme| {
            let labels = SpeechLabels {
                start: "Record", listening: "Listening", finish: "Finish",
                processing: "Transcribing", cancel: "Cancel",
                retry: "Retry", play: "Play", stop: "Stop", insert: "Insert",
            };
            let initial = || SpeechState::Listening("Meet me at the station");
            let state = ui.local("speech", initial);
            let mut draft = ui.local("transcript", String::new);
            if state == SpeechState::Idle {
                input(ui, theme, "Draft", &mut draft, EditMode::Editable);
            }
            let mut action = None;
            view!(ui, theme, {
                <speech_input state={state} labels={labels} on_response={|a| action = a} />
            });
            if let (Some(SpeechAction::Insert), SpeechState::Review { transcript, .. }) = (action, state) {
                draft.push_str(transcript);
            }
            ui.local_mut("transcript", String::new, |text| *text = draft);
            if let Some(event) = action {
                ui.local_mut("speech", initial, |s| *s = match event {
                    SpeechAction::Start => initial(),
                    SpeechAction::Cancel | SpeechAction::Insert => SpeechState::Idle,
                    _ => SpeechState::Review {
                        transcript: "Meet me at the station.", playing: event == SpeechAction::Play,
                    },
                });
            }
        },
    );
    #[cfg(feature = "cpui-05")]
    sample!(
        "mic-selector",
        "Mic selector",
        "Search microphones by name. A disconnected microphone stays selected until you choose another.",
        imperative: |ui, theme| {
            let mic = |id: &str, name: &str| Microphone { id: id.into(), name: name.into() };
            let devices = [mic("usb", "USB microphone"), mic("desk", "Desk microphone")];
            let initial = || Some(mic("headset", "Headset"));
            let mut selected = ui.local("mic", initial);
            mic_selector(ui, theme, "Microphone", "Choose a microphone", "Disconnected", &mut selected, &devices);
            ui.local_mut("mic", initial, |m| *m = selected);
        },
        declarative: |ui, theme| {
            let mic = |id: &str, name: &str| Microphone { id: id.into(), name: name.into() };
            let devices = [mic("usb", "USB microphone"), mic("desk", "Desk microphone")];
            let initial = || Some(mic("headset", "Headset"));
            let mut selected = ui.local("mic", initial);
            view!(ui, theme, {
                <mic_selector label="Microphone" placeholder="Choose a microphone" missing="Disconnected"
                    selected={&mut selected} devices={&devices} />
            });
            ui.local_mut("mic", initial, |m| *m = selected);
        },
    );
    sample!(
        "textarea",
        "Textarea",
        "Edit several lines of text.",
        imperative: |ui, theme| {
            let mut notes = ui.local("notes", || String::from("Meeting notes\nReview the transcript."));
            textarea(ui, theme, "Notes", &mut notes, 3, EditMode::Editable);
            ui.local_mut("notes", || String::from("Meeting notes\nReview the transcript."), |value| *value = notes);
        },
        declarative: |ui, theme| {
            let mut notes = ui.local("notes", || String::from("Meeting notes\nReview the transcript."));
            view!(ui, theme, {
                <textarea label="Notes" value={&mut notes} rows={3} />
            });
            ui.local_mut("notes", || String::from("Meeting notes\nReview the transcript."), |value| *value = notes);
        },
    );
    sample!(
        "input",
        "Input",
        "Enter a single line of text.",
        imperative: |ui, theme| {
            let mut name = ui.local("name", String::new);
            ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
                ui.text("Display name");
                input(ui, theme, "Enter a name", &mut name, EditMode::Editable);
            });
            ui.local_mut("name", String::new, |value| *value = name);
        },
        declarative: |ui, theme| {
            let mut name = ui.local("name", String::new);
            view!(ui, theme, {
                <col class="w-full gap-sm">
                    <text>"Display name"</text>
                    <input label="Enter a name" value={&mut name} />
                </col>
            });
            ui.local_mut("name", String::new, |value| *value = name);
        },
    );
    sample!(
        "spinner",
        "Spinner",
        "Show that work is in progress without a percentage.",
        imperative: |ui, theme| {
            ui.row().items_center().gap(theme.spacing.medium).children(|ui| {
                for pattern in SpinnerPattern::ALL {
                    spinner_with_pattern(ui, theme, "Loading", SpinnerSize::Large, pattern);
                }
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <row class="items-center gap-md">
                    for pattern in SpinnerPattern::ALL {
                        <spinner label="Loading" size={SpinnerSize::Large} pattern={pattern} />
                    }
                </row>
            });
        },
    );
    sample!(
        "skeleton",
        "Skeleton",
        "Reserve space for content while it loads.",
        imperative: |ui, theme| {
            ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
                ui.row().w_fill().items_center().gap(theme.spacing.small).children(|ui| {
                    skeleton(ui, theme, "Profile", SkeletonShape::Circle(36.));
                    skeleton(ui, theme, "Name", SkeletonShape::Line);
                });
                skeleton(ui, theme, "Details", SkeletonShape::Card(52.));
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <col class="w-full gap-sm">
                    <row class="w-full items-center gap-sm">
                        <skeleton label="Profile" shape={SkeletonShape::Circle(36.)} />
                        <skeleton label="Name" shape={SkeletonShape::Line} />
                    </row>
                    <skeleton label="Details" shape={SkeletonShape::Card(52.)} />
                </col>
            });
        },
    );
    sample!(
        "tooltip",
        "Tooltip",
        "Explain a control on hover or keyboard focus.",
        imperative: |ui, theme| {
            let button = ui.button("Archive").outline().response();
            tooltip(ui, theme, &button, "Move to archive (E)").side(cpui::Side::Top).children(|ui| {
                ui.text("Move to archive");
                kbd(ui, theme, &["E"]);
            });
        },
        declarative: |ui, theme| {
            let mut button = None;
            view!(ui, theme, {
                <button variant="outline" on_response={|resp| { button = Some(resp); }}>"Archive"</button>
                if let Some(ref button) = button {
                    <tooltip target={button} text="Move to archive (E)" side={cpui::Side::Top}>
                        <text>"Move to archive"</text>
                        <kbd keys={&["E"]} />
                    </tooltip>
                }
            });
        },
    );
    sample!(
        "avatar",
        "Avatar",
        "Show a profile image or initials.",
        imperative: |ui, theme| {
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
        },
        declarative: |ui, theme| {
            let image = cpui::Bitmap::from_rgba(
                2,
                2,
                vec![53, 70, 158, 255, 104, 202, 198, 255, 235, 160, 124, 255, 155, 92, 190, 255],
            )
            .unwrap();
            view!(ui, theme, {
                <row class="items-center gap-md">
                    <avatar name="Mika Tan" size={AvatarSize::Small} />
                    <avatar name="Studio" image={Some(&image)} size={AvatarSize::Medium} />
                    <avatar name="Kei" size={AvatarSize::Large} />
                </row>
            });
        },
    );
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
    sample!(
        "tabs",
        "Tabs",
        "Switch between related views in place.",
        imperative: |ui, theme| {
            let mut page = ui.local("settings-tab", || 0);
            let pages = [(0, "Overview"), (1, "Audio"), (2, "Display")];
            tabs(ui, theme, "Settings", &mut page, &pages);
            ui.local_mut("settings-tab", || 0, |value| *value = page);
        },
        declarative: |ui, theme| {
            let mut page = ui.local("settings-tab", || 0);
            let pages = [(0, "Overview"), (1, "Audio"), (2, "Display")];
            view!(ui, theme, {
                <tabs label="Settings" value={&mut page} items={&pages} />
            });
            ui.local_mut("settings-tab", || 0, |value| *value = page);
        },
    );
    sample!(
        "message",
        "Message bubble",
        "Pair a speaker’s words with their translation.",
        imperative: |ui, theme| {
            message_bubble(ui, theme, "Mika", "10:24", "See you tomorrow!", &["À demain !"], false);
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <message_bubble
                    speaker="Mika"
                    time="10:24"
                    text="See you tomorrow!"
                    translations={&["À demain !"]}
                />
            });
        },
    );
    sample!(
        "history",
        "Message history",
        "Page through messages and return to live updates.",
        imperative: |ui, theme| {
            ui.column().w_fill().h(120).children(|ui| {
                message_scroller(ui, theme, "chat", ["Older", "Newer", "Latest"], |ui| {
                    history_message(ui, theme, "Mika", "10:39", "Ready?", false);
                    history_message(ui, theme, "Ren", "10:40", "Yes!", true);
                    history_message(ui, theme, "Mika", "10:41", "Meet at the café?", false);
                    history_message(ui, theme, "Ren", "10:42", "See you there!", true);
                });
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <col class="w-full h-[120]">
                    <message_scroller id="chat" labels={["Older", "Newer", "Latest"]}>
                        { history_message(ui, theme, "Mika", "10:39", "Ready?", false); }
                        { history_message(ui, theme, "Ren", "10:40", "Yes!", true); }
                        { history_message(ui, theme, "Mika", "10:41", "Meet at the café?", false); }
                        { history_message(ui, theme, "Ren", "10:42", "See you there!", true); }
                    </message_scroller>
                </col>
            });
        },
    );
    sample!(
        "toggle-row",
        "Toggle row",
        "Keep the label beside a switch when both fit.",
        imperative: |ui, theme| {
            let mut preview = ui.local("preview", || true);
            let mut timestamps = ui.local("timestamps", || false);
            let lead = "Use local time.";
            let details = "Show the time beside each message.";
            let desc = lead_description(lead, details);
            ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
                setting_toggle_row(ui, theme, "Show previews", None, |ui| {
                    scaled_switch(
                        ui,
                        theme,
                        &mut preview,
                        "",
                        SwitchOptions { name: Some("Show previews"), at_row_end: true, ..SwitchOptions::default() },
                    )
                    .focused()
                });
                setting_toggle_row_with_lead(ui, theme, "Timestamps", lead, details, |ui| {
                    scaled_switch(
                        ui,
                        theme,
                        &mut timestamps,
                        "",
                        SwitchOptions {
                            name: Some("Timestamps"),
                            description: Some(desc.as_str()),
                            at_row_end: true,
                            ..SwitchOptions::default()
                        },
                    )
                    .focused()
                });
            });
            ui.local_mut("preview", || true, |value| *value = preview);
            ui.local_mut("timestamps", || false, |value| *value = timestamps);
        },
        declarative: |ui, theme| {
            let mut preview = ui.local("preview", || true);
            let mut timestamps = ui.local("timestamps", || false);
            view!(ui, theme, {
                <col class="w-full gap-sm">
                    <setting_toggle_row label="Show previews" value={&mut preview} />
                    <setting_toggle_row
                        label="Timestamps"
                        lead="Use local time."
                        details="Show the time beside each message."
                        value={&mut timestamps}
                    />
                </col>
            });
            ui.local_mut("preview", || true, |value| *value = preview);
            ui.local_mut("timestamps", || false, |value| *value = timestamps);
        },
    );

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
    sample!(
        "graph-canvas",
        "Graph canvas",
        "Pan and zoom over cards and the wires between them.",
        imperative: |ui, theme| {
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
        },
        declarative: |ui, theme| {
            let mut view = ui.local("view", GraphView::default);
            let p = theme.palette;
            let card = |ui: &mut Ui<'_>, (x, y): (f32, f32), name: &str| {
                view!(ui, theme, {
                    <row class="absolute w-[84] h-[40] center bg-surface border rounded-control" left={x} top={y}>
                        <text>{name}</text>
                    </row>
                });
            };
            let wires = [
                Wire::new((100., 44.), (168., 44.), p.secondary_text).state(WireState::Selected),
                Wire::new((100., 44.), (168., 124.), p.secondary_text),
                Wire::new((100., 124.), (168., 124.), p.secondary_text).state(WireState::Draft),
            ];
            view!(ui, theme, {
                <col class="w-full h-[168]">
                    <graph_canvas
                        label="Photo pipeline"
                        wires={&wires}
                        content={cpui::Rect::new(16., 24., 236., 120.)}
                        view={&mut view}
                    >
                        { card(ui, (16., 24.), "Load"); }
                        { card(ui, (16., 104.), "Mask"); }
                        { card(ui, (168., 24.), "Preview"); }
                        { card(ui, (168., 104.), "Export"); }
                    </graph_canvas>
                </col>
            });
            ui.local_mut("view", GraphView::default, |kept| *kept = view);
        },
    );
    sample!(
        "property-row",
        "Property row",
        "Name a compact field in a narrow panel.",
        imperative: |ui, theme| {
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
        },
        declarative: |ui, theme| {
            let init = || (35, String::from("web/preview"));
            let (mut quality, mut folder) = ui.local("export", init);
            view!(ui, theme, {
                <col class="w-full gap-xs">
                    <property_row label="Quality">
                        <number_field label="Quality" value={&mut quality} range={1..=100} step={1} />
                    </property_row>
                    <property_row label="Folder">
                        <input label="Folder" value={&mut folder} />
                    </property_row>
                </col>
            });
            ui.local_mut("export", init, |state| *state = (quality, folder));
        },
    );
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
        "vertical-separator",
        "Vertical separator",
        "Separate groups in a toolbar.",
        imperative: |ui, theme| {
            let height = ui.theme().control_height_sm;
            ui.row().h(height).items_center().gap(theme.spacing.small).children(|ui| {
                ui.text("Page 3");
                vertical_separator(ui, theme);
                ui.text("100%");
            });
        },
        declarative: |ui, theme| {
            let height = ui.theme().control_height_sm;
            view!(ui, theme, {
                <row h={height} class="gap-sm items-center">
                    <text>"Page 3"</text>
                    <vertical_separator />
                    <text>"100%"</text>
                </row>
            });
        },
    );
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
    sample!("window-frame", "Window frame", "Draw the title bar and window controls.", |ui, theme| {
        let mut state = ui.local("title-bar", TitleBarState::default);
        let config = TitleBarConfig {
            title: "Fieldnote Studio",
            workspace_top_padding: 12.,
            icon: None,
            labels: TitleBarLabels { minimize: "Minimize", maximize: "Maximize", close: "Close" },
            native_pointer: None,
            corner_radius: 8.,
        };
        window_frame(ui, theme, config, &mut state, |ui| {
            ui.column().fill().center().children(|ui| {
                ui.text("Workspace").text_color(theme.palette.secondary_text);
            });
        });
        ui.local_mut("title-bar", TitleBarState::default, |value| *value = state);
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
        ui.column().w_fill().h(320).children(|ui| list.show(ui, theme, &items, labels));
        ui.local_mut("nodes", CommandList::default, |kept| *kept = list);
    });
    sample!(
        "sidebar-group",
        "Sidebar group",
        "Add an item from the name of its group.",
        imperative: |ui, theme| {
            let mut page = ui.local("page", || 0);
            ui.column().w_fill().p(theme.spacing.small).bg(theme.palette.rail).children(|ui| {
                sidebar_group_with_action(ui, theme, "Workflows", (IconName::Plus, "New workflow"), |ui| {
                    sidebar_item(ui, theme, &mut page, 0, "Product photos", Some(IconName::Image));
                    sidebar_item(ui, theme, &mut page, 1, "Contact sheet", Some(IconName::Image));
                });
            });
            ui.local_mut("page", || 0, |value| *value = page);
        },
        declarative: |ui, theme| {
            let mut page = ui.local("page", || 0);
            view!(ui, theme, {
                <col class="w-full p-sm bg-rail">
                    <sidebar_group title="Workflows" action={(IconName::Plus, "New workflow")}>
                        <sidebar_item value={&mut page} id={0} label="Product photos" icon={Some(IconName::Image)} />
                        <sidebar_item value={&mut page} id={1} label="Contact sheet" icon={Some(IconName::Image)} />
                    </sidebar_group>
                </col>
            });
            ui.local_mut("page", || 0, |value| *value = page);
        },
    );
    sample!(
        "identifier-label",
        "Identifier label",
        "Keep the distinguishing suffix of a long name.",
        imperative: |ui, theme| {
            let p = theme.palette;
            let ink = if theme.glass { p.text.mix(p.primary, 0.25) } else { p.text };
            ui.column().w(180.).gap(6.).children(|ui| {
                for end in ["en", "ja"] {
                    identifier_label(
                        ui,
                        end,
                        &format!("recordings/event-rehearsal-{end}.wav"),
                        cpui::Font::mono(13.),
                        ink,
                    );
                }
            });
        },
        declarative: |ui, theme| {
            let p = theme.palette;
            let ink = if theme.glass { p.text.mix(p.primary, 0.25) } else { p.text };
            view!(ui, theme, {
                <col class="w-[180] gap-[6]">
                    for end in ["en", "ja"] {
                        <identifier_label
                            key={end}
                            text={&format!("recordings/event-rehearsal-{end}.wav")}
                            font={cpui::Font::mono(13.)}
                            color={ink}
                        />
                    }
                </col>
            });
        },
    );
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
        imperative: |ui, theme| {
            let mut value = ui.local("percent", || 100);
            percent_slider(ui, theme, "Scale (%)", &mut value, 25..=200);
            ui.local_mut("percent", || 100, |current| *current = value);
        },
        declarative: |ui, theme| {
            let mut value = ui.local("percent", || 100);
            view!(ui, theme, {
                <percent_slider label="Scale (%)" value={&mut value} range={25..=200} />
            });
            ui.local_mut("percent", || 100, |current| *current = value);
        },
    );
    sample!(
        "notifications",
        "Notifications",
        "Mark unread messages without moving the button.",
        imperative: |ui, theme| {
            ui.row().gap(8.).children(|ui| {
                notification_button(ui, theme, "Messages", false, false, false);
                notification_button(ui, theme, "Unread messages", true, false, false);
                notification_button(ui, theme, "Close messages", false, true, false);
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <row class="gap-2">
                    <notification_button label="Messages" />
                    <notification_button label="Unread messages" unread />
                    <notification_button label="Close messages" open />
                </row>
            });
        },
    );
    sample!(
        "step-meter",
        "Step meter",
        "Compare completed steps with the total.",
        imperative: |ui, theme| {
            ui.column().w_fill().gap(8.).children(|ui| {
                step_meter(ui, theme, "Setup", 0, 4);
                step_meter(ui, theme, "Setup", 2, 4);
                step_meter(ui, theme, "Setup", 4, 4);
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <col class="w-full gap-2">
                    <step_meter label="Setup" done={0} total={4} />
                    <step_meter label="Setup" done={2} total={4} />
                    <step_meter label="Setup" done={4} total={4} />
                </col>
            });
        },
    );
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
    sample!(
        "waterfall",
        "Waterfall",
        "See what ran when, what waited and what was slow.",
        imperative: |ui, theme| {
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
        },
        declarative: |ui, theme| {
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
            view!(ui, theme, {
                <waterfall label="Photo export" lanes={&lanes} least={100} format={&|ms| format!("{ms} ms")} />
            });
        },
    );
    sample!(
        "progress",
        "Progress",
        "Show how much of a task is complete.",
        imperative: |ui, theme| {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.text("Downloading · 65%");
                progress(ui, theme, ReadoutTone::Active, "Download", Some(0.65));
            });
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <col class="w-full gap-2">
                    <text>"Downloading · 65%"</text>
                    <progress tone={ReadoutTone::Active} label="Download" value={Some(0.65)} />
                </col>
            });
        },
    );
    sample!(
        "toggle",
        "Toggle",
        "Keep an independent action pressed.",
        imperative: |ui, theme| {
            let mut active = ui.local("details", || true);
            toggle(ui, theme, "Details", &mut active, ToggleOptions::default());
            ui.local_mut("details", || true, |v| *v = active);
        },
        declarative: |ui, theme| {
            let mut active = ui.local("details", || true);
            view!(ui, theme, {
                <toggle label="Details" value={&mut active} />
            });
            ui.local_mut("details", || true, |v| *v = active);
        },
    );
    sample!(
        "select",
        "Select",
        "Choose one value without a search field.",
        imperative: |ui, theme| {
            let mut device = ui.local("device", || 0);
            let devices = [(0, "Headset"), (1, "Speakers"), (2, "HDMI")];
            select(ui, theme, "Output", &mut device, &devices, &[2]);
            ui.local_mut("device", || 0, |v| *v = device);
        },
        declarative: |ui, theme| {
            let mut device = ui.local("device", || 0);
            let devices = [(0, "Headset"), (1, "Speakers"), (2, "HDMI")];
            view!(ui, theme, {
                <select label="Output" value={&mut device} options={&devices} unavailable={&[2]} />
            });
            ui.local_mut("device", || 0, |v| *v = device);
        },
    );
    sample!(
        "segmented",
        "Segmented",
        "Choose one mode in place.",
        imperative: |ui, theme| {
            let mut mode = ui.local("mode", || 1);
            let items = [Segment::new(0, "Off"), Segment::new(1, "Auto"), Segment::new(2, "On")];
            segmented(ui, theme, "Captions", &mut mode, &items, false);
            ui.local_mut("mode", || 1, |v| *v = mode);
        },
        declarative: |ui, theme| {
            let mut mode = ui.local("mode", || 1);
            let items = [Segment::new(0, "Off"), Segment::new(1, "Auto"), Segment::new(2, "On")];
            view!(ui, theme, {
                <segmented label="Captions" value={&mut mode} items={&items} />
            });
            ui.local_mut("mode", || 1, |v| *v = mode);
        },
    );
    sample!(
        "field",
        "Field",
        "Keep a hint visible during validation with show_hint_on_error.",
        imperative: |ui, theme| {
            let mut name = ui.local("plan", String::new);
            let error = name.trim().is_empty().then_some("Enter a plan name.");
            let options = FieldOptions {
                required: true,
                hint: Some("Shown in the list."),
                error,
                show_hint_on_error: true,
            };
            field(ui, theme, "Plan", options, |ui| {
                input(ui, theme, "Plan", &mut name, EditMode::Editable);
            });
            ui.local_mut("plan", String::new, |v| *v = name);
        },
        declarative: |ui, theme| {
            let mut name = ui.local("plan", String::new);
            let error = name.trim().is_empty().then_some("Enter a plan name.");
            view!(ui, theme, {
                <field label="Plan" required hint="Shown in the list." error={error} show_hint_on_error>
                    <input label="Plan" value={&mut name} />
                </field>
            });
            ui.local_mut("plan", String::new, |v| *v = name);
        },
    );
    sample!(
        "empty",
        "Empty",
        "Use the default search layout or choose an unconfigured resource.",
        imperative: |ui, theme| {
            let kind = EmptyKind::Unconfigured { icon: IconName::Settings, compact: false };
            empty(ui, theme, kind, "No output device", "Add a device to play audio.", |ui| {
                ui.button("Add device").outline();
            });
        },
        declarative: |ui, theme| {
            let kind = EmptyKind::Unconfigured { icon: IconName::Settings, compact: false };
            view!(ui, theme, {
                <empty kind={kind} title="No output device" hint="Add a device to play audio.">
                    <button variant="outline">"Add device"</button>
                </empty>
            });
        },
    );
    sample!(
        "popover",
        "Popover",
        "Fit the filters to their content or set a width for a full-width input.",
        imperative: |ui, theme| {
            let (trigger, edit) = ui.row().w_fill().gap(theme.spacing.small).children(|ui| {
                let filters = ui.button("Filters").outline().w_fill().response();
                let rename = ui.button("Rename").outline().w_fill().response();
                (filters, rename)
            });
            let mut installed = ui.local("installed", || true);
            popover(ui, theme, &trigger, None, |ui| {
                checkbox(ui, theme, "Installed only", &mut installed, false, false);
                if ui.button("Apply").primary().clicked() {
                    ui.close_popover();
                }
            });
            let mut name = ui.local("name", String::new);
            popover(ui, theme, &edit, 220., |ui| {
                input(ui, theme, "Name", &mut name, EditMode::Editable);
            });
            ui.local_mut("name", String::new, |v| *v = name);
            ui.local_mut("installed", || true, |v| *v = installed);
        },
        declarative: |ui, theme| {
            let (trigger, edit) = ui.row().w_fill().gap(theme.spacing.small).children(|ui| {
                let filters = ui.button("Filters").outline().w_fill().response();
                let rename = ui.button("Rename").outline().w_fill().response();
                (filters, rename)
            });
            let mut installed = ui.local("installed", || true);
            view!(ui, theme, {
                <popover trigger={&trigger}>
                    <checkbox label="Installed only" value={&mut installed} />
                    <button variant="primary" on_click={ui.close_popover()}>"Apply"</button>
                </popover>
            });
            let mut name = ui.local("name", String::new);
            view!(ui, theme, {
                <popover trigger={&edit} width={220.}>
                    <input label="Name" value={&mut name} />
                </popover>
            });
            ui.local_mut("name", String::new, |v| *v = name);
            ui.local_mut("installed", || true, |v| *v = installed);
        },
    );
    sample!(
        "context-menu",
        "Context Menu",
        "Right-click a report to pin it.",
        imperative: |ui, theme| {
            let mut pinned = ui.local("pin", || false);
            let target = ui.button(if pinned { "Report (pinned)" } else { "Report" }).outline().response();
            let pin = MenuItemOptions { checked: Some(pinned), ..Default::default() };
            context_menu(ui, theme, &target, |ui| {
                if menu_item(ui, theme, "Pin", pin).clicked() { pinned = !pinned; }
            });
            ui.local_mut("pin", || false, |v| *v = pinned);
        },
        declarative: |ui, theme| {
            let mut pinned = ui.local("pin", || false);
            let target = ui.button(if pinned { "Report (pinned)" } else { "Report" }).outline().response();
            let pin = MenuItemOptions { checked: Some(pinned), ..Default::default() };
            view!(ui, theme, {
                <context_menu target={&target}>
                    <menu_item label="Pin" options={pin} on_click={pinned = !pinned} />
                </context_menu>
            });
            ui.local_mut("pin", || false, |v| *v = pinned);
        },
    );
    sample!(
        "dropdown-menu",
        "Dropdown Menu",
        "Group commands and show unavailable actions.",
        imperative: |ui, theme| {
            let trigger = ui.button("Options").outline().response();
            let mut pinned = ui.local("pin", || false);
            let pin = MenuItemOptions { checked: Some(pinned), ..Default::default() };
            let delete = MenuItemOptions { destructive: true, disabled_reason: Some("Read only"), ..Default::default() };
            dropdown_menu(ui, theme, &trigger, |ui| {
                menu_heading(ui, theme, "View", &[]);
                if menu_item(ui, theme, "Pin", pin).clicked() {
                    pinned = !pinned;
                }
                menu_separator(ui, theme);
                menu_item(ui, theme, "Delete", delete);
            });
            ui.local_mut("pin", || false, |v| *v = pinned);
        },
        declarative: |ui, theme| {
            let trigger = ui.button("Options").outline().response();
            let mut pinned = ui.local("pin", || false);
            let pin = MenuItemOptions { checked: Some(pinned), ..Default::default() };
            let delete = MenuItemOptions { destructive: true, disabled_reason: Some("Read only"), ..Default::default() };
            view!(ui, theme, {
                <dropdown_menu trigger={&trigger}>
                    <menu_heading label="View" />
                    <menu_item label="Pin" options={pin} on_click={pinned = !pinned} />
                    <menu_separator />
                    <menu_item label="Delete" options={delete} />
                </dropdown_menu>
            });
            ui.local_mut("pin", || false, |v| *v = pinned);
        },
    );
    sample!(
        "sheet",
        "Sheet",
        "Open a modal side panel over the workspace.",
        imperative: |ui, theme| {
            if ui.button("Review").outline().clicked() {
                ui.open_dialog("review");
            }
            sheet(ui, theme, "review", "Model terms", SheetEdge::Right, 264., |ui| {
                ui.scroll().fill().children(|ui| {
                    ui.text("Review the license before use.");
                });
                sheet_footer(ui, theme, |ui| {
                    let close = ui.button("Close").outline().response();
                    focus_when_shown(ui, &close);
                    if close.clicked() {
                        ui.close_dialog("review");
                    }
                });
            });

        },
        declarative: |ui, theme| {
            if ui.button("Review").outline().clicked() {
                ui.open_dialog("review");
            }
            view!(ui, theme, {
                <sheet key="review" title="Model terms" edge={SheetEdge::Right} width={264.}>
                    { ui.scroll().fill().children(|ui| { ui.text("Review the license before use."); }); }
                    <sheet_footer>
                        <button variant="outline" on_response={|r| focus_when_shown(ui, &r)}
                            on_click={ui.close_dialog("review")}>"Close"</button>
                    </sheet_footer>
                </sheet>
            });

        },
    );
    sample!(
        "combobox",
        "Combobox",
        "Filter a list and select one option.",
        imperative: |ui, theme| {
            let mut language = ui.local("language", || 0);
            let options = [(0, "English"), (1, "Japanese")];
            combobox(ui, theme, "Language", "Select language", &mut language, &options);
            ui.local_mut("language", || 0, |value| *value = language);
        },
        declarative: |ui, theme| {
            let mut language = ui.local("language", || 0);
            let options = [(0, "English"), (1, "Japanese")];
            view!(ui, theme, {
                <combobox label="Language" placeholder="Select language" value={&mut language} options={&options} />
            });
            ui.local_mut("language", || 0, |value| *value = language);
        },
    );
    sample!(
        "named-choice",
        "Named choice",
        "Filter options by hidden aliases as well as visible labels.",
        imperative: |ui, _theme| {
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
        },
        declarative: |ui, theme| {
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
            view!(ui, theme, {
                <named_choice
                    label="Language"
                    hint="Search by English or Japanese name"
                    value={&mut lang}
                    options={&options}
                />
            });
            ui.local_mut("named-lang", || 0, |value| *value = lang);
        },
    );
    sample!(
        "working-field",
        "Working field",
        "Show in-field loading progress without shifting layout.",
        imperative: |ui, theme| {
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
        },
        declarative: |ui, theme| {
            let mut voice = ui.local("working-voice", || "Aoi");
            let work = FieldWork {
                words: "Loading voices…".into(),
                fraction: Some(0.45),
                with_amount: Some("Loading voices… (45%)".into()),
                own: true,
            };
            let options = [("Aoi", "Aoi"), ("Sora", "Sora")];
            view!(ui, theme, {
                <working_field work={Some(&work)}>
                    { ui.select(&mut voice, &options).w_fill().disabled(true).aria_label("Voice"); }
                </working_field>
            });
            ui.local_mut("working-voice", || "Aoi", |value| *value = voice);
        },
    );
    sample!(
        "command",
        "Settings command",
        "Find a settings page and jump to it.",
        imperative: |ui, theme| {
            let pages = [(0, "Audio"), (1, "Display")];
            ui.column().w_fill().items_center().gap(theme.spacing.medium).children(|ui| {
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
        },
        declarative: |ui, theme| {
            let pages = [(0, "Audio"), (1, "Display")];
            let mut page = ui.local("command-page", || 0);
            view!(ui, theme, {
                <col class="w-full items-center gap-md">
                    <settings_command prompt="Find a setting" pages={&pages} on_select={|&id| { page = id; }} />
                    <text>{format!("{} settings", pages[page].1)}</text>
                </col>
            });
            ui.local_mut("command-page", || 0, |current| *current = page);
        },
    );
    sample!(
        "fold",
        "Accordion",
        "Reveal details without leaving the current view.",
        imperative: |ui, theme| {
            let mut open = ui.local("open", || false);
            fold(ui, theme, "Audio settings", &mut open, |ui| {
                ui.text("Input device");
            });
            ui.local_mut("open", || false, |value| *value = open);
        },
        declarative: |ui, theme| {
            let mut open = ui.local("open", || false);
            view!(ui, theme, {
                <fold title="Audio settings" open={&mut open}>
                    <text>"Input device"</text>
                </fold>
            });
            ui.local_mut("open", || false, |value| *value = open);
        },
    );
    sample!(
        "theme-preview",
        "Theme preview",
        "Show a theme in its own colors before the user chooses it.",
        imperative: |ui, theme| {
            let mut chosen = ui.local("chosen", || false);
            let preset = ALL_PRESETS[1];
            let card = ThemePreviewCard {
                name: preset.name(),
                palette: SegalPalette::from_colors(preset.colors),
                selected: chosen,
                disabled: false,
                description: Some("Color theme"),
            };
            if theme_preview_card(ui, theme, card).activated {
                chosen = !chosen;
            }
            ui.local_mut("chosen", || false, |value| *value = chosen);
        },
        declarative: |ui, theme| {
            let mut chosen = ui.local("chosen", || false);
            let preset = ALL_PRESETS[1];
            view!(ui, theme, {
                <theme_preview_card
                    name={preset.name()}
                    palette={SegalPalette::from_colors(preset.colors)}
                    selected={chosen}
                    description="Color theme"
                    on_activate={chosen = !chosen;}
                />
            });
            ui.local_mut("chosen", || false, |value| *value = chosen);
        },
    );
    sample!(
        "status",
        "Status readout",
        "Report a connection or task state in words.",
        imperative: |ui, theme| {
            status_readout(ui, theme, ReadoutTone::Warning, "Waiting for microphone access");
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <status_readout tone={ReadoutTone::Warning} message="Waiting for microphone access" />
            });
        },
    );
    sample!(
        "empty-search",
        "Empty search",
        "Offer a way to clear a search with no matches.",
        imperative: |ui, theme| {
            empty_search(ui, theme, "No results", "Try another keyword.", "Clear search");
        },
        declarative: |ui, theme| {
            view!(ui, theme, {
                <empty_search title="No results" hint="Try another keyword." action="Clear search" />
            });
        },
    );
}

// Sample the continuous ring between the other patterns' discrete steps.
#[cfg(any(target_arch = "wasm32", test))]
const SPINNER_FRAMES: u32 = SpinnerPattern::STEPS * 3;

// Render a complete cycle once so scrubbing never starts a second animation clock.
#[cfg(any(target_arch = "wasm32", test))]
fn spinner_frames(theme: SegalTheme) -> Vec<u32> {
    struct Cycle(SegalTheme, u32);
    impl App for Cycle {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().fill().gap(0.).bg(self.0.palette.canvas).children(|ui| {
                for step in 0..self.1 {
                    let elapsed = std::time::Duration::from_secs_f32((step as f32 + 0.5) / SPINNER_FRAMES as f32);
                    ui.row().w_fill().h(56.).center().gap(self.0.spacing.medium).children(|ui| {
                        for pattern in SpinnerPattern::ALL {
                            pattern.show_at(ui, &self.0, "Loading", SpinnerSize::Large, elapsed);
                        }
                    });
                }
            });
        }
    }
    let mut ctx = Context::new(theme.to_cpui_theme());
    // Reuse one raster for reduced motion so subpixel rounding cannot shimmer between rows.
    let count = if theme.motion.reduced { 1 } else { SPINNER_FRAMES };
    let mut target = Offscreen::with_fonts(300., 56. * count as f32, 2., &fonts()).unwrap().with_threads(1);
    ctx.frame(&mut target, &mut Cycle(theme, count));
    target.snapshot().pixels.clone()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn choice_fills_and_selected_tool_edges_use_the_control_accent() {
        samples(|spec| {
            if !matches!(spec.id, "slider" | "checkbox" | "radio-group" | "icon-controls") {
                return;
            }
            for preset in ALL_PRESETS {
                for glass in [false, true] {
                    let theme = showcase_theme(preset.colors).with_glass(glass);
                    let accent = theme.to_cpui_theme().accent;
                    let [r, g, b] = [accent.r, accent.g, accent.b].map(|v| (v * 255.).round() as u8);
                    let (_, _, pixels) = render_snapshot(theme, spec.id, spec.imperative, false);
                    assert!(
                        pixels.contains(&u32::from_be_bytes([255, r, g, b])),
                        "{} {} glass={glass}",
                        spec.id,
                        preset.id
                    );
                }
            }
        });
    }

    #[test]
    fn spinner_cycle_uses_each_presets_primary_for_every_pattern() {
        for preset in ALL_PRESETS {
            let theme = showcase_theme(preset.colors).with_reduced_motion(true);
            let pixels = spinner_frames(theme);
            let (rows, remainder) = pixels.as_chunks::<600>();
            assert!(remainder.is_empty());
            let c = theme.palette.primary;
            let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8);
            let primary = u32::from_be_bytes([255, r, g, b]);
            let stride = 2. * (36. + theme.spacing.medium);
            for (index, pattern) in SpinnerPattern::ALL.iter().enumerate() {
                let x = (300. + (index as f32 - 2.) * stride).round() as usize;
                assert!(rows.iter().any(|row| row[x - 36..x + 36].contains(&primary)), "{} {pattern:?}", preset.id);
            }
        }
    }

    #[test]
    fn spinner_timeline_changes_only_with_motion_enabled() {
        for reduced in [false, true] {
            let pixels = spinner_frames(SegalTheme::default().with_reduced_motion(reduced));
            let (frames, remainder) = pixels.as_chunks::<{ 600 * 112 }>();
            assert!(remainder.is_empty());
            if reduced {
                assert_eq!(frames.len(), 1);
                assert!(frames[0].iter().any(|&pixel| pixel != frames[0][0]));
            } else {
                assert_eq!(frames.len(), SPINNER_FRAMES as usize);
                assert!(frames.windows(2).all(|pair| pair[0] != pair[1]));
            }
        }
    }

    #[test]
    fn glass_changes_each_component_on_a_plain_canvas() {
        // Bypass the sample background so it cannot hide a missing control style.
        struct Isolated(SegalTheme, Draw, Option<f32>);
        impl App for Isolated {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let Self(theme, draw, width) = self;
                if let Some(width) = *width {
                    ui.column().fill().center().children(|ui| {
                        ui.column().w(width).items_center().children(|ui| draw(ui, theme));
                    });
                } else {
                    draw(ui, theme);
                }
            }
        }
        let mut unchanged = Vec::new();
        for preset in ["graphite", "paper"] {
            let base = SegalTheme::for_setting(preset, "#123456", "#abcdef").with_reduced_motion(true);
            samples(|spec| {
                let render = |glass| {
                    let theme = base.with_glass(glass);
                    let mut ctx = Context::new(theme.to_cpui_theme());
                    let mut app = Isolated(theme, spec.imperative, column(spec.id));
                    let mut target =
                        Offscreen::with_fonts(300., height(spec.id), 1., &fonts()).unwrap().with_threads(1);
                    for _ in 0..3 {
                        ctx.frame(&mut target, &mut app);
                    }
                    target.snapshot().pixels.clone()
                };
                let changed = render(false).iter().zip(render(true)).filter(|(x, y)| **x != *y).count();
                if changed == 0 {
                    unchanged.push(format!("{preset}/{}", spec.id));
                }
            });
        }
        assert!(unchanged.is_empty(), "missing glass style: {unchanged:?}");
    }

    #[test]
    fn glass_is_opt_in_for_light_and_dark_panels() {
        for id in ["graphite", "paper"] {
            let preset = ALL_PRESETS.iter().find(|p| p.id == id).unwrap();
            let base = showcase_theme(preset.colors);
            assert!(!base.glass);
            let glass = base.with_glass(true);
            assert_eq!(glass.palette, base.palette);
            assert_eq!(glass.with_glass(false), base);
            for panel in ["shell", "setup", "profiles", "dashboard", "settings"] {
                let plain = templates::snapshot(panel, base).unwrap();
                let tinted = templates::snapshot(panel, glass).unwrap();
                let changed = plain.iter().zip(&tinted).filter(|(a, b)| a != b).count();
                // A changed icon or border alone should not pass for a glass panel.
                assert!(changed > plain.len() / 10, "{id} {panel}: {changed} pixels");
                if panel == "setup" {
                    // Check the modal itself, independently of the dimmed sidebar.
                    let center = |pixels: &[u32]| pixels[300 * 960 + 480];
                    assert_ne!(center(&plain), center(&tinted), "{id} dialog");
                }
            }
        }
    }

    #[test]
    fn all_declarative_showcase_samples_match_imperative_pixels_across_all_presets() {
        let mut checked = 0usize;
        samples(|spec| {
            let Some((declarative, _)) = spec.declarative else {
                return;
            };
            checked += 1;
            for &preset in ALL_PRESETS {
                let (imp_w, imp_h, imp_pixels) =
                    render_snapshot(showcase_theme(preset.colors), spec.id, spec.imperative, false);
                let (dec_w, dec_h, dec_pixels) =
                    render_snapshot(showcase_theme(preset.colors), spec.id, declarative, false);
                assert_eq!(imp_w, dec_w, "{} ({}): width mismatch", spec.id, preset.id);
                assert_eq!(imp_h, dec_h, "{} ({}): height mismatch", spec.id, preset.id);
                let diff = imp_pixels.iter().zip(dec_pixels.iter()).filter(|(a, b)| a != b).count();
                assert_eq!(
                    diff, 0,
                    "{} ({}): {diff} pixels differed between imperative and declarative",
                    spec.id, preset.id
                );
            }
        });
        assert_eq!(checked, if cfg!(feature = "cpui-05") { 61 } else { 51 });
    }

    #[test]
    fn all_showcase_samples_render_for_wasm_preview() {
        let preset = PRESETS[0];
        let mut total = 0usize;
        samples(|spec| {
            total += 1;
            let draw = spec.declarative.map(|(draw, _)| draw).unwrap_or(spec.imperative);
            let (w, h, pixels) = render_snapshot(showcase_theme(preset.colors), spec.id, draw, false);
            assert_eq!(w, 600, "{}: expected 600 px width", spec.id);
            assert_eq!(h, (height(spec.id) * 2.) as u32, "{}: unexpected height", spec.id);
            let first = pixels[0];
            assert!(pixels.iter().any(|&p| p != first), "{}: preview rendered a uniform blank frame", spec.id);
        });
        assert_eq!(total, if cfg!(feature = "cpui-05") { 74 } else { 64 });

        // Verify the tooltip sample shows its tooltip bubble in the clock-free preview path.
        fn button_only(ui: &mut Ui<'_>, _theme: &SegalTheme) {
            ui.button("Archive").outline();
        }
        let (_, _, plain) = render_snapshot(showcase_theme(preset.colors), "tooltip", button_only, false);
        let mut with_tip = None;
        samples(|spec| {
            if spec.id == "tooltip" {
                with_tip = Some(render_snapshot(showcase_theme(preset.colors), spec.id, spec.imperative, false).2);
            }
        });
        let with_tip = with_tip.expect("tooltip sample exists");
        let diff = plain.iter().zip(with_tip.iter()).filter(|(a, b)| a != b).count();
        assert!(diff > 500, "tooltip preview did not draw its tooltip bubble ({diff} differing pixels)");
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;

    thread_local! {
        static PENDING: RefCell<Option<(SegalTheme, bool)>> = const { RefCell::new(None) };
        static WAKER: RefCell<Option<cpui::Waker>> = const { RefCell::new(None) };
    }

    pub(super) fn apply_config(ui: &mut Ui<'_>, theme: &mut SegalTheme) -> Option<bool> {
        WAKER.with_borrow_mut(|slot| {
            slot.get_or_insert_with(|| ui.waker());
        });
        let (next, declarative) = PENDING.take()?;
        *theme = next;
        ui.set_theme(theme.to_cpui_theme());
        Some(declarative)
    }

    fn theme(id: &str, reduced: bool) -> Result<SegalTheme, JsValue> {
        let preset = ALL_PRESETS.iter().find(|p| p.id == id).ok_or("Unknown theme")?;
        Ok(showcase_theme(preset.colors).with_reduced_motion(reduced))
    }

    #[wasm_bindgen]
    pub fn custom_palette(base: &str, accent: &str, light: bool) -> Result<Vec<String>, JsValue> {
        let colors = ThemeColors::from_hex(base, accent).ok_or("Invalid color")?.with_light(light);
        let p = SegalTheme::from_colors(colors).palette;
        Ok([p.surface, p.primary, p.text, p.on_primary].into_iter().map(hex).collect())
    }

    // Use the same samples for selection keyframes and the motion catalog.
    #[wasm_bindgen]
    pub fn sample_curves() -> Vec<f32> {
        MotionCurve::ALL.into_iter().flat_map(|curve| (0..=100).map(move |i| curve.sample(i as f32 / 100.))).collect()
    }

    // One triplet per card in the same order as the generated catalog.
    #[wasm_bindgen]
    pub fn sample_motion(reduced: bool, elapsed_ms: f32) -> Vec<f32> {
        let motion = SegalTheme::default().with_reduced_motion(reduced).motion;
        MotionPreset::ALL
            .into_iter()
            .flat_map(|preset| {
                let spec = motion.preset(preset);
                let value = spec.sample(elapsed_ms / spec.duration_ms.max(1) as f32);
                [value.opacity, value.scale, value.offset_x]
            })
            .collect()
    }

    #[wasm_bindgen]
    pub fn render_frame(
        kind: &str,
        preset: &str,
        width: u32,
        height: u32,
        active: usize,
        choice: usize,
        glass: bool,
        slots: &mut [f32],
    ) -> Result<Vec<u8>, JsValue> {
        let (pixels, layout) =
            showcase_chrome::render(kind, theme(preset, true)?.with_glass(glass), width, height, active, choice)
                .ok_or("Invalid surface")?;
        slots.get_mut(..layout.len()).ok_or("Not enough slots")?.copy_from_slice(&layout);
        Ok(rgba(pixels))
    }

    #[wasm_bindgen]
    pub fn render_preview(
        id: &str,
        preset: &str,
        reduced: bool,
        declarative: bool,
        glass: bool,
    ) -> Result<Vec<u8>, JsValue> {
        let theme = theme(preset, reduced)?.with_glass(glass);
        if id == "spinner-cycle" {
            return Ok(rgba(spinner_frames(theme)));
        }
        if let Some(id) = id.strip_prefix("template-") {
            let pixels = templates::snapshot(id, theme.with_reduced_motion(true)).ok_or("Unknown template")?;
            return Ok(rgba(pixels));
        }
        let mut found = None;
        samples(|spec| {
            if spec.id == id {
                found = Some((spec.imperative, spec.declarative));
            }
        });
        let (imperative, declarative_draw) = found.ok_or("Unknown component")?;
        let draw = if declarative { declarative_draw.unwrap_or(imperative) } else { imperative };
        let (_, _, pixels) = render_snapshot(theme, id, draw, reduced);
        Ok(rgba(pixels))
    }

    fn rgba(pixels: Vec<u32>) -> Vec<u8> {
        let mut rgba = Vec::with_capacity(pixels.len() * 4);
        for pixel in pixels {
            let [_, r, g, b] = pixel.to_be_bytes();
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
        rgba
    }

    #[wasm_bindgen]
    pub fn configure(preset: &str, reduced: bool, declarative: bool, glass: bool) -> Result<(), JsValue> {
        PENDING.set(Some((theme(preset, reduced)?.with_glass(glass), declarative)));
        WAKER.with_borrow(|slot| {
            if let Some(waker) = slot {
                waker.wake();
            }
        });
        Ok(())
    }

    #[wasm_bindgen]
    pub fn start(id: &str, preset: &str, reduced: bool, declarative: bool, glass: bool) -> Result<(), JsValue> {
        let theme = theme(preset, reduced)?.with_glass(glass);
        let options =
            cpui::Options::new("SEGAL").canvas("cpui").theme(theme.to_cpui_theme()).font(cpui::FontSpec::Bytes(FONT));
        if let Some(id) = id.strip_prefix("template-") {
            let app = templates::Template::new(id, theme).ok_or("Unknown template")?;
            return cpui::run(options, app).map_err(|error| JsValue::from_str(&error.to_string()));
        }
        let mut found = None;
        samples(|spec| {
            if spec.id == id {
                found = Some((spec.imperative, spec.declarative));
            }
        });
        let (imperative, declarative_draw) = found.ok_or("Unknown component")?;
        cpui::run(
            options,
            Sample {
                imperative,
                declarative: declarative_draw,
                use_declarative: declarative,
                dropdown: id == "dropdown-menu",
                picker: matches!(id, "date-picker" | "date-range-picker"),
                segmented: id == "segmented",
                theme,
                width: column(id),
            },
        )
        .map_err(|error| JsValue::from_str(&error.to_string()))
    }
}
