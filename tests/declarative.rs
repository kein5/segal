//! Offscreen visual equivalence and behavior tests for Segal's declarative layer.
//!
//! Every pixel-equivalence test renders an imperative screen and its declarative counterpart
//! through CPUI's deterministic single-threaded software renderer with the embedded showcase font,
//! asserting zero differing pixels across all built-in theme presets.

use cpui::{App, Context, FontSet, FontSpec, IconName, Offscreen, Rect, Style, Ui};
use segal_cpui::cpui;
use segal_cpui::*;

const FONT: &[u8] = include_bytes!("../assets/showcase-jp.otf");

fn fonts() -> FontSet {
    let mut fonts = FontSet::default();
    fonts.ui = vec![FontSpec::Bytes(FONT)];
    fonts.mono = fonts.ui.clone();
    fonts
}

struct Frame<F>(F);

impl<F: FnMut(&mut Ui<'_>) + 'static> App for Frame<F> {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        (self.0)(ui);
    }
}

fn render_pixels(theme: SegalTheme, width: f32, height: f32, draw: impl FnMut(&mut Ui<'_>) + 'static) -> Vec<u32> {
    let mut ctx = Context::new(theme.to_cpui_theme());
    let mut target = Offscreen::with_fonts(width, height, 2.0, &fonts()).unwrap().with_threads(1).with_hinting(true);
    let mut app = Frame(draw);
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }
    target.snapshot().pixels.clone()
}

fn assert_pixels_identical(
    name: &str,
    width: f32,
    height: f32,
    column_width: f32,
    imperative: fn(&mut Ui<'_>, &SegalTheme),
    declarative: fn(&mut Ui<'_>, &SegalTheme),
) {
    for preset in ALL_PRESETS {
        let theme = SegalTheme::from_colors(preset.colors).with_reduced_motion(true);
        let imp = render_pixels(theme, width, height, move |ui| {
            ui.column().fill().center().children(|ui| {
                ui.column().w(column_width).items_center().children(|ui| imperative(ui, &theme));
            });
        });
        let dec = render_pixels(theme, width, height, move |ui| {
            view!(ui, theme, {
                <col class="size-full center">
                    <col class="items-center" w={column_width}>
                        { declarative(ui, &theme); }
                    </col>
                </col>
            });
        });
        assert_eq!(imp.len(), dec.len(), "{name} ({}): pixel buffer length mismatch", preset.id);
        let diff_count = imp.iter().zip(dec.iter()).filter(|(a, b)| a != b).count();
        assert_eq!(
            diff_count, 0,
            "{name} ({}): {diff_count} pixels differed between imperative and declarative",
            preset.id
        );
    }
}

#[test]
fn sidebar_group_declarative_matches_imperative_pixels_across_all_presets() {
    fn imp(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut page = ui.local("page", || 0);
        ui.column().w_fill().p(theme.spacing.small).bg(theme.palette.rail).children(|ui| {
            sidebar_group_with_action(ui, theme, "Workflows", (IconName::Plus, "New workflow"), |ui| {
                sidebar_item(ui, theme, &mut page, 0, "Product photos", Some(IconName::Image));
                sidebar_item(ui, theme, &mut page, 1, "Contact sheet", Some(IconName::Image));
            });
        });
        ui.local_mut("page", || 0, |value| *value = page);
    }
    fn dec(ui: &mut Ui<'_>, theme: &SegalTheme) {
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
    }
    assert_pixels_identical("sidebar-group", 300.0, 144.0, 268.0, imp, dec);
}

#[test]
fn graph_canvas_declarative_matches_imperative_pixels_across_all_presets() {
    fn imp(ui: &mut Ui<'_>, theme: &SegalTheme) {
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
            let graph = GraphCanvas::new("Photo pipeline").wires(&wires).content(Rect::new(16., 24., 236., 120.));
            graph.show(ui, theme, &mut view, |ui| {
                card(ui, (16., 24.), "Load");
                card(ui, (16., 104.), "Mask");
                card(ui, (168., 24.), "Preview");
                card(ui, (168., 104.), "Export");
            });
        });
        ui.local_mut("view", GraphView::default, |kept| *kept = view);
    }
    fn dec(ui: &mut Ui<'_>, theme: &SegalTheme) {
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
                    content={Rect::new(16., 24., 236., 120.)}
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
    }
    assert_pixels_identical("graph-canvas", 300.0, 200.0, 268.0, imp, dec);
}

