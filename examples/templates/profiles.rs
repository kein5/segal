use super::*;

const ITEM_LABELS: ItemLabels<'static> = ItemLabels {
    open: "Open list",
    selected: "Selected",
    pending: "Pending",
    menu: "Actions",
    reorder: "Reorder",
    moving: "Moving — arrows to move, Enter to confirm, Esc to cancel",
};

const ITEM_COMMANDS: &[ItemCommand<'static, u8>] = &[
    ItemCommand { action: 1, label: "Duplicate", destructive: false },
    ItemCommand { action: 2, label: "Remove", destructive: true },
];

const DEST_FACTS: &[StatusLine<'static, IconName>] = &[
    StatusLine { icon: IconName::Folder, text: "Shared NAS" },
    StatusLine { icon: IconName::Cloud, text: "Object storage" },
];

pub(super) struct ListDetail {
    show_sheet: bool,
    enabled: [bool; 4],
    list: ItemList<usize>,
    selected: Option<usize>,
    tab: usize,
    dest: usize,
    interval_min: u32,
    bandwidth: i32,
    rule_path: String,
    saved_rules: (usize, bool),
    conflict_policy: usize,
    verify_checksums: bool,
}

impl ListDetail {
    pub(super) fn new(show_sheet: bool) -> Self {
        Self {
            show_sheet,
            enabled: [true, true, false, false],
            list: ItemList::default(),
            selected: Some(1),
            tab: 0,
            dest: 0,
            interval_min: 15,
            bandwidth: 80,
            rule_path: "/srv/studio/design-assets".into(),
            saved_rules: (0, true),
            conflict_policy: 0,
            verify_checksums: true,
        }
    }
}

