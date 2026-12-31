//! Run with `cargo run --locked --example gallery`.
use cpui::{App, Options, Ui};
use segal_cpui::cpui;
use segal_cpui::{
    ALL_PRESETS, AvatarSize, ConfirmDialog, EditMode, FontConfig, RadioLayout, ReadoutTone, SegalTheme, SkeletonShape,
    SpinnerSize, SwitchOptions, ThemeColors, ToastPlacement, ToastTone, avatar, checkbox, combobox, confirm_dialog,
    input, kbd, place_toasts, progress, radio_group, scaled_switch, section_header, setting_group, setting_row,
    skeleton, slider, spinner, status_badge, status_readout, table, textarea, toast, tooltip,
};

const SCALES: &[(i64, &str)] = &[(40, "40%"), (75, "75%"), (100, "100%"), (125, "125%"), (150, "150%"), (200, "200%")];

const NOTICES: &[(ToastTone, &str)] = &[
    (ToastTone::Info, "Information"),
    (ToastTone::Success, "Success"),
    (ToastTone::Warning, "Warning"),
    (ToastTone::Failed, "Error"),
];

struct Gallery {
    selected: Option<usize>,
    name: String,
    notes: String,
    items: [bool; 2],
    alerts: &'static str,
    volume: i32,
    notice: ToastTone,
    colors: ThemeColors,
    theme: SegalTheme,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            alerts: "mentions",
            items: [true, false],
            notes: String::new(),
            name: String::new(),
            selected: Some(0),
            volume: 65,
            notice: ToastTone::Info,
            colors: ThemeColors::DEFAULT,
            theme: SegalTheme::default(),
        }
    }
}

