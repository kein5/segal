use super::*;

pub(super) struct Dashboard {
    range: usize,
    active_only: bool,
    show_estimates: bool,
    selected_worker: Option<usize>,
}

impl Dashboard {
    pub(super) fn new() -> Self {
        Self { range: 0, active_only: false, show_estimates: true, selected_worker: Some(1) }
    }
}

fn surface_card(ui: &mut Ui<'_>, theme: &SegalTheme, body: impl FnOnce(&mut Ui<'_>)) {
    let p = theme.palette;
    ui.column()
        .w_fill()
        .p(18.0)
        .gap(10.0)
        .bg(p.surface)
        .border(1.0, p.border)
        .rounded(theme.radii.group)
        .children(body);
}

impl Screen for Dashboard {
    fn draw(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let p = theme.palette;

        app_root(ui, theme, |ui| {
            ui.scroll().fill().bg(p.canvas).children(|ui| {
                ui.column().w_fill().px(32.0).py(26.0).gap(20.0).children(|ui| {
                    ui.row().w_fill().items_center().justify_between().gap(theme.spacing.medium).children(|ui| {
                        section_header(
                            ui,
                            theme,
                            "System overview",
                            Some("Resource usage and recent pipeline timing."),
                        );
                        ui.row().items_center().gap(theme.spacing.small).children(|ui| {
                            let filter_btn = ui.button("Filter").small().outline().icon(IconName::List).response();
                            popover(ui, theme, &filter_btn, 224.0, |ui| {
                                ui.column().w_fill().gap(10.0).children(|ui| {
                                    ui.text("Display options")
                                        .text_size(theme.typography.description)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.secondary_text);
                                    checkbox(ui, theme, "Active workers only", &mut self.active_only, false, false);
                                    checkbox(ui, theme, "Show estimated spans", &mut self.show_estimates, false, false);
                                    ui.row().w_fill().justify_end().pt(2.0).children(|ui| {
                                        if ui.button("Apply").primary().small().clicked() {
                                            ui.close_popover();
                                        }
                                    });
                                });
                            });
                            ui.row().w(168.0).children(|ui| {
                                let ranges =
                                    [Segment::new(0usize, "15m"), Segment::new(1, "1h"), Segment::new(2, "24h")];
                                segmented(ui, theme, "Time range", &mut self.range, &ranges, true);
                            });
                        });
                    });

                    ui.row().w_fill().gap(theme.spacing.medium).items_stretch().children(|ui| {
                        surface_card(ui, theme, |ui| {
                            ui.row().w_fill().items_center().justify_between().children(|ui| {
                                ui.text("Memory")
                                    .text_size(theme.typography.description)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.secondary_text);
                                status_badge(ui, theme, ReadoutTone::Active, "Normal");
                            });
                            ui.row().items_baseline().gap(6.0).children(|ui| {
                                ui.text("5.4 GB")
                                    .mono()
                                    .text_size(theme.typography.title)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text);
                                ui.text("of 16 GB")
                                    .text_size(theme.typography.description)
                                    .text_color(p.description_text);
                            });
                            ui.row().w_fill().h(24.0).items_center().children(|ui| {
                                progress(ui, theme, ReadoutTone::Active, "Memory usage", Some(0.34));
                            });
                        });

                        surface_card(ui, theme, |ui| {
                            ui.row().w_fill().items_center().justify_between().children(|ui| {
                                ui.text("Compute")
                                    .text_size(theme.typography.description)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.secondary_text);
                                status_badge(ui, theme, ReadoutTone::Warning, "Near limit");
                            });
                            ui.row().items_baseline().gap(6.0).children(|ui| {
                                ui.text("6.8 GB")
                                    .mono()
                                    .text_size(theme.typography.title)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text);
                                ui.text("of 8 GB")
                                    .text_size(theme.typography.description)
                                    .text_color(p.description_text);
                            });
                            ui.row().w_fill().h(24.0).items_center().children(|ui| {
                                progress(ui, theme, ReadoutTone::Warning, "Compute usage", Some(0.85));
                            });
                        });

                        surface_card(ui, theme, |ui| {
                            ui.row().w_fill().items_center().justify_between().children(|ui| {
                                ui.text("Pipeline")
                                    .text_size(theme.typography.description)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.secondary_text);
                                state_chip(ui, theme, "4 / 5 ready", ReadoutTone::Info);
                            });
                            ui.row().items_baseline().gap(6.0).children(|ui| {
                                ui.text("380 ms")
                                    .mono()
                                    .text_size(theme.typography.title)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text);
                                ui.text("median")
                                    .text_size(theme.typography.description)
                                    .text_color(p.description_text);
                            });
                            ui.row().w_fill().h(24.0).items_center().children(|ui| {
                                step_meter(ui, theme, "Ready stages", 4, 5);
                            });
                        });
                    });

