//! Conversation controls. The caller owns shortcuts, recording, transcript order and placement.
//! Use the Segal theme on the surrounding CPUI context, as for the other widgets.

use cpui::accesskit::Role;
use cpui::{Align, Font, IconName, Response, Style, Theme, Ui};

use crate::{SegalTheme, group, separator};

// Logical px at 100%. These measurements belong only to the search composition.
const COMPACT_SEARCH_WIDTH: f32 = 240.0;
const KEY_INSET: f32 = 7.0;

/// The actual binding supplied by the host, for example "Ctrl K" or "⌘K".
pub fn shortcut_hint(ui: &mut Ui<'_>, theme: &SegalTheme, binding: &str) {
    let scale = crate::widgets::scale(theme);
    let p = theme.control_palette();
    ui.row()
        .px(KEY_INSET * scale)
        .py(2.0 * scale)
        .rounded(theme.radii.small)
        .bg(p.surface)
        .border(1., p.border)
        .children(|ui| {
            ui.text(binding).text_size(theme.typography.description).text_color(theme.palette.secondary_text);
        });
}

/// A single-line search in the available column. The hint yields space to the editor first.
/// The returned input response supports focus requests and change detection. The host handles IME
/// and shortcut policy through CPUI, so displaying a binding never registers it.
pub fn search_field(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    query: &mut String,
    label: &str,
    binding: Option<&str>,
) -> Response {
    let t = ui.theme();
    let scale = crate::widgets::scale(theme);
    let width = ui.available_width();
    let hint = binding.filter(|key| {
        // Keep the compact search width for editing, plus the key's inset and gap.
        let text = ui.font_system().measure(Font::ui(theme.typography.description), key).ceil();
        !key.is_empty() && width >= (COMPACT_SEARCH_WIDTH + 2.0 * KEY_INSET) * scale + theme.spacing.small + text
    });
    let style = Style::row()
        .w_fill()
        .h(t.control_height)
        .items_center()
        .pl(13.0 * scale)
        .pr(7.0 * scale)
        .gap(theme.spacing.small)
        .rounded(theme.radii.control)
        .border(1, theme.palette.field_border)
        .bg(theme.control_palette().surface);
    let (input, frame) = ui.container(style).focus_within(|s| s.ring(3, t.ring)).children_with_response(|ui| {
        let input = ui
            .text_input(query)
            .unframed()
            .icon(IconName::Search)
            .w_fill()
            .aria_label(label)
            .placeholder(label)
            .response();
        if let Some(key) = hint {
            shortcut_hint(ui, theme, key);
        }
        input
    });
    if frame.clicked() {
        ui.focus(&input);
    }
    input
}

pub(crate) fn empty_copy(ui: &mut Ui<'_>, theme: &SegalTheme, title: &str, hint: &str) {
    ui.text(title)
        .w_fill()
        .text_align(Align::Center)
        .text_size(theme.typography.heading)
        .font_medium()
        .aria_role(Role::Heading)
        .aria_label(title);
    ui.text(hint)
        .w_fill()
        .text_align(Align::Center)
        .text_size(theme.typography.body)
        .text_color(theme.palette.description_text);
}

/// A completed search with no matches. The host clears its filters and can return focus
/// to [search_field] when the returned button is clicked. All copy comes from the host.
pub fn empty_search(ui: &mut Ui<'_>, theme: &SegalTheme, title: &str, hint: &str, clear: &str) -> Response {
    let t = ui.theme();
    let available = ui.available_width();
    // CPUI medium buttons have 1.75 spacing units of padding on each side.
    let width = ui.font_system().measure(Font::ui(t.font_size), clear).ceil() + 3.5 * t.spacing;
    crate::empty(ui, theme, crate::EmptyKind::Search, title, hint, |ui| {
        let button = ui.button(clear).outline();
        if width > available {
            button.icon(IconName::Close).icon_only().tooltip(clear).response()
        } else {
            button.response()
        }
    })
}

