//! Run with `cargo run --locked --example gallery`.
use cpui::{App, Options, Ui};
use segal_cpui::{
    FontConfig, PRESETS, ReadoutTone, SegalTheme, SwitchOptions, ThemeColors, ToastPlacement, ToastTone, combobox,
    place_toasts, progress, scaled_switch, section_header, setting_group, setting_row, status_readout, toast,
};

const SCALES: &[(i64, &str)] = &[(40, "40%"), (75, "75%"), (100, "100%"), (125, "125%"), (150, "150%"), (200, "200%")];

const NOTICES: &[(ToastTone, &str)] = &[
    (ToastTone::Info, "Information"),
    (ToastTone::Success, "Success"),
    (ToastTone::Warning, "Warning"),
    (ToastTone::Failed, "Error"),
];

struct Gallery {
    notice: ToastTone,
    colors: ThemeColors,
    theme: SegalTheme,
}

impl Default for Gallery {
    fn default() -> Self {
        Self { notice: ToastTone::Info, colors: ThemeColors::DEFAULT, theme: SegalTheme::default() }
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
                        let themes = PRESETS.map(|preset| (preset.colors, preset.id));
                        combobox(ui, theme, "Theme", "Choose a theme", &mut colors, &themes);
                    });
                    setting_row(ui, theme, "UI scale", None, |ui| {
                        combobox(ui, theme, "UI scale", "Choose a scale", &mut scale, SCALES);
                    });
                    setting_row(ui, theme, "Reduce motion", None, |ui| {
                        let options = SwitchOptions { name: Some("Reduce motion"), ..Default::default() };
                        scaled_switch(ui, theme, &mut reduced, "", options);
                    });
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
                status_readout(
                    ui,
                    theme,
                    ReadoutTone::Warning,
                    "Preview only. Changes last until you close the gallery.",
                );
            });
        });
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
    let initial = ctx.theme().background;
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
    assert_ne!(ctx.theme().background, initial);
    assert_eq!(app.theme.ui_scaling_percent, 125);
    assert_eq!(ctx.theme().motion, 0.0);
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