#[test]
fn skeleton_buttons_and_badge_samples_match_imperative_pixels() {
    fn imp_skeleton(ui: &mut Ui<'_>, theme: &SegalTheme) {
        ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
            ui.row().w_fill().items_center().gap(theme.spacing.small).children(|ui| {
                skeleton(ui, theme, "Profile", SkeletonShape::Circle(36.));
                skeleton(ui, theme, "Name", SkeletonShape::Line);
            });
            skeleton(ui, theme, "Details", SkeletonShape::Card(52.));
        });
    }
    fn dec_skeleton(ui: &mut Ui<'_>, theme: &SegalTheme) {
        view!(ui, theme, {
            <col class="w-full gap-sm">
                <row class="w-full items-center gap-sm">
                    <skeleton label="Profile" shape={SkeletonShape::Circle(36.)} />
                    <skeleton label="Name" shape={SkeletonShape::Line} />
                </row>
                <skeleton label="Details" shape={SkeletonShape::Card(52.)} />
            </col>
        });
    }
    assert_pixels_identical("skeleton", 300.0, 144.0, 268.0, imp_skeleton, dec_skeleton);

    fn imp_buttons(ui: &mut Ui<'_>, _theme: &SegalTheme) {
        ui.row().gap(8).children(|ui| {
            ui.button("Save changes").primary();
            ui.button("Cancel").outline();
            round_action(ui, IconName::Plus, "Add", false);
        });
    }
    fn dec_buttons(ui: &mut Ui<'_>, theme: &SegalTheme) {
        view!(ui, theme, {
            <row class="gap-2">
                <button variant="primary">"Save changes"</button>
                <button variant="outline">"Cancel"</button>
                <round_action icon={IconName::Plus} label="Add" />
            </row>
        });
    }
    assert_pixels_identical("buttons", 300.0, 144.0, 268.0, imp_buttons, dec_buttons);

    fn imp_badge(ui: &mut Ui<'_>, theme: &SegalTheme) {
        ui.row().gap(theme.spacing.small).children(|ui| {
            status_badge(ui, theme, ReadoutTone::Active, "Online");
            status_badge(ui, theme, ReadoutTone::Warning, "Retrying");
            status_badge(ui, theme, ReadoutTone::Failed, "Offline");
        });
    }
    fn dec_badge(ui: &mut Ui<'_>, theme: &SegalTheme) {
        view!(ui, theme, {
            <row class="gap-sm">
                <status_badge tone={ReadoutTone::Active} label="Online" />
                <status_badge tone={ReadoutTone::Warning} label="Retrying" />
                <status_badge tone={ReadoutTone::Failed} label="Offline" />
            </row>
        });
    }
    assert_pixels_identical("badge", 300.0, 144.0, 268.0, imp_badge, dec_badge);
}

#[test]
fn typography_spacing_margin_and_border_utilities_match_imperative_pixels() {
    fn imp(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let p = theme.palette;
        ui.column()
            .w_fill()
            .p(theme.spacing.medium)
            .gap(theme.spacing.small)
            .bg(p.surface)
            .border(2.0, p.field_border)
            .rounded(theme.radii.group)
            .children(|ui| {
                ui.text("Declarative card").text_size(theme.typography.title).font_semibold().text_color(p.text);
                ui.text("Styled through Segal tokens.")
                    .text_size(theme.typography.description)
                    .text_color(p.description_text);
                ui.row().w_fill().mt(theme.spacing.xsmall).justify_between().items_center().children(|ui| {
                    ui.text("Accent").text_size(theme.typography.readout).font_bold().text_color(p.primary);
                    ui.text("00:42")
                        .mono()
                        .tabular_nums(true)
                        .text_size(theme.typography.readout)
                        .text_color(p.secondary_text);
                });
            });
    }
    fn dec(ui: &mut Ui<'_>, theme: &SegalTheme) {
        view!(ui, theme, {
            <col class="w-full p-md gap-sm bg-surface border-2 border-field-border rounded-group">
                <text class="text-title font-semibold text-default">"Declarative card"</text>
                <text class="text-description text-muted">"Styled through Segal tokens."</text>
                <row class="w-full mt-xs justify-between items-center">
                    <text class="text-readout font-bold text-primary">"Accent"</text>
                    <text class="font-mono tabular-nums text-readout text-secondary">"00:42"</text>
                </row>
            </col>
        });
    }
    assert_pixels_identical("styled-card", 320.0, 160.0, 288.0, imp, dec);
}

