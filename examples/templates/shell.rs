use super::*;

pub(super) struct AppShell {
    title_state: TitleBarState,
    nav: usize,
    monitor_live: bool,
    auto_save: bool,
    selected: Option<usize>,
}

impl AppShell {
    pub(super) fn new() -> Self {
        Self { title_state: TitleBarState::default(), nav: 0, monitor_live: true, auto_save: true, selected: Some(0) }
    }
}

impl Screen for AppShell {
    fn draw(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let p = theme.palette;

        app_root(ui, theme, |ui| {
            let config = TitleBarConfig {
                title: "Fieldnote Studio",
                workspace_top_padding: 0.0,
                icon: None,
                labels: TitleBarLabels { minimize: "Minimize", maximize: "Maximize", close: "Close" },
                native_pointer: None,
                corner_radius: 0.0,
            };
            window_frame(ui, theme, config, &mut self.title_state, |ui| {
                ui.column().fill().children(|ui| {
                    ui.row().fill().children(|ui| {
                        sidebar(ui, theme, "Workspace navigation", sidebar_width(theme), |ui| {
                            let _ = sidebar_group_with_action(
                                ui,
                                theme,
                                "Projects",
                                (IconName::Plus, "New project"),
                                |ui| {
                                    sidebar_item(ui, theme, &mut self.nav, 0, "Studio session", Some(IconName::Layers));
                                    sidebar_item(ui, theme, &mut self.nav, 1, "Field notes", Some(IconName::Folder));
                                },
                            );
                            sidebar_group(ui, theme, "Workspace", |ui| {
                                sidebar_item(ui, theme, &mut self.nav, 10, "Devices", Some(IconName::HardDrive));
                                sidebar_item(ui, theme, &mut self.nav, 11, "History", Some(IconName::List));
                                sidebar_item(ui, theme, &mut self.nav, 12, "Settings", Some(IconName::Settings));
                            });
                        });
                        vertical_separator(ui, theme);

                        ui.column().fill().bg(p.canvas).children(|ui| {
                            ui.row()
                                .w_fill()
                                .px(28.0)
                                .py(14.0)
                                .items_center()
                                .justify_between()
                                .gap(theme.spacing.medium)
                                .children(|ui| {
                                    ui.row().items_center().gap(theme.spacing.small).children(|ui| {
                                        ui.text("Studio session")
                                            .text_size(theme.typography.title)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.text);
                                        state_chip(ui, theme, "Ready", ReadoutTone::Active);
                                    });
                                    ui.row().items_center().gap(theme.spacing.small).children(|ui| {
                                        let menu_trigger = ui
                                            .button("Actions")
                                            .small()
                                            .outline()
                                            .icon_end(IconName::ChevronDown)
                                            .response();
                                        dropdown_menu(ui, theme, &menu_trigger, |ui| {
                                            menu_heading(ui, theme, "Session", &[]);
                                            if menu_item(
                                                ui,
                                                theme,
                                                "Auto-save snapshots",
                                                MenuItemOptions { checked: Some(self.auto_save), ..Default::default() },
                                            )
                                            .clicked()
                                            {
                                                self.auto_save = !self.auto_save;
                                            }
                                            menu_item(
                                                ui,
                                                theme,
                                                "Export log…",
                                                MenuItemOptions {
                                                    icon: Some(IconName::Download),
                                                    ..Default::default()
                                                },
                                            );
                                            menu_separator(ui, theme);
                                            menu_item(
                                                ui,
                                                theme,
                                                "Archive session",
                                                MenuItemOptions {
                                                    destructive: true,
                                                    disabled_reason: Some("Stop monitoring before archiving"),
                                                    ..Default::default()
                                                },
                                            );
                                        });
                                        toggle(
                                            ui,
                                            theme,
                                            "Monitor",
                                            &mut self.monitor_live,
                                            ToggleOptions { icon: Some(IconName::Play), ..Default::default() },
                                        );
                                    });
                                });
                            separator(ui, theme);

                            ui.column().fill().justify_center().px(28.).py(theme.spacing.medium).children(|ui| {
                                let columns =
                                    [TableColumn::new("Task"), TableColumn::new("Source"), TableColumn::new("Status")];
                                let tasks = [
                                    ("Capture", "Microphone", "Running"),
                                    ("Transcribe", "Local model", "Ready"),
                                    ("Sync", "Studio drive", "Queued"),
                                ];
                                table(ui, theme, &columns, tasks.len(), &mut self.selected, |row, i| {
                                    let (task, source, status) = tasks[i];
                                    row.text(task);
                                    row.text(source);
                                    row.cell(|ui| {
                                        status_badge(
                                            ui,
                                            theme,
                                            if i == 0 { ReadoutTone::Active } else { ReadoutTone::Info },
                                            status,
                                        )
                                    });
                                });
                            });
                        });
                    });

                    bottom_bar(
                        ui,
                        theme,
                        "Session status",
                        |ui| {
                            let mark_theme = *theme;
                            ui.canvas(14.0, 14.0).pointer_events_none().paint(move |painter| {
                                paint_item_mark(painter, &mark_theme, ItemMark::Running, (0.0, 0.0), 14.0, 0.0);
                            });
                            ui.text(if self.monitor_live {
                                "Studio session · Monitor active"
                            } else {
                                "Studio session · Monitor paused"
                            })
                            .text_size(theme.typography.description)
                            .text_color(p.secondary_text)
                            .truncate();
                        },
                        |ui| {
                            kbd(ui, theme, &["Ctrl", "."]);
                        },
                    );
                });
            });
        });
    }
}
