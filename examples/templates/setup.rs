use super::*;

pub(super) struct SetupDialog {
    step: usize,
    opened: bool,
    workspace_name: String,
    language: usize,
    mode: usize,
    bg_nav: usize,
}

impl SetupDialog {
    pub(super) fn new(step: usize) -> Self {
        Self { step, opened: false, workspace_name: "Studio".into(), language: 0, mode: 0, bg_nav: 0 }
    }
}

impl Screen for SetupDialog {
    fn draw(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let p = theme.palette;

        app_root(ui, theme, |ui| {
            ui.row().fill().children(|ui| {
                sidebar(ui, theme, "Navigation", sidebar_width(theme), |ui| {
                    sidebar_group(ui, theme, "Workspace", |ui| {
                        sidebar_item(ui, theme, &mut self.bg_nav, 0, "Studio session", Some(IconName::Layers));
                        sidebar_item(ui, theme, &mut self.bg_nav, 1, "Devices", Some(IconName::HardDrive));
                        sidebar_item(ui, theme, &mut self.bg_nav, 2, "Settings", Some(IconName::Settings));
                    });
                });
                vertical_separator(ui, theme);
                ui.column().fill().bg(p.canvas).center().children(|ui| {
                    if ui.button("Initial setup").outline().clicked() {
                        self.step = 1;
                        self.opened = false;
                    }
                    ui.text("Fieldnote Studio").text_size(theme.typography.title).text_color(p.description_text);
                });
            });

            if !self.opened {
                ui.open_dialog("setup-wizard");
                self.opened = true;
            }

            dialog(ui, theme, "setup-wizard", "Initial setup", |ui| {
                ui.column().w_fill().gap(18.0).children(|ui| {
                    ui.row().w_fill().items_center().gap(theme.spacing.small).children(|ui| {
                        let label = if self.step == 1 { "Step 1 of 2 · Basics" } else { "Step 2 of 2 · Readiness" };
                        ui.text(label)
                            .text_size(theme.typography.description)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.secondary_text);
                        step_meter(ui, theme, "Setup progress", self.step, 2);
                    });

                    separator(ui, theme);

                    if self.step == 1 {
                        ui.column().w_fill().gap(16.0).children(|ui| {
                            field(
                                ui,
                                theme,
                                "Workspace name",
                                FieldOptions {
                                    required: true,
                                    hint: Some("Shown in the sidebar and window title."),
                                    ..Default::default()
                                },
                                |ui| {
                                    input(ui, theme, "Workspace name", &mut self.workspace_name, EditMode::Editable);
                                },
                            );

                            field(ui, theme, "Language", FieldOptions::default(), |ui| {
                                let langs = [(0usize, "English"), (1, "日本語"), (2, "Match system")];
                                select(ui, theme, "Language", &mut self.language, &langs, &[]);
                            });

                            field(
                                ui,
                                theme,
                                "Storage mode",
                                FieldOptions {
                                    hint: Some("You can switch between local and shared storage later."),
                                    ..Default::default()
                                },
                                |ui| {
                                    let modes = [Segment::new(0usize, "Local only"), Segment::new(1, "Shared folder")];
                                    segmented(ui, theme, "Storage mode", &mut self.mode, &modes, false);
                                },
                            );
                        });
                    } else {
                        ui.column().w_fill().gap(14.0).children(|ui| {
                            ui.column()
                                .w_fill()
                                .bg(p.surface)
                                .border(1.0, p.border)
                                .rounded(theme.radii.group)
                                .px(theme.spacing.medium)
                                .py(theme.spacing.small)
                                .gap(theme.spacing.small)
                                .children(|ui| {
                                    readiness_row(
                                        ui,
                                        theme,
                                        "Workspace folder",
                                        &format!("/home/user/{} · 42 GB free", self.workspace_name),
                                        ReadoutTone::Active,
                                        "Ready",
                                        None,
                                    );
                                    separator(ui, theme);
                                    readiness_row(
                                        ui,
                                        theme,
                                        "Offline speech pack",
                                        "420 MB · Apache-2.0",
                                        ReadoutTone::Warning,
                                        "Optional",
                                        Some("Review"),
                                    );
                                });

                            status_readout(
                                ui,
                                theme,
                                ReadoutTone::Info,
                                "Optional components can be reviewed later from Settings.",
                            );
                        });
                    }

                    separator(ui, theme);

                    ui.row().w_fill().items_center().justify_between().gap(theme.spacing.small).children(|ui| {
                        if self.step == 1 {
                            if ui.button("Later").outline().clicked() {
                                ui.close_dialog("setup-wizard");
                            }
                            if primary_action(ui, "Next", self.workspace_name.trim().is_empty()).clicked() {
                                self.step = 2;
                            }
                        } else {
                            if ui.button("Back").outline().clicked() {
                                self.step = 1;
                            }
                            if primary_action(ui, "Finish", false).clicked() {
                                ui.close_dialog("setup-wizard");
                            }
                        }
                    });
                });
            });
        });
    }
}

fn readiness_row(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    title: &str,
    detail: &str,
    tone: ReadoutTone,
    badge: &str,
    action: Option<&str>,
) {
    let p = theme.palette;
    ui.row().w_fill().py(6.0).items_center().justify_between().gap(theme.spacing.small).children(|ui| {
        ui.column().w_fill().gap(2.0).children(|ui| {
            ui.text(title).text_size(theme.typography.body).font_weight(FontWeight::MEDIUM).text_color(p.text);
            ui.text(detail).text_size(theme.typography.description).text_color(p.description_text);
        });
        ui.row().items_center().gap(theme.spacing.small).children(|ui| {
            status_badge(ui, theme, tone, badge);
            if let Some(btn) = action {
                ui.button(btn).small().outline();
            }
        });
    });
}