#[test]
fn multi_section_gallery_screen_matches_imperative_pixels() {
    fn imp(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut volume = ui.local("vol", || 65);
        let mut name = ui.local("name", || String::from("Kei"));
        let mut enabled = ui.local("enabled", || true);
        let mut alerts = ui.local("alerts", || "mentions");
        let choices = [("all", "All", false), ("mentions", "Mentions", false), ("none", "None", true)];
        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().p(theme.spacing.large).gap(theme.spacing.medium).children(|ui| {
                section_header(ui, theme, "Settings", Some("Declarative gallery check."));
                setting_group(ui, theme, "Audio", |ui| {
                    ui.text(format!("Volume · {volume}%"));
                    slider(ui, theme, "Volume", &mut volume, 0..=100, Some(5), false);
                    setting_row(ui, theme, "Live captions", None, |ui| {
                        scaled_switch(ui, theme, &mut enabled, "", SwitchOptions::default());
                    });
                });
                setting_group(ui, theme, "Profile", |ui| {
                    input(ui, theme, "Display name", &mut name, EditMode::Editable);
                    radio_group(ui, theme, "Alerts", &mut alerts, &choices, RadioLayout::Horizontal);
                    ui.row().items_center().gap(theme.spacing.large).children(|ui| {
                        kbd(ui, theme, &["Esc"]);
                        for size in [SpinnerSize::Small, SpinnerSize::Medium] {
                            spinner(ui, theme, "Loading", size);
                        }
                    });
                });
                status_readout(ui, theme, ReadoutTone::Warning, "Preview only.");
            });
        });
    }
    fn dec(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut volume = ui.local("vol", || 65);
        let mut name = ui.local("name", || String::from("Kei"));
        let mut enabled = ui.local("enabled", || true);
        let mut alerts = ui.local("alerts", || "mentions");
        let choices = [("all", "All", false), ("mentions", "Mentions", false), ("none", "None", true)];
        view!(ui, theme, {
            <scroll class="size-full">
                <col class="w-full p-lg gap-md">
                    <section_header title="Settings" subtitle="Declarative gallery check." />
                    <setting_group title="Audio">
                        <text>{format!("Volume · {volume}%")}</text>
                        <slider label="Volume" value={&mut volume} range={0..=100} step={Some(5)} />
                        <setting_row label="Live captions">
                            <switch value={&mut enabled} />
                        </setting_row>
                    </setting_group>
                    <setting_group title="Profile">
                        <input label="Display name" value={&mut name} />
                        <radio_group label="Alerts" value={&mut alerts} choices={&choices} />
                        <row class="items-center gap-lg">
                            <kbd keys={&["Esc"]} />
                            for size in [SpinnerSize::Small, SpinnerSize::Medium] {
                                <spinner label="Loading" size={size} />
                            }
                        </row>
                    </setting_group>
                    <status_readout tone={ReadoutTone::Warning} message="Preview only." />
                </col>
            </scroll>
        });
    }
    for preset in ALL_PRESETS {
        let theme = SegalTheme::from_colors(preset.colors).with_reduced_motion(true);
        let a = render_pixels(theme, 760.0, 520.0, move |ui| imp(ui, &theme));
        let b = render_pixels(theme, 760.0, 520.0, move |ui| dec(ui, &theme));
        assert_eq!(a, b, "gallery screen differed for preset {}", preset.id);
    }
}

#[test]
fn style_macro_builds_identical_cpui_style() {
    let theme = SegalTheme::default().with_ui_scaling(125);
    let expected = Style::column()
        .flex_row()
        .w_fill()
        .h(40.0)
        .px(theme.spacing.medium)
        .py(theme.spacing.small)
        .mt(-4.0)
        .gap(theme.spacing.xsmall)
        .items_center()
        .justify_between()
        .bg(theme.palette.surface_elevated)
        .border(2.0, theme.palette.field_border)
        .border_dashed()
        .rounded(theme.radii.control)
        .opacity(0.5);
    let actual = style!(
        theme,
        "flex-row w-full h-10 px-md py-sm mt-[-4] gap-xs items-center justify-between bg-surface-elevated border-2 border-field-border border-dashed rounded-control opacity-50"
    );
    assert_eq!(actual, expected);
}

#[test]
fn conditional_when_and_control_flow_work_in_view() {
    let theme = SegalTheme::default();
    let imp = render_pixels(theme, 200.0, 80.0, move |ui| {
        let active = true;
        ui.row().w_fill().p(theme.spacing.small).when(active, |c| c.bg(theme.palette.selected)).children(|ui| {
            if active {
                ui.text("On");
            }
        });
    });
    let dec = render_pixels(theme, 200.0, 80.0, move |ui| {
        let active = true;
        view!(ui, theme, {
            <row class="w-full p-sm" when={(active, "bg-selected")}>
                if active {
                    <text>"On"</text>
                } else {
                    <text>"Off"</text>
                }
            </row>
        });
    });
    assert_eq!(imp, dec);
}

#[test]
fn setting_toggle_row_and_switch_attributes_match_imperative_pixels() {
    fn imp(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut preview = ui.local("preview", || true);
        let mut timestamps = ui.local("timestamps", || false);
        let lead = "Use local time.";
        let details = "Show the time beside each message.";
        let desc = lead_description(lead, details);
        ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
            setting_toggle_row(ui, theme, "Show previews", Some("Render link previews"), |ui| {
                scaled_switch(
                    ui,
                    theme,
                    &mut preview,
                    "",
                    SwitchOptions {
                        disabled: false,
                        name: Some("Show previews"),
                        description: Some("Render link previews"),
                        at_row_end: true,
                        ..SwitchOptions::default()
                    },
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
                        disabled: true,
                        name: Some("Timestamps"),
                        description: Some(desc.as_str()),
                        at_row_end: true,
                        ..SwitchOptions::default()
                    },
                )
                .focused()
            });
            setting_toggle_row(ui, theme, "Child switch", None, |ui| {
                scaled_switch(
                    ui,
                    theme,
                    &mut preview,
                    "",
                    SwitchOptions { name: Some("Child switch"), at_row_end: true, ..SwitchOptions::default() },
                )
                .focused()
            });
        });
        ui.local_mut("preview", || true, |v| *v = preview);
        ui.local_mut("timestamps", || false, |v| *v = timestamps);
    }
    fn dec(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut preview = ui.local("preview", || true);
        let mut timestamps = ui.local("timestamps", || false);
        view!(ui, theme, {
            <col class="w-full gap-sm">
                <setting_toggle_row label="Show previews" description="Render link previews" value={&mut preview} />
                <setting_toggle_row
                    label="Timestamps"
                    lead="Use local time."
                    details="Show the time beside each message."
                    value={&mut timestamps}
                    disabled
                />
                <setting_toggle_row label="Child switch">
                    <switch value={&mut preview} name="Child switch" at_row_end />
                </setting_toggle_row>
            </col>
        });
        ui.local_mut("preview", || true, |v| *v = preview);
        ui.local_mut("timestamps", || false, |v| *v = timestamps);
    }
    assert_pixels_identical("setting-toggle-row", 420.0, 260.0, 380.0, imp, dec);
}