/// Two named sets of adjacent controls. Use ghost buttons inside and place an optional
/// [round_action] after the row. The caller chooses which operations fit in a narrow window.
pub fn action_row<A, B>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    navigation: &str,
    navigate: impl FnOnce(&mut Ui<'_>) -> A,
    actions: &str,
    act: impl FnOnce(&mut Ui<'_>) -> B,
) -> (A, B) {
    let style = Style::row().items_center().gap(0);
    let joined = Theme { radius: 0.0, ..ui.theme() };
    ui.row()
        .items_center()
        .gap(theme.spacing.xsmall)
        .rounded(theme.radii.control)
        .bg(theme.control_palette().surface)
        .children(|ui| {
            ui.with_theme(joined, |ui| {
                let first = group(ui, style, navigation, navigate);
                ui.column().w(1).h(theme.spacing.large).children(|ui| {
                    crate::vertical_separator(ui, theme);
                });
                let second = group(ui, style, actions, act);
                (first, second)
            })
        })
}

/// Compact, icon-only primary action, for example to start or stop a conversation.
/// CPUI uses `name` for the accessible name and tooltip. Only the icon appears inside the circle.
/// For visible text, use a regular rounded button such as `ui.button("Start").primary()`.
pub fn round_action(ui: &mut Ui<'_>, icon: IconName, name: &str, disabled: bool) -> Response {
    let t = ui.theme();
    // Dimming the whole button would blend the glyph with an unknown background.
    let mut scoped = Theme { radius: t.control_height / 2.0, ..t };
    if disabled {
        scoped.disabled_opacity = 1.0;
        scoped.surface = t.secondary;
        scoped.foreground = t.muted_foreground;
    }
    ui.with_theme(scoped, |ui| {
        let button = ui.button(name).icon(icon).icon_only().tooltip(name).disabled(disabled);
        if disabled { button.outline() } else { button.primary() }.response()
    })
}

/// One compact row in a [message_scroller]. Incoming messages sit on the
/// left. Local replies use the selection color and sit on the right.
/// Pass the display time in the reader's locale.
pub fn history_message(ui: &mut Ui<'_>, theme: &SegalTheme, speaker: &str, time: &str, text: &str, local: bool) {
    let p = theme.control_palette();
    let s = theme.spacing;
    let meta = theme.typography.description;
    let name = theme.typography.readout;
    let body = theme.typography.subheading;
    let available = ui.available_width();
    let pad = (s.small + s.xsmall).min(available / 4.);
    let speaker_width = ui.font_system().measure(Font::ui(name), speaker).ceil();
    let time_width = ui.font_system().measure(Font::ui(meta), time).ceil();
    let text_width = ui.font_system().measure(Font::ui(body), text).ceil();
    let width = text_width.max(speaker_width + s.small + time_width).min((available - 2. * pad).max(1.));
    let row = ui.row().w_fill();
    let row = if local { row.justify_end() } else { row };
    row.children(|ui| {
        ui.column()
            .w(width + 2. * pad)
            .px(pad)
            .py(5. * crate::widgets::scale(theme))
            .gap(0)
            .rounded(theme.radii.group)
            .bg(if local { p.selected } else { p.surface_elevated })
            .children(|ui| {
                ui.container(Style::row().w_fill().gap(s.small).flex_wrap()).children(|ui| {
                    ui.text(speaker).text_size(name).w(speaker_width.min(width)).text_color(p.text);
                    ui.text(time).text_size(meta).w(time_width.min(width)).text_color(p.description_text);
                });
                ui.text(text).w_fill().text_size(body).text_color(p.text);
            });
    });
}

/// A bounded, full-size transcript. Append [history_message] bubbles or
/// custom rows in reading order.
///
/// Draw the scroller with the same conversation key every frame. CPUI keeps the scroll
/// offset while you read earlier messages and follows new messages at the end.
/// Inserting or resizing earlier messages can move the text at that offset.
/// If you omit the scroller for a frame, such as when you switch conversations,
/// it opens at the latest message when you return.
///
/// The labels name the previous page, next page and jump to latest buttons.
/// Only available actions appear in the strip beside the messages.
/// The returned response belongs to the scroll area.
pub fn message_scroller(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    key: impl std::hash::Hash,
    [older, newer, latest]: [&str; 3],
    messages: impl FnOnce(&mut Ui<'_>),
) -> Response {
    ui.key(key, |ui| {
        let side = ui.theme().control_height_sm;
        ui.row().fill().gap(theme.spacing.xsmall).children(|ui| {
            let (_, area) = ui.scroll().fill().stick_to_end().children_with_response(|ui| {
                ui.column().w_fill().gap(theme.spacing.small + theme.spacing.xsmall).children(messages);
            });
            let m = ui.scroll_metrics(&area).unwrap_or_default();
            let at_end = ui.is_scrolled_to_end(&area);
            // Reserve the strip even when empty so a change in available actions
            // cannot rewrap messages and change the scroll offset.
            ui.column().w(side).h_fill().gap(0).children(|ui| {
                let mut button = |id, name: &str, icon| {
                    ui.key(id, |ui| ui.button(name).small().ghost().icon(icon).icon_only().tooltip(name).clicked())
                };
                let back = m.offset > 0. && button(0, older, IconName::ChevronUp);
                let forward = !at_end && button(1, newer, IconName::ChevronDown);
                let jump = !at_end && button(2, latest, IconName::ArrowDown);
                if jump {
                    ui.scroll_to_end(&area);
                } else if back || forward {
                    ui.set_scroll_offset(&area, if back { m.offset - m.viewport } else { m.offset + m.viewport });
                }
                if jump || back || forward {
                    // Button availability uses the previous layout's scroll metrics.
                    ui.request_repaint();
                }
            });
            area
        })
    })
}

/// A speaker and time on the canvas, then the original and any translations on one opaque card.
/// Set the column width and alignment at the call site. Use the raised surface for the local speaker.
pub fn message_bubble(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    speaker: &str,
    time: &str,
    original: &str,
    translations: &[&str],
    local: bool,
) {
    let p = theme.control_palette();
    let s = theme.spacing;
    let scale = crate::widgets::scale(theme);
    ui.column().w_fill().gap(5.0 * scale).children(|ui| {
        let width = ui.available_width();
        let meta = Style::row().w_fill().gap(7.0 * scale).flex_wrap();
        ui.container(meta).children(|ui| {
            for text in [speaker, time] {
                let size = theme.typography.description;
                let natural = ui.font_system().measure(Font::ui(size), text).ceil();
                ui.text(text).w(natural.min(width)).text_size(size).text_color(p.description_text);
            }
        });
        ui.column()
            .w_fill()
            .px(s.medium)
            .py(s.small + s.xsmall)
            .gap(s.small)
            .rounded(theme.radii.group)
            .border(1, p.border)
            .bg(if local { p.surface_elevated } else { p.surface })
            .children(|ui| {
                ui.text(original).w_fill().text_size(theme.typography.body_large).text_color(p.text);
                let mut lines = translations.iter().filter(|line| !line.trim().is_empty()).peekable();
                if lines.peek().is_some() {
                    separator(ui, theme);
                    for line in lines {
                        ui.text(line).w_fill().text_size(theme.typography.readout).text_color(p.secondary_text);
                    }
                }
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::{App, Context, Key, Offscreen};

    const ORIGINAL: &str = "長い日本語の字幕を狭い表示でも最後まで読めるように折り返します。";
    struct Scene {
        theme: SegalTheme,
        query: String,
        translated: bool,
        started: bool,
    }

    impl App for Scene {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let theme = &self.theme;
            ui.column().w_fill().gap(theme.spacing.small).children(|ui| {
                search_field(ui, theme, &mut self.query, "Search", Some("Ctrl K"));
                ui.row().gap(theme.spacing.small).children(|ui| {
                    action_row(
                        ui,
                        theme,
                        "Move",
                        |ui| ui.button("Prev").ghost().response(),
                        "Edit",
                        |ui| ui.button("Copy").ghost().response(),
                    );
                    if round_action(ui, IconName::Info, "Start", self.started).clicked() {
                        self.started = true;
                    }
                });
                let lines: &[&str] = if self.translated { &["First", " \t ", "Second"] } else { &[" "] };
                message_bubble(ui, theme, "話者", "12:34", ORIGINAL, lines, self.translated);
            });
        }
    }

    #[test]
    fn search_field_hides_only_the_shortcut_that_would_crowd_the_editor() {
        struct Search(SegalTheme, Option<&'static str>);
        impl App for Search {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                search_field(ui, &self.0, &mut String::new(), "Search", self.1);
            }
        }

        let theme = SegalTheme::default().with_ui_scaling(100);
        let editor_width = |binding, visible| {
            let mut ctx = Context::new(theme.to_cpui_theme());
            let mut target = Offscreen::new(330., 80., 1.).unwrap();
            let mut app = Search(theme, binding);
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
            let tree = ctx.accessibility();
            if let Some(key) = binding.filter(|key| !key.is_empty()) {
                assert_eq!(tree.nodes.iter().any(|(_, n)| n.value() == Some(key)), visible, "{key}");
            }
            let (_, input) = tree.nodes.iter().find(|(_, n)| n.role() == Role::TextInput).unwrap();
            input.bounds().unwrap().width()
        };
        let full_width = editor_width(None, false);
        assert_eq!(editor_width(Some(""), false), full_width);
        assert_eq!(editor_width(Some("Ctrl Shift Alt Backspace"), false), full_width);
        assert!(editor_width(Some("Ctrl K"), true) < full_width);
    }

    #[test]
    fn short_history_aligns_replies_and_hides_unavailable_actions() {
        struct History(SegalTheme);
        impl App for History {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(220).h(480).children(|ui| {
                    message_scroller(ui, &self.0, "chat", ["Older", "Newer", "Latest"], |ui| {
                        history_message(ui, &self.0, "Mika", "10:41", "Hello", false);
                        history_message(ui, &self.0, "Ren", "10:42", "Hi", true);
                    });
                });
            }
        }
        for scale in [40, 100, 200] {
            let theme = SegalTheme::default().with_ui_scaling(scale);
            let mut ctx = Context::new(theme.to_cpui_theme());
            let mut target = Offscreen::new(480., 500., 1.).unwrap();
            let mut app = History(theme);
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
            let tree = ctx.accessibility();
            assert!(!tree.nodes.iter().any(|(_, node)| node.role() == Role::Button));
            let bounds =
                |label| tree.nodes.iter().find(|(_, node)| node.value() == Some(label)).unwrap().1.bounds().unwrap();
            let incoming = bounds("Hello");
            let local = bounds("Hi");
            assert!(incoming.y1 < local.y0 && local.x1 <= 220.);
            if scale == 100 {
                assert!(incoming.x0 < local.x0);
            }
        }
    }

    #[test]
    fn long_history_messages_wrap_inside_the_column() {
        struct History;
        impl App for History {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(180).children(|ui| {
                    history_message(ui, &SegalTheme::default(), "A long display name", "10:41", ORIGINAL, true);
                });
            }
        }
        let mut ctx = Context::new(SegalTheme::default().to_cpui_theme());
        let mut target = Offscreen::new(400., 600., 1.).unwrap();
        for _ in 0..3 {
            ctx.frame(&mut target, &mut History);
        }
        let tree = ctx.accessibility();
        let body = tree.nodes.iter().find(|(_, node)| node.value() == Some(ORIGINAL)).unwrap().1.bounds().unwrap();
        assert!(body.x0 >= 0. && body.x1 <= 180. && body.height() > 30., "{body:?}");
    }

    #[test]
    fn keyboard_paging_preserves_position_until_returning_to_latest() {
        struct History {
            key: &'static str,
            count: usize,
            offset: f32,
            viewport: f32,
            following: bool,
        }
        impl App for History {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let area = message_scroller(ui, &SegalTheme::default(), self.key, ["Older", "Newer", "Latest"], |ui| {
                    for n in 0..self.count {
                        ui.text(format!("Message {n}"));
                    }
                });
                self.offset = ui.scroll_offset(&area);
                self.viewport = ui.scroll_metrics(&area).unwrap_or_default().viewport;
                self.following = ui.is_scrolled_to_end(&area);
            }
        }
        let mut app = History { key: "chat", count: 30, offset: 0., viewport: 0., following: false };
        let mut target = Offscreen::new(320., 220., 1.).unwrap();
        let mut ctx = Context::new(SegalTheme::default().to_cpui_theme());
        ctx.set_window_focused(true);
        let mut render = |app: &mut History, keys: &[Key]| {
            for &key in keys {
                ctx.input.keys.push(key);
                ctx.frame(&mut target, app);
            }
            for _ in 0..3 {
                ctx.frame(&mut target, app);
            }
        };
        render(&mut app, &[]);
        let start = app.offset;
        let page = app.viewport;
        assert!(page > 0. && start > page && app.following);
        render(&mut app, &[Key::Tab, Key::Enter]);
        let reading = app.offset;
        assert_eq!(reading, start - page);
        assert!(!app.following);
        app.count += 10;
        render(&mut app, &[]);
        assert_eq!(app.offset, reading);
        render(&mut app, &[Key::Tab, Key::Enter]);
        assert_eq!(app.offset, reading + page);
        assert!(!app.following);
        render(&mut app, &[Key::Tab, Key::Enter]);
        assert!(app.following && app.offset > start);
        let latest = app.offset;
        app.count += 1;
        render(&mut app, &[]);
        assert!(app.following && app.offset > latest);

        let end = app.offset;
        render(&mut app, &[Key::Tab, Key::Enter]);
        assert!(!app.following);
        app.key = "other";
        render(&mut app, &[]);
        assert!(app.following);
        assert_eq!(app.offset, end);
    }

    #[test]
    fn empty_results_wrap_and_clear_from_the_keyboard() {
        use std::time::{Duration, Instant};

        const TITLE: &str = "検索条件に一致する会話はありません";
        const HINT: &str = "別のキーワードで検索するか、検索条件を解除してください。";
        const CLEAR: &str = "検索条件をすべて解除";
        struct Results(SegalTheme, String);
        impl App for Results {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(220).children(|ui| {
                    if empty_search(ui, &self.0, TITLE, HINT, CLEAR).clicked() {
                        self.1.clear();
                    }
                });
            }
        }
        for scale in [40, 100, 200] {
            let theme = SegalTheme::default().with_ui_scaling(scale);
            let mut app = Results(theme, "test".into());
            let mut target = Offscreen::new(480., 800., 1.).unwrap();
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let start = Instant::now();
            ctx.input.time = Some(start);
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
            let tree = ctx.accessibility();
            for (role, text) in [(Role::Heading, TITLE), (Role::Label, HINT), (Role::Button, CLEAR)] {
                let (_, node) =
                    tree.nodes.iter().find(|(_, n)| n.role() == role && n.label().or(n.value()) == Some(text)).unwrap();
                let b = node.bounds().unwrap();
                assert!(b.x0 >= 0. && b.x1 <= 220., "{scale}% {text} {b:?}");
                if role == Role::Button && scale == 100 {
                    assert!(b.width() > b.height(), "{scale}% {text} {b:?}");
                }
                if role == Role::Button && scale == 200 {
                    assert_eq!(b.width(), b.height());
                    assert!(!tree.nodes.iter().any(|(_, n)| n.role() == Role::Tooltip));
                    ctx.input.pointer = Some(((b.x0 + b.width() / 2.) as f32, (b.y0 + b.height() / 2.) as f32));
                    for ms in [16, 516] {
                        ctx.input.time = Some(start + Duration::from_millis(ms));
                        ctx.frame(&mut target, &mut app);
                    }
                    let nodes = ctx.accessibility().nodes;
                    let (_, tip) = nodes.iter().find(|(_, n)| n.role() == Role::Tooltip).unwrap();
                    let text = nodes.iter().filter(|(id, _)| tip.children().contains(id)).find_map(|(_, n)| n.value());
                    assert_eq!(text, Some(CLEAR));
                }
            }
            assert_eq!(app.1, "test");
            for key in [Key::Tab, Key::Enter] {
                ctx.input.keys.push(key);
                ctx.frame(&mut target, &mut app);
            }
            assert!(app.1.is_empty());
        }
    }

    #[test]
    fn round_action_uses_an_opaque_secondary_fill_when_disabled() {
        struct Action(bool);
        impl App for Action {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                round_action(ui, IconName::Info, "Start", self.0);
            }
        }

        let (accent, secondary) = (0x123456, 0x654321);
        let mut theme = SegalTheme::default().to_cpui_theme();
        theme.accent = cpui::Color::hex(accent);
        theme.secondary = cpui::Color::hex(secondary);
        for (disabled, expected) in [(false, accent), (true, secondary)] {
            let mut ctx = Context::new(theme);
            let mut target = Offscreen::new(80., 60., 1.).unwrap();
            ctx.frame(&mut target, &mut Action(disabled));
            let tree = ctx.accessibility();
            let (_, button) = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button).unwrap();
            let b = button.bounds().unwrap();
            let x = (b.x0 + b.width() / 8.) as u32;
            let y = (b.y0 + b.height() / 2.) as u32;
            let shot = target.snapshot();
            assert_eq!(shot.pixels[(y * shot.width + x) as usize] & 0x00ff_ffff, expected, "disabled={disabled}");
        }
    }

    #[test]
    fn only_the_regular_button_paints_its_name() {
        use std::time::{Duration, Instant};

        struct Action(&'static str, bool);
        impl App for Action {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                if self.1 {
                    round_action(ui, IconName::Info, self.0, false);
                } else {
                    ui.button(self.0).primary();
                }
            }
        }
        let render = |name, round| {
            let mut target = Offscreen::new(260., 60., 1.).unwrap();
            let mut ctx = Context::new(SegalTheme::lilac().to_cpui_theme());
            let mut action = Action(name, round);
            let start = Instant::now();
            ctx.input.time = Some(start);
            ctx.frame(&mut target, &mut action);
            let pixels = target.snapshot().pixels.clone();
            let nodes = ctx.accessibility().nodes;
            let (_, button) = nodes.iter().find(|(_, n)| n.role() == Role::Button).unwrap();
            assert_eq!(button.label(), Some(name));
            if round {
                assert!(!nodes.iter().any(|(_, n)| n.role() == Role::Tooltip));
                let b = button.bounds().unwrap();
                ctx.input.pointer = Some(((b.x0 + b.width() / 2.) as f32, (b.y0 + b.height() / 2.) as f32));
                for ms in [16, 516] {
                    ctx.input.time = Some(start + Duration::from_millis(ms));
                    ctx.frame(&mut target, &mut action);
                }
                let nodes = ctx.accessibility().nodes;
                let (_, tip) = nodes.iter().find(|(_, n)| n.role() == Role::Tooltip).unwrap();
                let text = nodes.iter().filter(|(id, _)| tip.children().contains(id)).find_map(|(_, n)| n.value());
                assert_eq!(text, Some(name));
            }
            pixels
        };
        assert!(render("Start", true) == render("Start conversation", true));
        assert!(render("Start", false) != render("Start conversation", false));
    }

    #[test]
    fn blank_translations_leave_the_message_bubble_unchanged() {
        struct Bubble(&'static [&'static str]);
        impl App for Bubble {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                message_bubble(ui, &SegalTheme::default(), "Mika", "12:34", "Hello", self.0, false);
            }
        }
        let render = |translations| {
            let mut app = Bubble(translations);
            let mut ctx = Context::new(SegalTheme::default().to_cpui_theme());
            let mut target = Offscreen::new(320., 160., 1.).unwrap();
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
            target.snapshot().pixels.clone()
        };
        let original = render(&[]);
        assert!(render(&["", " ", "\t", "\u{3000}"]) == original);
        assert!(render(&["Bonjour"]) != original);
    }

    #[test]
    fn bubbles_use_the_elevated_surface_only_for_the_local_speaker() {
        struct Bubble {
            theme: SegalTheme,
            local: bool,
        }
        impl App for Bubble {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                message_bubble(ui, &self.theme, "Mika", "12:34", "Hello", &[], self.local);
            }
        }
        let (surface, elevated) = (0x123456, 0x654321);
        let mut theme = SegalTheme::default();
        theme.palette.surface = cpui::Color::hex(surface);
        theme.palette.surface_elevated = cpui::Color::hex(elevated);
        for (local, expected) in [(false, surface), (true, elevated)] {
            let mut app = Bubble { theme, local };
            let mut ctx = Context::new(theme.to_cpui_theme());
            let mut target = Offscreen::new(320., 160., 1.).unwrap();
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
            let tree = ctx.accessibility();
            let (_, node) = tree.nodes.iter().find(|(_, n)| n.value() == Some("Hello")).unwrap();
            let b = node.bounds().unwrap();
            let x = ((b.x0 + b.x1) / 2.) as u32;
            let y = (b.y0 - f64::from(theme.spacing.small + theme.spacing.xsmall) / 2.) as u32;
            let shot = target.snapshot();
            assert_eq!(shot.pixels[(y * shot.width + x) as usize] & 0x00ff_ffff, expected, "local={local}");
        }
    }

    #[test]
    fn unbroken_messages_and_translations_wrap_inside_the_bubble() {
        const SOURCE: &str = "0123456789abcdef0123456789abcdef0123456789abcdef";
        const TRANSLATED: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNOPQRSTUVWXYZ";
        struct Bubble(SegalTheme);
        impl App for Bubble {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(220).children(|ui| {
                    message_bubble(ui, &self.0, "Mika", "12:34", SOURCE, &[TRANSLATED], false);
                });
            }
        }
        for scale in [100, 200] {
            let theme = SegalTheme::default().with_ui_scaling(scale);
            let mut app = Bubble(theme);
            let mut ctx = Context::new(theme.to_cpui_theme());
            let mut target = Offscreen::new(480., 1200., 1.).unwrap();
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
            let tree = ctx.accessibility();
            let bounds = |text| {
                let (_, node) = tree.nodes.iter().find(|(_, n)| n.value() == Some(text)).unwrap();
                node.bounds().unwrap()
            };
            let inset = f64::from(theme.spacing.medium);
            let wrapped_bounds = |text, size: f32| {
                let b = bounds(text);
                assert!(b.x0 >= inset && b.x1 <= 220. - inset, "{scale}% {text} {b:?}");
                assert!(b.height() > 2. * f64::from(size), "{scale}% {text} {b:?}");
                b
            };
            let speaker = bounds("Mika");
            let time = bounds("12:34");
            let source = wrapped_bounds(SOURCE, theme.typography.body_large);
            let translation = wrapped_bounds(TRANSLATED, theme.typography.readout);
            let same_row = speaker.y0 < time.y1 && time.y0 < speaker.y1;
            assert!(speaker.y1 <= time.y0 || (same_row && speaker.x1 <= time.x0));
            assert!(speaker.y1 <= source.y0 && time.y1 <= source.y0);
            assert!(source.y1 < translation.y0);
        }
    }

    #[test]
    fn conversation_controls_fit_and_keep_their_keyboard_order() {
        for (scale, width, hint, translated) in
            [(40, 380., true, false), (100, 380., true, true), (100, 240., false, false), (200, 380., false, true)]
        {
            let theme = SegalTheme::lilac().with_ui_scaling(scale);
            let mut app = Scene { theme, query: String::new(), translated, started: false };
            let mut target = Offscreen::new(width, 900., 1.).unwrap();
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            for _ in 0..3 {
                ctx.frame(&mut target, &mut app);
            }
            let tree = ctx.accessibility();
            let named = |role, name| {
                tree.nodes
                    .iter()
                    .find(|(_, n)| n.role() == role && n.label() == Some(name))
                    .unwrap()
                    .1
                    .bounds()
                    .unwrap()
            };
            let has = |value| tree.nodes.iter().any(|(_, n)| n.value() == Some(value));
            assert_eq!(has("Ctrl K"), hint);
            let input = named(Role::TextInput, "Search");
            assert!(input.width() > 0.0);
            let bounds = |text| tree.nodes.iter().find(|(_, n)| n.value() == Some(text)).unwrap().1.bounds().unwrap();
            if hint {
                assert!(input.x1 < bounds("Ctrl K").x0);
            }
            assert!(has(ORIGINAL) && has("話者") && has("12:34"));
            assert_eq!(has("First"), translated);
            assert_eq!(has("Second"), translated);
            if translated {
                assert_eq!(bounds("First").y0 - bounds(ORIGINAL).y1, 2.0 * theme.spacing.small as f64 + 1.0);
                assert_eq!(bounds("Second").y0 - bounds("First").y1, theme.spacing.small as f64);
            }
            assert!(named(Role::Group, "Move").x1 < named(Role::Group, "Edit").x0);
            let button = named(Role::Button, "Start");
            assert_eq!(button.width(), button.height());
            assert_eq!(button.width(), theme.to_cpui_theme().control_height as f64);
            for (_, node) in &tree.nodes {
                if let Some(b) = node.bounds() {
                    assert!(b.x1 <= width as f64 + 1., "{scale} {:?} {:?} {b:?}", node.role(), node.value());
                }
            }
            ctx.input.keys.push(Key::Tab);
            ctx.frame(&mut target, &mut app);
            ctx.input.text.push_str("検索");
            ctx.frame(&mut target, &mut app);
            assert_eq!(app.query, "検索");
            for key in [Key::Tab, Key::Tab, Key::Tab, Key::Enter] {
                ctx.input.keys.push(key);
                ctx.frame(&mut target, &mut app);
            }
            assert!(app.started);
            ctx.frame(&mut target, &mut app);
            assert!(ctx.accessibility().nodes.iter().any(|(_, n)| n.label() == Some("Start") && n.is_disabled()));
            if hint {
                let b = bounds("Ctrl K");
                ctx.input.pointer = Some(((b.x0 + b.width() / 2.) as f32, (b.y0 + b.height() / 2.) as f32));
                ctx.frame(&mut target, &mut app);
                (ctx.input.pressed, ctx.input.down) = (true, true);
                ctx.frame(&mut target, &mut app);
                (ctx.input.released, ctx.input.down) = (true, false);
                ctx.frame(&mut target, &mut app);
                ctx.input.text.push('語');
                ctx.frame(&mut target, &mut app);
                assert!(app.query.contains('語'));
            }
        }
    }
}
