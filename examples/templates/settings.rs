use super::*;

pub(super) struct Settings {
    section: usize,
    preset: Option<ThemePreset>,
    scale_pct: i64,
    motion_mode: usize,
    compact_controls: bool,
}

impl Settings {
    pub(super) fn new() -> Self {
        Self { section: 0, preset: None, scale_pct: 100, motion_mode: 0, compact_controls: false }
    }
}

impl Screen for Settings {
    fn draw(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let preview = self.preset.map(|preset| {
            crate::showcase_theme(preset.colors)
                .with_glass(theme.glass)
                .with_reduced_motion(theme.motion.reduced || self.motion_mode == 1)
        });
        let theme = preview.as_ref().unwrap_or(theme);
        ui.with_theme(theme.to_cpui_theme(), |ui| self.panel(ui, theme));
    }
}
impl Settings {
    fn panel(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let p = theme.palette;
        let current = self.preset.map_or(if p.is_light() { "paper" } else { DEFAULT_PRESET }, |preset| preset.id);

        app_root(ui, theme, |ui| {
            ui.row().fill().children(|ui| {
                let rail = cpui::Style::column().w(sidebar_width(theme)).h_fill().bg(p.rail);
                ui.container(theme.panel_background(rail)).children(|ui| {
                    ui.row().w_fill().px(18.0).pt(22.0).pb(10.0).children(|ui| {
                        ui.text("Settings")
                            .text_size(theme.typography.title)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text);
                    });
                    ui.scroll().fill().p(theme.spacing.small).gap(theme.spacing.medium).children(|ui| {
                        sidebar_group(ui, theme, "Interface", |ui| {
                            sidebar_item(ui, theme, &mut self.section, 0, "Appearance", Some(IconName::Sun));
                            sidebar_item(ui, theme, &mut self.section, 1, "General", Some(IconName::Settings));
                            sidebar_item(ui, theme, &mut self.section, 2, "Shortcuts", Some(IconName::List));
                        });
                        sidebar_group(ui, theme, "System", |ui| {
                            sidebar_item(ui, theme, &mut self.section, 3, "Devices", Some(IconName::HardDrive));
                            sidebar_item(ui, theme, &mut self.section, 4, "Storage", Some(IconName::Folder));
                            sidebar_item(ui, theme, &mut self.section, 5, "About", Some(IconName::Info));
                        });
                    });
                });

                vertical_separator(ui, theme);

                ui.scroll().fill().bg(p.canvas).children(|ui| {
                    ui.column().w_fill().px(40.0).py(28.0).items_center().children(|ui| {
                        ui.column().w_fill().max_w(640.0).gap(22.0).children(|ui| {
                            section_header(
                                ui,
                                theme,
                                "Appearance",
                                Some("Color preset, scale, and motion preferences apply across all windows."),
                            );

                            setting_group(ui, theme, "Theme", |ui| {
                                ui.row().w_fill().py(6.0).gap(12.0).children(|ui| {
                                    for &preset in ALL_PRESETS {
                                        if !matches!(preset.id, DEFAULT_PRESET | "nocturnal" | "paper") {
                                            continue;
                                        }
                                        let selected = current == preset.id;
                                        let pal = SegalTheme::from_colors(preset.colors).palette;
                                        if theme_preview_card(
                                            ui,
                                            theme,
                                            ThemePreviewCard {
                                                name: preset.name(),
                                                palette: pal,
                                                selected,
                                                disabled: false,
                                                description: None,
                                            },
                                        )
                                        .activated
                                        {
                                            self.preset = Some(preset);
                                        }
                                    }
                                });
                            });

                            setting_group(ui, theme, "Display", |ui| {
                                let scales = [(80i64, "80%"), (100, "100% (Default)"), (125, "125%"), (150, "150%")];
                                setting_row(ui, theme, "UI scale", None, |ui| {
                                    select(ui, theme, "UI scale", &mut self.scale_pct, &scales, &[]);
                                });
                                setting_row(ui, theme, "Motion", None, |ui| {
                                    let items = [Segment::new(0usize, "Standard"), Segment::new(1, "Reduced")];
                                    segmented(ui, theme, "Motion", &mut self.motion_mode, &items, true);
                                });
                                setting_toggle_row(
                                    ui,
                                    theme,
                                    "Compact controls",
                                    Some("Uses tighter spacing inside toolbars and inspectors."),
                                    |ui| {
                                        let opts =
                                            SwitchOptions { name: Some("Compact controls"), ..Default::default() };
                                        scaled_switch(ui, theme, &mut self.compact_controls, "", opts).focused()
                                    },
                                );
                            });

                            status_readout(ui, theme, ReadoutTone::Info, "Changes apply to this preview only.");
                        });
                    });
                });
            });
        });
    }
}