#[test]
fn expanded_navigation_conversation_and_input_tags_match_imperative_pixels() {
    fn imp(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut page = ui.local("nav-page", || 0_u8);
        let mut tab = ui.local("tab-page", || 0_u8);
        let mut query = ui.local("search-q", String::new);
        let mut lang = ui.local("lang", || 0_u8);
        let mut voice = ui.local("voice", || "Aoi");
        let work = FieldWork {
            words: "Loading voices...".into(),
            fraction: Some(0.45),
            with_amount: Some("Loading voices... (45%)".into()),
            own: true,
        };
        let lang_opts = [
            NamedOption { value: 0_u8, label: "English".into(), also: vec!["en".into()] },
            NamedOption { value: 1_u8, label: "Japanese".into(), also: vec!["ja".into()] },
        ];
        let tabs_items = [(0_u8, "General"), (1_u8, "Messages")];
        ui.row().fill().children(|ui| {
            sidebar(ui, theme, "Navigation", 180.0, |ui| {
                sidebar_group_rule(ui, theme, "Sections", |ui| {
                    sidebar_entry(
                        ui,
                        theme,
                        &mut page,
                        0,
                        SidebarEntry {
                            label: "General",
                            name: "General",
                            icon: Some(IconName::Settings),
                            compact: false,
                        },
                    );
                });
            });
            ui.column().w_fill().p(theme.spacing.medium).gap(theme.spacing.small).children(|ui| {
                let mut bar_seen = false;
                let _bar = tabs(ui, theme, "Views", &mut tab, &tabs_items);
                bar_seen |= true;
                assert!(bar_seen);
                tab_panel(ui, theme, "General", |ui| {
                    search_field(ui, theme, &mut query, "Search", Some("Ctrl K"));
                    message_bubble(ui, theme, "Mika", "10:24", "Hello!", &["Bonjour"], false);
                    loading_readout(ui, theme, "Checking status", 0);
                    text_link(ui, theme, "Open docs", Some("Docs"));
                    named_choice(ui, "Language", Some("Pick language"), &mut lang, &lang_opts, false);
                    working_field(ui, theme, Some(&work), |ui| {
                        ui.select(&mut voice, &[("Aoi", "Aoi")]).w_fill().disabled(true).aria_label("Voice");
                    });
                    group(ui, Style::column().flex_row().gap(theme.spacing.xsmall), "Tags", |ui| {
                        ui.flow().gap(theme.spacing.xsmall).children(|ui| {
                            status_badge(ui, theme, ReadoutTone::Active, "Online");
                            status_badge(ui, theme, ReadoutTone::Warning, "Retrying");
                        });
                    });
                });
            });
        });
        ui.local_mut("nav-page", || 0_u8, |v| *v = page);
        ui.local_mut("tab-page", || 0_u8, |v| *v = tab);
        ui.local_mut("search-q", String::new, |v| *v = query);
        ui.local_mut("lang", || 0_u8, |v| *v = lang);
        ui.local_mut("voice", || "Aoi", |v| *v = voice);
    }
    fn dec(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut page = ui.local("nav-page", || 0_u8);
        let mut tab = ui.local("tab-page", || 0_u8);
        let mut query = ui.local("search-q", String::new);
        let mut lang = ui.local("lang", || 0_u8);
        let mut voice = ui.local("voice", || "Aoi");
        let work = FieldWork {
            words: "Loading voices...".into(),
            fraction: Some(0.45),
            with_amount: Some("Loading voices... (45%)".into()),
            own: true,
        };
        let lang_opts = [
            NamedOption { value: 0_u8, label: "English".into(), also: vec!["en".into()] },
            NamedOption { value: 1_u8, label: "Japanese".into(), also: vec!["ja".into()] },
        ];
        let tabs_items = [(0_u8, "General"), (1_u8, "Messages")];
        let mut bar_seen = false;
        view!(ui, theme, {
            <row class="size-full">
                <sidebar label="Navigation" width={180.0}>
                    <sidebar_group_rule title="Sections">
                        <sidebar_entry value={&mut page} id={0} label="General" icon={Some(IconName::Settings)} />
                    </sidebar_group_rule>
                </sidebar>
                <col class="w-full p-md gap-sm">
                    <tabs
                        label="Views"
                        value={&mut tab}
                        items={&tabs_items}
                        on_response={|_resp| { bar_seen = true; }}
                    />
                    <tab_panel label="General">
                        <search_field value={&mut query} label="Search" shortcut="Ctrl K" />
                        <message_bubble speaker="Mika" time="10:24" text="Hello!" translations={&["Bonjour"]} />
                        <loading_readout message="Checking status" />
                        <text_link label="Open docs" hint="Docs" />
                        <named_choice label="Language" hint="Pick language" value={&mut lang} options={&lang_opts} />
                        <working_field work={Some(&work)}>
                            { ui.select(&mut voice, &[("Aoi", "Aoi")]).w_fill().disabled(true).aria_label("Voice"); }
                        </working_field>
                        <group label="Tags" class="flex-row gap-xs">
                            <flow class="gap-xs">
                                <status_badge tone={ReadoutTone::Active} label="Online" />
                                <status_badge tone={ReadoutTone::Warning} label="Retrying" />
                            </flow>
                        </group>
                    </tab_panel>
                </col>
            </row>
        });
        assert!(bar_seen);
        ui.local_mut("nav-page", || 0_u8, |v| *v = page);
        ui.local_mut("tab-page", || 0_u8, |v| *v = tab);
        ui.local_mut("search-q", String::new, |v| *v = query);
        ui.local_mut("lang", || 0_u8, |v| *v = lang);
        ui.local_mut("voice", || "Aoi", |v| *v = voice);
    }
    for preset in ALL_PRESETS {
        let theme = SegalTheme::from_colors(preset.colors).with_reduced_motion(true);
        let a = render_pixels(theme, 640.0, 520.0, move |ui| imp(ui, &theme));
        let b = render_pixels(theme, 640.0, 520.0, move |ui| dec(ui, &theme));
        assert_eq!(a, b, "expanded declarative tags differed for preset {}", preset.id);
    }
}