impl Screen for ListDetail {
    fn draw(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let p = theme.palette;

        app_root(ui, theme, |ui| {
            ui.row().fill().children(|ui| {
                let list_w = item_sidebar_width(LOGICAL_W).max(256.0);
                let rail = cpui::Style::column().w(list_w).h_fill().p(10.0).gap(10.0).bg(p.rail);
                ui.container(theme.panel_background(rail)).children(|ui| {
                    ui.row().w_fill().px(6.0).pt(6.0).items_center().justify_between().children(|ui| {
                        ui.row().items_center().gap(6.0).children(|ui| {
                            ui.text("Profiles")
                                .text_size(theme.typography.subheading)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text);
                            ui.text("4").text_size(theme.typography.description).text_color(p.description_text);
                        });
                        ui.button("")
                            .small()
                            .ghost()
                            .icon(IconName::Plus)
                            .icon_only()
                            .aria_label("Add profile")
                            .tooltip("Add profile");
                    });

                    let rows = [
                        ItemRow {
                            id: 1usize,
                            name: "Design assets",
                            detail: "Synced · 2 min ago",
                            toggle_disabled_reason: None,
                            commands: ITEM_COMMANDS,
                            on: self.enabled[0],
                            busy: false,
                        },
                        ItemRow {
                            id: 2,
                            name: "Meeting notes",
                            detail: "Synced · 14:20",
                            toggle_disabled_reason: None,
                            commands: ITEM_COMMANDS,
                            on: self.enabled[1],
                            busy: false,
                        },
                        ItemRow {
                            id: 3,
                            name: "Archive 2025",
                            detail: "Read-only",
                            toggle_disabled_reason: Some("Read-only profiles cannot be toggled"),
                            commands: &[],
                            on: self.enabled[2],
                            busy: false,
                        },
                        ItemRow {
                            id: 4,
                            name: "Audio stems",
                            detail: "Paused",
                            toggle_disabled_reason: None,
                            commands: ITEM_COMMANDS,
                            on: self.enabled[3],
                            busy: false,
                        },
                    ];
                    match self.list.show(ui, theme, &rows, self.selected, false, ITEM_LABELS) {
                        Some(ItemEvent::Select(id)) => self.selected = Some(id),
                        Some(ItemEvent::Toggle { id, on }) => self.enabled[id - 1] = on,
                        _ => {}
                    }

                    let card = StatusCard {
                        title: "Destinations",
                        lines: DEST_FACTS,
                        fallback: StatusLine { icon: IconName::Info, text: "None active" },
                        alert: false,
                        action: true,
                        label: "Pause all",
                        action_icon: IconName::Stop,
                        destructive: true,
                    };
                    ui.key("status-footer", |ui| {
                        card.show(ui, theme, false, |painter, icon, rect, color| {
                            painter.icon(icon, rect, color);
                        });
                    });
                });

                vertical_separator(ui, theme);

                ui.column().fill().bg(p.canvas).children(|ui| {
                    ui.row()
                        .w_fill()
                        .px(32.0)
                        .pt(24.0)
                        .pb(16.0)
                        .items_center()
                        .justify_between()
                        .gap(theme.spacing.medium)
                        .children(|ui| {
                            ui.row().items_center().gap(theme.spacing.small).children(|ui| {
                                ui.text(
                                    ["Design assets", "Meeting notes", "Archive 2025", "Audio stems"]
                                        [self.selected.unwrap_or(1) - 1],
                                )
                                .text_size(theme.typography.heading)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text);
                                status_badge(ui, theme, ReadoutTone::Active, "Synced");
                            });
                            ui.row().items_center().gap(theme.spacing.small).children(|ui| {
                                if ui.button("Rules…").outline().small().clicked() {
                                    self.show_sheet = true;
                                }
                                ui.button("Sync").primary().small().icon(IconName::RotateCcw);
                            });
                        });

                    ui.row().w_fill().px(32.0).pb(10.0).children(|ui| {
                        let tab_items = [(0usize, "Overview"), (1, "Activity")];
                        tabs(ui, theme, "Profile sections", &mut self.tab, &tab_items);
                    });
                    separator(ui, theme);

                    ui.scroll().fill().children(|ui| {
                        ui.column().w_fill().px(32.0).py(24.0).gap(22.0).children(|ui| {
                            if self.tab == 1 {
                                tab_panel(ui, theme, "Activity", |ui| {
                                    empty(
                                        ui,
                                        theme,
                                        EmptyKind::Unconfigured { icon: IconName::Layers, compact: false },
                                        "No activity yet",
                                        "Sync events will appear here.",
                                        |_| {},
                                    );
                                });
                                return;
                            }
                            tab_panel(ui, theme, "Overview", |ui| {
                                ui.column().w_fill().gap(22.0).children(|ui| {
                                    setting_group(ui, theme, "Sync settings", |ui| {
                                        ui.column().w_fill().gap(10.0).py(6.0).children(|ui| {
                                            let destinations = [
                                                (0usize, "Shared NAS (/srv/studio)"),
                                                (1, "Object storage (Tokyo)"),
                                                (2, "Archive drive (USB)"),
                                            ];
                                            property_row(ui, theme, "Destination", |ui| {
                                                select(ui, theme, "Destination", &mut self.dest, &destinations, &[])
                                            });
                                            property_row(ui, theme, "Interval (min)", |ui| {
                                                NumberField {
                                                    label: "Interval in minutes",
                                                    range: 1..=240,
                                                    step: 5,
                                                    decimals: 0,
                                                }
                                                .show(
                                                    ui,
                                                    theme,
                                                    &mut self.interval_min,
                                                )
                                            });
                                            property_row(ui, theme, "Bandwidth limit", |ui| {
                                                percent_slider(
                                                    ui,
                                                    theme,
                                                    "Bandwidth limit",
                                                    &mut self.bandwidth,
                                                    10..=100,
                                                )
                                            });
                                        });
                                    });

                                    ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
                                        ui.row().w_fill().justify_between().items_center().children(|ui| {
                                            ui.text("Last transfer")
                                                .text_size(theme.typography.subheading)
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(p.secondary_text);
                                            ui.text("142 / 192 files · 74%")
                                                .mono()
                                                .text_size(theme.typography.description)
                                                .text_color(p.description_text);
                                        });
                                        progress(ui, theme, ReadoutTone::Active, "Transfer progress", Some(0.74));
                                        status_readout(
                                            ui,
                                            theme,
                                            ReadoutTone::Info,
                                            "Verified 2 minutes ago · 0 conflicts.",
                                        );
                                    });
                                });
                            });
                        });
                    });
                });
            });

            if self.show_sheet {
                (self.conflict_policy, self.verify_checksums) = self.saved_rules;
                ui.open_dialog("profile-rules-sheet");
                self.show_sheet = false;
            }
            sheet(ui, theme, "profile-rules-sheet", "Sync rules", SheetEdge::Right, 336.0, |ui| {
                ui.scroll().fill().children(|ui| {
                    ui.column().w_fill().p(theme.spacing.medium).gap(18.0).children(|ui| {
                        field(
                            ui,
                            theme,
                            "Source folder",
                            FieldOptions { hint: Some("Read-only while the profile is active."), ..Default::default() },
                            |ui| {
                                input(ui, theme, "Source folder", &mut self.rule_path, EditMode::ReadOnly);
                            },
                        );
                        field(ui, theme, "Conflict policy", FieldOptions::default(), |ui| {
                            let policies =
                                [(0usize, "Keep newer file"), (1, "Keep both copies"), (2, "Ask before overwriting")];
                            select(ui, theme, "Conflict policy", &mut self.conflict_policy, &policies, &[]);
                        });
                        checkbox(
                            ui,
                            theme,
                            "Verify file checksums after transfer",
                            &mut self.verify_checksums,
                            false,
                            false,
                        );
                    });
                });
                sheet_footer(ui, theme, |ui| {
                    let cancel = ui.button("Cancel").outline().small().clicked();
                    let save = ui.button("Save rules").primary().small().clicked();
                    if save {
                        self.saved_rules = (self.conflict_policy, self.verify_checksums);
                    }
                    if save || cancel {
                        ui.close_dialog("profile-rules-sheet");
                    }
                });
            });
        });
    }
}