impl App for Gallery {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let mut colors = self.colors;
        let mut scale = self.theme.ui_scaling_percent;
        let mut reduced = self.theme.motion.reduced;
        let theme = &self.theme;
        place_toasts(ui, theme, ToastPlacement::Settings, 0.0, 0.0);
        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().p(theme.spacing.large).gap(theme.spacing.medium).children(|ui| {
                section_header(ui, theme, "SEGAL gallery", Some("Resize the window to compare settings layouts."));
                setting_group(ui, theme, "Appearance", |ui| {
                    setting_row(ui, theme, "Theme", None, |ui| {
                        let themes =
                            ALL_PRESETS.iter().map(|preset| (preset.colors, preset.name())).collect::<Vec<_>>();
                        combobox(ui, theme, "Theme", "Choose a theme", &mut colors, &themes);
                    });
                    setting_row(ui, theme, "UI scale", None, |ui| {
                        combobox(ui, theme, "UI scale", "Choose a scale", &mut scale, SCALES);
                    });
                    setting_row(ui, theme, "Reduce motion", None, |ui| {
                        let options = SwitchOptions { name: Some("Reduce motion"), ..Default::default() };
                        scaled_switch(ui, theme, &mut reduced, "", options);
                    });
                    if ui.button("Reset theme and scale…").clicked() {
                        ui.open_dialog("reset");
                    }
                });
                setting_group(ui, theme, "Slider", |ui| {
                    ui.text(format!("Volume · {}%", self.volume));
                    slider(ui, theme, "Volume", &mut self.volume, 0..=100, Some(5), false);
                });
                setting_group(ui, theme, "Progress", |ui| {
                    ui.text("Downloading · 60%");
                    progress(ui, theme, ReadoutTone::Active, "Downloading", Some(0.6));
                    ui.text("Connecting…");
                    progress(ui, theme, ReadoutTone::Info, "Connecting", None);
                });
                setting_group(ui, theme, "Notifications", |ui| {
                    setting_row(ui, theme, "Tone", None, |ui| {
                        combobox(ui, theme, "Tone", "Choose a tone", &mut self.notice, NOTICES);
                    });
                    if ui.button("Show notification").primary().clicked() {
                        let message = match self.notice {
                            ToastTone::Info => "Preview: Download queued",
                            ToastTone::Success => "Preview: Download complete",
                            ToastTone::Warning => "Preview: Low disk space",
                            ToastTone::Failed => "Preview: Download failed",
                        };
                        toast(ui, self.notice, message);
                    }
                });
                setting_group(ui, theme, "Radio group", |ui| {
                    let choices = [("all", "All", false), ("mentions", "Mentions", false), ("none", "None", true)];
                    radio_group(ui, theme, "Alerts", &mut self.alerts, &choices, RadioLayout::Horizontal);
                });
                setting_group(ui, theme, "Checkbox", |ui| {
                    let items = &mut self.items;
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
                });
                setting_group(ui, theme, "Kbd", |ui| {
                    ui.row().items_center().gap(theme.spacing.large).children(|ui| {
                        kbd(ui, theme, &["Esc"]);
                        kbd(ui, theme, &["Ctrl", "Shift", "P"]);
                    });
                });
                setting_group(ui, theme, "Textarea", |ui| {
                    textarea(ui, theme, "Notes", &mut self.notes, 3, EditMode::Editable);
                });
                setting_group(ui, theme, "Input", |ui| {
                    input(ui, theme, "Display name", &mut self.name, EditMode::Editable);
                });
                setting_group(ui, theme, "Spinner", |ui| {
                    ui.row().items_center().gap(theme.spacing.large).children(|ui| {
                        for size in [SpinnerSize::Small, SpinnerSize::Medium, SpinnerSize::Large] {
                            spinner(ui, theme, "Loading", size);
                        }
                    });
                });
                setting_group(ui, theme, "Skeleton", |ui| {
                    ui.column().w(220).gap(theme.spacing.small).children(|ui| {
                        ui.row().w_fill().items_center().gap(theme.spacing.small).children(|ui| {
                            skeleton(ui, theme, "Profile", SkeletonShape::Circle(36.));
                            skeleton(ui, theme, "Name", SkeletonShape::Line);
                        });
                        skeleton(ui, theme, "Details", SkeletonShape::Card(52.));
                    });
                });
                setting_group(ui, theme, "Tooltip", |ui| {
                    let button = ui.button("Archive").outline().response();
                    tooltip(ui, theme, &button, "Move to archive");
                });
                setting_group(ui, theme, "Avatar", |ui| {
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
                setting_group(ui, theme, "Table", |ui| {
                    let columns = [cpui::TableColumn::new("Service"), cpui::TableColumn::new("Status")];
                    let rows = [("Audio", ReadoutTone::Active, "Ready"), ("Video", ReadoutTone::Warning, "Retry")];
                    table(ui, theme, &columns, rows.len(), &mut self.selected, |row, i| {
                        let (name, tone, state) = rows[i];
                        row.text(name);
                        row.cell(|ui| status_badge(ui, theme, tone, state));
                    });
                });
                status_readout(
                    ui,
                    theme,
                    ReadoutTone::Warning,
                    "Preview only. Changes last until you close the gallery.",
                );
            });
        });
        let reset = ConfirmDialog {
            title: "Reset theme and scale?",
            description: Some("Return to Graphite at 100% scale. Motion and notification settings will stay the same."),
            cancel: "Cancel",
            confirm: "Reset",
            destructive: true,
        };
        if confirm_dialog(ui, theme, "reset", reset) {
            colors = ThemeColors::DEFAULT;
            scale = 100;
        }
        if (colors, scale, reduced) != (self.colors, theme.ui_scaling_percent, theme.motion.reduced) {
            self.colors = colors;
            self.theme = SegalTheme::from_colors(self.colors).with_ui_scaling(scale).with_reduced_motion(reduced);
            ui.set_theme(self.theme.to_cpui_theme());
            ui.request_repaint();
        }
    }
}

fn main() -> Result<(), cpui::Error> {
    let gallery = Gallery::default();
    let options = Options::new("SEGAL gallery")
        .size(900, 720)
        .theme(gallery.theme.to_cpui_theme())
        .fonts(FontConfig::default().to_cpui_font_set());
    cpui::run(options, gallery)
}