#[test]
fn dialog_tag_and_button_on_response_match_imperative_pixels() {
    fn imp(ui: &mut Ui<'_>, theme: &SegalTheme) {
        ui.column().fill().p(theme.spacing.medium).children(|ui| {
            let btn = ui.button("Open").outline().response();
            tooltip(ui, theme, &btn, "Opens the dialog");
            dialog(ui, theme, "confirm", "Confirm action", |ui| {
                ui.text("Proceed with the update?");
            });
        });
    }
    fn dec(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut anchor = None;
        view!(ui, theme, {
            <col class="size-full p-md">
                <button variant="outline" on_response={|r| { anchor = Some(r); }}>"Open"</button>
                if let Some(ref btn) = anchor {
                    { tooltip(ui, theme, btn, "Opens the dialog"); }
                }
                <dialog key={"confirm"} title="Confirm action">
                    <text>"Proceed with the update?"</text>
                </dialog>
            </col>
        });
    }
    for preset in ALL_PRESETS {
        let theme = SegalTheme::from_colors(preset.colors).with_reduced_motion(true);
        let a = render_pixels(theme, 480.0, 320.0, move |ui| imp(ui, &theme));
        let b = render_pixels(theme, 480.0, 320.0, move |ui| dec(ui, &theme));
        assert_eq!(a, b, "dialog declarative tag differed for preset {}", preset.id);
    }
}