                    ui.row().w_fill().gap(theme.spacing.medium).items_stretch().children(|ui| {
                        ui.column()
                            .w(500.0)
                            .p(18.0)
                            .gap(12.0)
                            .bg(p.surface)
                            .border(1.0, p.border)
                            .rounded(theme.radii.group)
                            .children(|ui| {
                                ui.row().w_fill().items_center().justify_between().children(|ui| {
                                    ui.text("Pipeline timing")
                                        .text_size(theme.typography.subheading)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text);
                                    ui.text("380 ms")
                                        .mono()
                                        .text_size(theme.typography.description)
                                        .text_color(p.description_text);
                                });
                                let s1 = [WaterfallSpan {
                                    kind: SpanKind::Work,
                                    start: 0,
                                    end: 55,
                                    color: p.primary,
                                    label: "55 ms",
                                }];
                                let s2 = [
                                    WaterfallSpan {
                                        kind: SpanKind::Wait,
                                        start: 55,
                                        end: 80,
                                        color: p.border,
                                        label: "",
                                    },
                                    WaterfallSpan {
                                        kind: SpanKind::Work,
                                        start: 80,
                                        end: 295,
                                        color: p.speaker_a,
                                        label: "215 ms",
                                    },
                                ];
                                let s3 = [
                                    WaterfallSpan {
                                        kind: SpanKind::Work,
                                        start: 295,
                                        end: 350,
                                        color: p.speaker_c,
                                        label: "55 ms",
                                    },
                                    WaterfallSpan {
                                        kind: SpanKind::Estimate,
                                        start: 350,
                                        end: 380,
                                        color: p.speaker_c,
                                        label: "est.",
                                    },
                                ];
                                let lanes = [
                                    WaterfallLane {
                                        name: "Capture",
                                        spans: &s1,
                                        mark: None,
                                        note: "",
                                        detail: "Capture: 0 to 55 ms",
                                    },
                                    WaterfallLane {
                                        name: "Inference",
                                        spans: &s2,
                                        mark: Some((295, "Ready")),
                                        note: "",
                                        detail: "Inference: 80 to 295 ms",
                                    },
                                    WaterfallLane {
                                        name: "Output",
                                        spans: if self.show_estimates { &s3 } else { &s3[..1] },
                                        mark: None,
                                        note: "",
                                        detail: "Output: 295 to 380 ms",
                                    },
                                ];
                                Waterfall {
                                    label: "Pipeline timing",
                                    lanes: &lanes,
                                    least: 400,
                                    format: &|ms| format!("{ms} ms"),
                                }
                                .show(ui, theme);
                            });

                        ui.column()
                            .w_fill()
                            .p(18.0)
                            .gap(12.0)
                            .bg(p.surface)
                            .border(1.0, p.border)
                            .rounded(theme.radii.group)
                            .children(|ui| {
                                ui.row().w_fill().items_center().justify_between().children(|ui| {
                                    ui.text("Workers")
                                        .text_size(theme.typography.subheading)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text);
                                    ui.text("2 active")
                                        .text_size(theme.typography.description)
                                        .text_color(p.description_text);
                                });
                                let cols =
                                    [TableColumn::new("Worker"), TableColumn::new("Load"), TableColumn::new("Status")];
                                let workers = [
                                    ("Audio ingest", "12%", ReadoutTone::Active, "Running"),
                                    ("Transcriber", "64%", ReadoutTone::Active, "Running"),
                                    ("Exporter", "-", ReadoutTone::Info, "Idle"),
                                ];
                                table(
                                    ui,
                                    theme,
                                    &cols,
                                    if self.active_only { 2 } else { workers.len() },
                                    &mut self.selected_worker,
                                    |row, i| {
                                        let (name, load, tone, st) = workers[i];
                                        row.text(name);
                                        row.text(load);
                                        row.cell(|ui| status_badge(ui, theme, tone, st));
                                    },
                                );
                            });
                    });

                    ui.row().w_fill().pt(4.0).items_center().justify_between().gap(theme.spacing.medium).children(
                        |ui| {
                            ui.row().w_fill().children(|ui| {
                                status_readout(
                                    ui,
                                    theme,
                                    ReadoutTone::Warning,
                                    "Compute memory is near the safe limit.",
                                );
                            });
                            text_link(ui, theme, "Resource limits", Some("Open resource budget settings"));
                        },
                    );
                });
            });
        });
    }
}