#[test]
fn keyboard_changes_the_preview() {
    use cpui::{Context, Key, Offscreen};
    let mut app = Gallery::default();
    let mut ctx = Context::new(app.theme.to_cpui_theme());
    ctx.set_window_focused(true);
    let mut target = Offscreen::new(900.0, 720.0, 1.0).unwrap();
    ctx.frame(&mut target, &mut app);
    let mut key = |key| {
        ctx.input.keys.push(key);
        ctx.frame(&mut target, &mut app);
        ctx.frame(&mut target, &mut app);
    };
    key(Key::Tab); // The heading's information button.
    for _ in 0..2 {
        key(Key::Tab);
        key(Key::Down);
        key(Key::Down);
        key(Key::Enter);
    }
    key(Key::Tab);
    key(Key::Space);
    let colors = ALL_PRESETS[1].colors;
    let palette = SegalTheme::from_colors(colors).palette;
    assert_eq!(app.colors, colors);
    assert_eq!(ctx.theme().background, palette.canvas);
    assert_eq!(ctx.theme().accent, palette.primary);
    assert_eq!(app.theme.ui_scaling_percent, 125);
    assert_eq!(ctx.theme().motion, 0.0);
}

#[test]
fn resetting_the_preview_requires_confirmation_and_keeps_accessibility_settings() {
    use cpui::{Context, Key, Offscreen};
    let colors = ALL_PRESETS[1].colors;
    let theme = SegalTheme::from_colors(colors).with_ui_scaling(125).with_reduced_motion(true);
    let mut app = Gallery { colors, theme, notice: ToastTone::Warning, ..Default::default() };
    let mut ctx = Context::new(theme.to_cpui_theme());
    ctx.set_window_focused(true);
    let mut target = Offscreen::new(900.0, 720.0, 1.0).unwrap();
    ctx.frame(&mut target, &mut app);
    let mut press = |app: &mut Gallery, key| {
        ctx.input.keys.push(key);
        ctx.frame(&mut target, app);
        ctx.frame(&mut target, app);
        let tree = ctx.accessibility();
        tree.nodes.iter().find(|(id, _)| *id == tree.focus).and_then(|(_, n)| n.label().map(str::to_owned))
    };
    let trigger = Some("Reset theme and scale…");
    assert!((0..10).any(|_| press(&mut app, Key::Tab).as_deref() == trigger));
    assert_eq!(press(&mut app, Key::Enter).as_deref(), Some("Cancel"));
    assert_eq!(press(&mut app, Key::Escape).as_deref(), trigger);
    assert_eq!(app.colors, colors);
    assert_eq!(app.theme.ui_scaling_percent, 125);

    press(&mut app, Key::Enter);
    assert_eq!(press(&mut app, Key::Tab).as_deref(), Some("Reset"));
    assert_eq!(press(&mut app, Key::Enter).as_deref(), trigger);
    assert_eq!(app.colors, ThemeColors::DEFAULT);
    assert_eq!(app.theme.ui_scaling_percent, 100);
    assert_eq!(ctx.theme().background, SegalTheme::default().to_cpui_theme().background);
    assert!(app.theme.motion.reduced);
    assert_eq!(app.notice, ToastTone::Warning);
}

#[test]
fn the_keyboard_can_preview_an_error_notification() {
    use cpui::accesskit::{Live, Role};
    use cpui::{Context, Key, Offscreen};
    let mut app = Gallery::default();
    let mut ctx = Context::new(app.theme.to_cpui_theme());
    ctx.set_window_focused(true);
    let mut target = Offscreen::new(900.0, 720.0, 1.0).unwrap();
    ctx.frame(&mut target, &mut app);
    let mut press = |key| {
        ctx.input.keys.push(key);
        ctx.frame(&mut target, &mut app);
        ctx.frame(&mut target, &mut app);
        let tree = ctx.accessibility();
        tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.label() == Some("Tone"))
    };
    assert!((0..10).any(|_| press(Key::Tab)));
    for key in [Key::Down, Key::Down, Key::Down, Key::Down, Key::Enter, Key::Tab, Key::Enter] {
        press(key);
    }
    assert_eq!(app.notice, ToastTone::Failed);
    assert!(ctx.accessibility().nodes.iter().any(|(_, n)| {
        n.role() == Role::Status && n.label() == Some("Preview: Download failed") && n.live() == Some(Live::Assertive)
    }));
}