#[test]
fn showcase_leaf_component_tags_match_imperative_pixels_across_all_presets() {
    fn imp(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut quality = ui.local("q", || 35);
        let mut scale = ui.local("s", || 100);
        let mut chosen = ui.local("chosen", || false);
        let pages = [(0, "Audio"), (1, "Display")];
        let request = settings_command(ui, theme, "Find a setting", &pages);
        let page = ui.local_mut(
            "cmd-page",
            || 0,
            |cur| {
                if let Some(&id) = request {
                    *cur = id;
                }
                *cur
            },
        );
        let p = theme.palette;
        let load = [WaterfallSpan { kind: SpanKind::Work, start: 0, end: 180, color: p.speaker_b, label: "180 ms" }];
        let lanes = [WaterfallLane { name: "Load", spans: &load, detail: "Load: 0 to 180 ms", ..Default::default() }];

        ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
            ui.text(format!("{} settings", pages[page].1));
            property_row(ui, theme, "Quality", |ui| {
                NumberField { label: "Quality", range: 1..=100, step: 1, decimals: 0 }.show(ui, theme, &mut quality);
            });
            percent_slider(ui, theme, "Scale (%)", &mut scale, 25..=200);
            ui.row().gap(8.).children(|ui| {
                notification_button(ui, theme, "Messages", false, false, false);
                notification_button(ui, theme, "Unread messages", true, false, false);
                notification_button(ui, theme, "Close messages", false, true, false);
            });
            identifier_label(ui, "en", "recordings/event-rehearsal-en.wav", cpui::Font::mono(13.), theme.palette.text);
            let btn = ui.button("Archive").outline().response();
            tooltip(ui, theme, &btn, "Move to archive");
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
            Waterfall { label: "Photo export", lanes: &lanes, least: 100, format: &|ms| format!("{ms} ms") }
                .show(ui, theme);
        });
        ui.local_mut("q", || 35, |v| *v = quality);
        ui.local_mut("s", || 100, |v| *v = scale);
        ui.local_mut("chosen", || false, |v| *v = chosen);
    }

    fn dec(ui: &mut Ui<'_>, theme: &SegalTheme) {
        let mut quality = ui.local("q", || 35);
        let mut scale = ui.local("s", || 100);
        let mut chosen = ui.local("chosen", || false);
        let mut page = ui.local("cmd-page", || 0);
        let pages = [(0, "Audio"), (1, "Display")];
        let p = theme.palette;
        let load = [WaterfallSpan { kind: SpanKind::Work, start: 0, end: 180, color: p.speaker_b, label: "180 ms" }];
        let lanes = [WaterfallLane { name: "Load", spans: &load, detail: "Load: 0 to 180 ms", ..Default::default() }];
        let mut btn = None;

        let preset = ALL_PRESETS[1];
        view!(ui, theme, {
            <settings_command prompt="Find a setting" pages={&pages} on_select={|&id| { page = id; }} />
            <col class="w-full gap-sm">
                <text>{format!("{} settings", pages[page].1)}</text>
                <property_row label="Quality">
                    <number_field label="Quality" value={&mut quality} range={1..=100} step={1} />
                </property_row>
                <percent_slider label="Scale (%)" value={&mut scale} range={25..=200} />
                <row class="gap-2">
                    <notification_button label="Messages" />
                    <notification_button label="Unread messages" unread />
                    <notification_button label="Close messages" open />
                </row>
                <identifier_label
                    key={"en"}
                    text="recordings/event-rehearsal-en.wav"
                    font={cpui::Font::mono(13.)}
                />
                <button variant="outline" on_response={|resp| { btn = Some(resp); }}>"Archive"</button>
                if let Some(ref btn) = btn {
                    <tooltip target={btn} text="Move to archive" />
                }
                <theme_preview_card
                    name={preset.name()}
                    palette={SegalPalette::from_colors(preset.colors)}
                    selected={chosen}
                    description="Color theme"
                    on_activate={chosen = !chosen;}
                />
                <waterfall label="Photo export" lanes={&lanes} least={100} format={&|ms| format!("{ms} ms")} />
            </col>
        });
        ui.local_mut("q", || 35, |v| *v = quality);
        ui.local_mut("s", || 100, |v| *v = scale);
        ui.local_mut("chosen", || false, |v| *v = chosen);
        ui.local_mut("cmd-page", || 0, |v| *v = page);
    }

    for preset in ALL_PRESETS {
        let theme = SegalTheme::from_colors(preset.colors).with_reduced_motion(true);
        let a = render_pixels(theme, 340.0, 560.0, move |ui| imp(ui, &theme));
        let b = render_pixels(theme, 340.0, 560.0, move |ui| dec(ui, &theme));
        assert_eq!(a, b, "showcase leaf tags differed for preset {}", preset.id);
    }
}

#[test]
#[allow(deprecated)]
fn raw_scale_utilities_still_lower_when_deprecation_warning_is_allowed() {
    let theme = SegalTheme::default();
    let expected =
        Style::column().bg(theme.palette.neutral.get(Step::S700)).border(1.0, theme.palette.brand.get(Step::S500));
    let actual = style!(theme, "bg-neutral-700 border-brand-500");
    assert_eq!(actual, expected);

    let imp = render_pixels(theme, 160.0, 60.0, move |ui| {
        ui.column()
            .fill()
            .bg(theme.palette.neutral.get(Step::S700))
            .when(true, |c| c.border(1.0, theme.palette.brand.get(Step::S500)))
            .children(|ui| {
                ui.text("Swatch").text_color(theme.palette.neutral.get(Step::S50));
            });
    });
    let dec = render_pixels(theme, 160.0, 60.0, move |ui| {
        view!(ui, theme, {
            <col class="size-full bg-neutral-700" when={(true, "border-brand-500")}>
                <text class="text-neutral-50">"Swatch"</text>
            </col>
        });
    });
    assert_eq!(imp, dec);
}

#[cfg(feature = "cpui-05")]
#[test]
fn cpui_05_controls_match_across_presets() {
    fn question() -> ConfirmDialog<'static> {
        ConfirmDialog { title: "Remove?", description: None, cancel: "Cancel", confirm: "Remove", destructive: true }
    }
    fn imp(ui: &mut Ui<'_>, t: &SegalTheme) {
        let button = copy_button(ui, t, "Copy", "Hello");
        popconfirm(ui, t, &button, question());
        rating(ui, t, "Rating", &mut 3, 5);
        labeled_separator(ui, t, "Results");
        statistic(ui, t, "Latency", "23", Some("ms"), Some(("-5", cpui::Tone::Success)));
        progress_ring(ui, t, ReadoutTone::Active, "Export", Some(0.6));
        timeline(ui, t, |events| {
            events.item("Started");
            events.item("Done").description("Saved");
        });
    }
    fn dec(ui: &mut Ui<'_>, t: &SegalTheme) {
        let mut button = None;
        view!(ui,t,{
            <copy_button label="Copy" text="Hello" on_response={|r|button=Some(r)}/>
            if let Some(ref button)=button { <popconfirm trigger={button} dialog={question()}/> }
            <rating label="Rating" value={&mut 3} max={5}/>
            <labeled_separator text="Results"/>
            <statistic label="Latency" value="23" unit={Some("ms")} change={Some(("-5",cpui::Tone::Success))}/>
            <progress_ring tone={ReadoutTone::Active} label="Export" fraction={Some(0.6)}/>
            <timeline events={|events|{events.item("Started");events.item("Done").description("Saved");}}/>
        });
    }
    assert_pixels_identical("CPUI 0.5", 400., 480., 340., imp, dec);
}

