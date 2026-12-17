use cpui::{App, Options, Ui};
use segal_cpui::{
    FontConfig, PRESETS, SegalTheme, ThemeColors, checkbox, combobox, section_header, setting_group, setting_row,
};

#[derive(Default)]
struct Reader {
    theme: SegalTheme,
    colors: ThemeColors,
    show_page_numbers: bool,
}

impl App for Reader {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let theme = &self.theme;
        let mut colors = self.colors;
        let mut reduced = theme.motion.reduced;
        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().p(theme.spacing.large).gap(theme.spacing.medium).children(|ui| {
                section_header(ui, theme, "Reading settings", None);
                setting_group(ui, theme, "Appearance", |ui| {
                    checkbox(ui, theme, "Show page numbers", &mut self.show_page_numbers, false, false);
                    checkbox(ui, theme, "Reduce motion", &mut reduced, false, false);
                    setting_row(ui, theme, "Theme", None, |ui| {
                        let choices = PRESETS.map(|preset| (preset.colors, preset.id));
                        combobox(ui, theme, "Theme", "Choose a theme", &mut colors, &choices);
                    });
                });
            });
        });
        if colors != self.colors || reduced != theme.motion.reduced {
            self.colors = colors;
            self.theme = SegalTheme::from_colors(colors).with_reduced_motion(reduced);
            ui.set_theme(self.theme.to_cpui_theme());
            ui.request_repaint();
        }
    }
}

fn main() -> Result<(), cpui::Error> {
    let reader = Reader::default();
    let options = Options::new("Reading settings")
        .size(760, 360)
        .theme(reader.theme.to_cpui_theme())
        .fonts(FontConfig::default().to_cpui_font_set());
    cpui::run(options, reader)
}

#[test]
fn choosing_a_theme_by_keyboard_keeps_both_preferences() {
    use cpui::{Context, Key, Offscreen};

    let mut reader = Reader::default();
    let mut ctx = Context::new(reader.theme.to_cpui_theme());
    ctx.set_window_focused(true);
    let mut target = Offscreen::new(760.0, 360.0, 1.0).unwrap();
    ctx.frame(&mut target, &mut reader);
    let initial = ctx.theme().background;
    for key in [Key::Tab, Key::Space, Key::Tab, Key::Space, Key::Tab, Key::Down, Key::Down, Key::Enter] {
        ctx.input.keys.push(key);
        ctx.frame(&mut target, &mut reader);
        ctx.frame(&mut target, &mut reader);
    }
    assert!(reader.show_page_numbers);
    assert_ne!(ctx.theme().background, initial);
    assert_eq!(ctx.theme().motion, 0.0);
}