// These host-owned values need a real window or an application model.
// Type-check the tags without opening a window during the offscreen tests.
#[allow(dead_code, clippy::too_many_arguments)]
fn application_components(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    config: TitleBarConfig<'_>,
    bar: &cpui::Response,
    title: &mut TitleBarState,
    strip: ToolStrip,
    entry: SidebarEntry<'_>,
    question: ConfirmDialog<'_>,
    commands: &mut CommandList<u32>,
    labels: CommandLabels<'_>,
    items: &mut ItemList<u32>,
    words: ItemLabels<'_>,
    status: &StatusCard<'_, u32>,
    card: node_card::NodeCard<'_>,
    layout: node_card::CardSettingsLayout,
) {
    view!(ui,theme,{
        <window_frame config={config} state={title}>
            <setting_surface>
                <setting_row_with_focus label="A" description={None} control={|_|false}/>
                <setting_row_trailing label="A" description={None} kind={TrailingControl::Switch} control={|_|false} under={|_|{}}/>
                <setting_row_trailing_with_lead label="A" lead="B" details="C" kind={TrailingControl::Button} control={|_|false} under={|_|{}}/>
                <compact_field_row label="A" description={None} control={|_|false}/>
                <restart_offer badge="Update" button="Restart" description={None}/>
            </setting_surface>
        </window_frame>
        <identifier_label_with_focus key="id" text="Name" font={cpui::Font::mono(13.)} color={theme.palette.text}/>
        <named_primary label="Add" name="Add file" disabled={false} small={true}/>
        <compact_notification_button label="Inbox" unread={false} open={false} disabled={false}/>
        <sidebar_action entry={entry} tooltip="Edit"/>
        <confirm_dialog key="question" dialog={question}/>
        <toast tone={ToastTone::Info} text="Ready"/>
        <compact_toast tone={ToastTone::Info} text="Saved"/>
        <point_menu state={PointMenu::new((0.,0.))} key="menu" items={&[]}/>
        <command_list state={commands} items={&[]} labels={labels}/>
        <list_header title="Files" count="0" close="Close"/>
        <list_input value={&mut String::new()} label="Name" hint="File"/>
        <item_list state={items} rows={&[] as &[ItemRow<'_,u32,u32>]} selected={None} compact={false} labels={words}/>
        <status_card state={status} compact={false} draw_icon={|_,_,_,_|{}}/>
        <action_row navigation="Back" navigate={|_|{}} actions="Apply" act={|_|{}}/>
        <history_message speaker="Sam" time="Now" text="Hi" local={true}/>
        <history_skeleton label="Loading"/>
        <preview_card label="Sample" preview_height={64.} preview={|_|{}} caption={|_|{}}/>
        <fading_tab_panel bar={bar} label="Settings" body={|_,_|{}}/>
        <bottom_bar label="Options" status={|_|{}} actions={|_|{}}/>
        <tool_panel label="Tools" axis={ToolAxis::Vertical} tools={|_,_|{}}/>
        <tool_panel_divider axis={ToolAxis::Vertical}/>
        <tool_strip state={strip} tools={|_,_|{}}/>
        <tool_island tools={|_,_|{}}/>
        <island_command icon={IconName::Plus} label="Add" labelled={true} unavailable={None}/>
        <node_card state={card} draw_icon={|_,_,_|{}} settings={|_,_,_|{}}/>
        <card_drawer_handle card_width={200.} grown={0.} name="Port" detail={false} keyboard={false}/>
        <card_status_way card_width={200.} settings={false} mark={ItemMark::Off} words="Off" name="Port" detail={false} keyboard={false}/>
        <card_settings_foot layout={layout} card_width={200.} words="More" name="Port" keyboard={false}/>
        <card_setting_row layout={layout} card_width={200.} label="Name" kind={node_card::CardField::Words}>
            <text>"Port"</text>
        </card_setting_row>
        <card_stepper show={|ui|ui.button("+").response()}/>
        <card_value_row layout={layout} card_width={200.} label="Port" value="1"/>
    });
}

#[test]
fn status_and_table_tags_match_across_presets() {
    fn imp(ui: &mut Ui<'_>, t: &SegalTheme) {
        status_banner(ui, t, ReadoutTone::Info, |ui| {
            state_chip(ui, t, "Ready", ReadoutTone::Active);
        });
        shortcut_hint(ui, t, "Enter");
        primary_action(ui, "Run", false);
        table(ui, t, &[cpui::TableColumn::new("Job")], 1, &mut None, |row, _| {
            row.text("Export");
        });
    }
    fn dec(ui: &mut Ui<'_>, t: &SegalTheme) {
        let mut received = false;
        view!(ui,t,{
            <status_banner tone={ReadoutTone::Info}>
                <state_chip words="Ready" tone={ReadoutTone::Active}/>
            </status_banner>
            <shortcut_hint binding="Enter"/>
            <primary_action label="Run" disabled={false} on_response={|_|received=true}/>
            <table columns={&[cpui::TableColumn::new("Job")]} rows={1} selected={&mut None} row={|row,_|{row.text("Export");}}/>
        });
        assert!(received);
    }
    assert_pixels_identical("status and table", 400., 360., 320., imp, dec);
}

#[test]
fn date_controls_match_across_presets() {
    fn options() -> DateOptions<'static> {
        DateOptions {
            min: cpui::Date::new(2027, 1, 1),
            max: cpui::Date::new(2027, 2, 28),
            disabled_weekdays: &[5, 6],
            ..Default::default()
        }
    }
    fn imp(ui: &mut Ui<'_>, t: &SegalTheme) {
        let mut date = cpui::Date::new(2027, 1, 5);
        let mut range = date.zip(cpui::Date::new(2027, 1, 8));
        calendar(ui, t, "Start", &mut date, options());
        calendar_range(ui, t, "Trip", &mut range, options());
        date_picker(ui, t, "Arrival", &mut None, "Choose a day", options());
        date_range_picker(ui, t, "Stay", &mut range, "Choose dates", options());
    }
    fn dec(ui: &mut Ui<'_>, t: &SegalTheme) {
        let mut date = cpui::Date::new(2027, 1, 5);
        let mut range = date.zip(cpui::Date::new(2027, 1, 8));
        view!(ui,t,{
            <calendar label="Start" value={&mut date} options={options()}/>
            <calendar_range label="Trip" value={&mut range} options={options()}/>
            <date_picker label="Arrival" value={&mut None} placeholder="Choose a day" options={options()}/>
            <date_range_picker label="Stay" value={&mut range} placeholder="Choose dates" options={options()}/>
        });
    }
    assert_pixels_identical("dates", 420., 850., 380., imp, dec);
}

#[test]
fn dialog_options_and_footer_match_imperative_pixels_across_presets() {
    fn imp_viewer(ui: &mut Ui<'_>, t: &SegalTheme) {
        ui.open_dialog("viewer");
        dialog_with(
            ui,
            t,
            "viewer",
            "Details",
            DialogOptions { size: DialogSize::Large, close_button: true, close_label: Some("Dismiss") },
            |ui| {
                ui.text("Read-only inspection content.");
            },
        );
    }
    fn dec_viewer(ui: &mut Ui<'_>, t: &SegalTheme) {
        ui.open_dialog("viewer");
        view!(ui, t, {
            <dialog key="viewer" title="Details" size={DialogSize::Large} close_button close_label="Dismiss">
                <text>"Read-only inspection content."</text>
            </dialog>
        });
    }
    assert_pixels_identical("dialog-viewer", 760., 360., 700., imp_viewer, dec_viewer);

    fn imp_confirm(ui: &mut Ui<'_>, t: &SegalTheme) {
        ui.open_dialog("confirm");
        dialog_with(
            ui,
            t,
            "confirm",
            "Confirm action",
            DialogOptions { size: DialogSize::Small, close_button: false, close_label: None },
            |ui| {
                ui.text("Apply this change now?");
                dialog_footer(ui, t, |ui| {
                    ui.button("Cancel").outline();
                    ui.button("Apply").primary();
                });
            },
        );
    }
    fn dec_confirm(ui: &mut Ui<'_>, t: &SegalTheme) {
        ui.open_dialog("confirm");
        view!(ui, t, {
            <dialog key="confirm" title="Confirm action" size={DialogSize::Small}>
                <text>"Apply this change now?"</text>
                <dialog_footer>
                    <button outline>"Cancel"</button>
                    <button primary>"Apply"</button>
                </dialog_footer>
            </dialog>
        });
    }
    assert_pixels_identical("dialog-confirm", 600., 360., 520., imp_confirm, dec_confirm);
}

#[test]
fn fold_with_hint_matches_imperative_pixels_across_presets() {
    fn imp(ui: &mut Ui<'_>, t: &SegalTheme) {
        let mut open = ui.local("open", || false);
        fold_with_hint(ui, t, "Advanced", Some("Extra network options"), &mut open, |ui| {
            ui.text("Timeout: 30s");
        });
        ui.local_mut("open", || false, |kept| *kept = open);
    }
    fn dec(ui: &mut Ui<'_>, t: &SegalTheme) {
        let mut open = ui.local("open", || false);
        view!(ui, t, {
            <fold title="Advanced" hint="Extra network options" open={&mut open}>
                <text>"Timeout: 30s"</text>
            </fold>
        });
        ui.local_mut("open", || false, |kept| *kept = open);
    }
    assert_pixels_identical("fold-with-hint", 360., 120., 320., imp, dec);
}
