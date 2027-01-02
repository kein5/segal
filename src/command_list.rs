//! A list the user searches by typing, such as the nodes that can be added to a graph.
//!
//! The field keeps the keyboard while the arrows move through the results. It goes in a
//! [`dialog`](crate::dialog), a popover or a panel. For one choice in a form use
//! [`combobox`](crate::combobox), and for settings pages
//! [`settings_command`](crate::settings_command).

use cpui::accesskit::Role;
use cpui::{IconName, Key, Rect, Response, Style, Ui};

use crate::widgets::{RowSelection, region_with_response, scale};
use crate::{SegalTheme, empty_search, focus_when_shown};

/// One entry of a [`CommandList`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandItem<'a, Id> {
    pub id: Id,
    pub label: &'a str,
    /// What the entry does, in a few words. It is not searched. Empty for none.
    pub detail: &'a str,
    /// The heading the entry stands under while nothing is typed. Entries of one group stand
    /// together where the first of them is.
    pub group: &'a str,
    pub icon: Option<IconName>,
    /// Other words that find the entry.
    pub aliases: &'a [&'a str],
    /// Why the entry cannot be chosen now. It stays in the list and shows the reason.
    pub unavailable: Option<&'a str>,
}

/// The words of a [`CommandList`].
#[derive(Clone, Copy, Debug)]
pub struct CommandLabels<'a> {
    /// The empty field's hint, and its name for assistive technology.
    pub prompt: &'a str,
    /// How many entries of how many match, for example `3 of 12`.
    pub count: fn(usize, usize) -> String,
    /// Shown when nothing matches, with a second line on what to do and a button that clears
    /// the field.
    pub empty: &'a str,
    pub hint: &'a str,
    pub clear: &'a str,
}

/// How well an entry matches, the best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Match {
    Exact,
    Prefix,
    Within,
    Scattered,
}

/// `query` is trimmed and in lower case.
fn matches(query: &str, words: &str) -> Option<Match> {
    let words = words.to_lowercase();
    if words == query {
        return Some(Match::Exact);
    }
    match words.find(query) {
        Some(0) => return Some(Match::Prefix),
        Some(_) => return Some(Match::Within),
        None => {}
    }
    let mut rest = words.chars();
    let in_order = query.chars().filter(|c| !c.is_whitespace()).all(|c| rest.any(|next| next == c));
    in_order.then_some(Match::Scattered)
}

/// The entries that match `query`, the best first. An entry whose label matches stands before
/// one found by another word as well as it does. A shorter label breaks the tie, then the
/// order the application gave.
fn ranked<Id>(items: &[CommandItem<'_, Id>], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let rank = |item: &CommandItem<'_, Id>| {
        let label = matches(&query, item.label).map(|found| (found, false));
        let alias = item.aliases.iter().filter_map(|alias| matches(&query, alias)).min().map(|found| (found, true));
        label.into_iter().chain(alias).min()
    };
    let mut found: Vec<_> = items.iter().enumerate().filter_map(|(i, item)| Some((rank(item)?, i))).collect();
    found.sort_by_key(|&(rank, i)| (rank, items[i].label.chars().count(), i));
    found.into_iter().map(|(_, i)| i).collect()
}

/// The entries under their groups, for an empty query.
fn grouped<'a, Id>(items: &[CommandItem<'a, Id>]) -> Vec<Row<'a>> {
    let mut groups: Vec<&str> = Vec::new();
    for item in items {
        if !groups.contains(&item.group) {
            groups.push(item.group);
        }
    }
    let mut rows = Vec::with_capacity(items.len() + groups.len());
    for group in groups {
        if !group.is_empty() {
            rows.push(Row::Heading(group));
        }
        rows.extend(items.iter().enumerate().filter(|(_, item)| item.group == group).map(|(i, _)| Row::Item(i)));
    }
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row<'a> {
    Heading(&'a str),
    Item(usize),
}

impl Row<'_> {
    fn item(self) -> Option<usize> {
        match self {
            Row::Item(i) => Some(i),
            Row::Heading(_) => None,
        }
    }
}

/// What is typed and which entry the next Enter chooses. Keep one for each list.
///
/// ```
/// use segal_cpui::{cpui, CommandItem, CommandLabels, CommandList, SegalTheme};
/// let theme = SegalTheme::default();
/// let mut list = CommandList::default();
/// cpui::doctest::show(move |ui| {
///     let item = |id, label, detail| CommandItem {
///         id, label, detail, group: "Geometry", icon: None, aliases: &[], unavailable: None,
///     };
///     let items = [item(1, "Resize", "Change the pixel size"), item(2, "Crop", "Cut the edges off")];
///     let labels = CommandLabels {
///         prompt: "Search nodes",
///         count: |found, all| format!("{found} of {all}"),
///         empty: "No matching node",
///         hint: "Try another word.",
///         clear: "Clear search",
///     };
///     ui.column().w(360).h(320).children(|ui| {
///         if let Some(id) = list.show(ui, &theme, &items, labels) {
///             // Add node `id`.
///         }
///     });
/// });
/// ```
#[derive(Clone, Debug)]
pub struct CommandList<Id> {
    query: String,
    active: Option<Id>,
    selection: RowSelection,
    /// Start over with the first entry: the list is new, or the query changed.
    restart: bool,
}

impl<Id> Default for CommandList<Id> {
    fn default() -> Self {
        Self { query: String::new(), active: None, selection: RowSelection::default(), restart: true }
    }
}

impl<Id: Clone + PartialEq> CommandList<Id> {
    /// Clears the field and goes back to the first entry. Call it when the list opens again.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// What is typed in the field.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// The entry the next Enter chooses, for a preview beside the list.
    pub fn active(&self) -> Option<&Id> {
        self.active.as_ref()
    }

    /// Fills its container with the field and the results. Bound the container's height, since
    /// the results scroll in what the field leaves. The field takes the keyboard when it
    /// appears.
    ///
    /// Returns the entry the user chose with a click or with Enter. Up and Down move through
    /// the results and stop at the ends. An unavailable entry can be reached and read, and
    /// choosing it does nothing. If the active entry disappears from `items`, Enter does
    /// nothing until the user moves to another one.
    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        items: &[CommandItem<'_, Id>],
        labels: CommandLabels<'_>,
    ) -> Option<Id> {
        ui.column().fill().gap(theme.spacing.small).children(|ui| self.declare(ui, theme, items, labels))
    }

    fn declare(
        &mut self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        items: &[CommandItem<'_, Id>],
        labels: CommandLabels<'_>,
    ) -> Option<Id> {
        // The arrows belong to the input method while it composes, and to the list otherwise.
        // Take them before the field is declared, or it moves its caret with them.
        let typing = ui.local("command-focus", || false);
        let composing = !ui.input().preedit.is_empty();
        let mut step = 0isize;
        if typing && !composing {
            for (key, by) in [(Key::Up, -1), (Key::Down, 1), (Key::PageUp, -8), (Key::PageDown, 8)] {
                if ui.take_key(key) {
                    step += by;
                }
            }
        }

        let active = self.active_item(items);
        let field = ui.text_input(&mut self.query).w_fill().icon(IconName::Search).clearable();
        let mut field = field.placeholder(labels.prompt).aria_label(labels.prompt);
        if let Some(item) = active.map(|i| &items[i]) {
            // Assistive technology follows the field, so the field says which entry is active.
            field = match item.unavailable {
                Some(reason) => field.aria_description(format_args!("{}, {reason}", item.label)),
                None => field.aria_description(item.label),
            };
        }
        let field = field.response();
        focus_when_shown(ui, &field);
        if field.focused() != typing {
            ui.local_mut("command-focus", || false, |kept| *kept = field.focused());
        }
        self.restart |= field.changed();

        let searching = !self.query.trim().is_empty();
        let rows =
            if searching { ranked(items, &self.query).into_iter().map(Row::Item).collect() } else { grouped(items) };
        let found = rows.iter().filter(|row| row.item().is_some()).count();
        if found == 0 {
            self.active = None;
            self.none(ui, theme, labels, &field);
            return None;
        }

        let mut reveal = self.restart;
        let mut at = self.active_item(items).and_then(|i| rows.iter().position(|&row| row == Row::Item(i)));
        if std::mem::take(&mut self.restart) {
            self.selection = RowSelection::default();
            at = rows.iter().position(|row| row.item().is_some());
        }
        if step != 0 {
            at = moved(&rows, at, step);
            reveal = true;
        }

        let height = theme.typography.description * 1.5;
        ui.row().w_fill().justify_end().px(theme.spacing.medium).children(|ui| {
            let count = ui.text((labels.count)(found, items.len())).text_size(theme.typography.description);
            count.line_height(height).text_color(theme.palette.description_text);
        });

        // The pointer takes the highlight only when it moves. Otherwise rows that scroll under
        // a resting pointer would take it back from the keyboard.
        let pointer = ui.pointer();
        let pointed = ui.local_mut("command-pointer", || None, |last| std::mem::replace(last, pointer) != pointer);
        let (mut chosen, mut hovered) = (None, None);
        let list = ui.list(rows.len()).estimated_row_height(row_height(theme)).fill().show(|ui, row| match rows[row] {
            Row::Heading(group) => heading(ui, theme, group),
            Row::Item(i) => {
                let active = at == Some(row);
                let response = self
                    .selection
                    .row(ui, theme, active, |ui, moving| entry(ui, theme, &items[i], active && !moving, searching));
                if response.hovered() {
                    hovered = Some(row);
                }
                if response.clicked() {
                    chosen = Some(row);
                }
            }
        });
        if pointed && hovered.is_some() && hovered != at {
            at = hovered;
            ui.request_repaint();
        }
        if reveal && let Some(at) = at {
            // Bring the first entry's heading into view with it.
            let row = if at == 1 && rows[0].item().is_none() { 0 } else { at };
            ui.scroll_to_row(&list, row);
            ui.request_repaint();
        }
        self.active = at.and_then(|row| rows[row].item()).map(|i| items[i].id.clone());
        if chosen.is_some() {
            // The press took the keyboard from the field.
            ui.focus(&field);
        } else if field.submitted() && !composing {
            chosen = at;
        }
        let item = &items[chosen.and_then(|row| rows[row].item())?];
        item.unavailable.is_none().then(|| item.id.clone())
    }

    fn active_item(&self, items: &[CommandItem<'_, Id>]) -> Option<usize> {
        let active = self.active.as_ref()?;
        items.iter().position(|item| item.id == *active)
    }

    fn none(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme, labels: CommandLabels<'_>, field: &Response) {
        ui.column().w_fill().py(theme.spacing.large).children(|ui| {
            if empty_search(ui, theme, labels.empty, labels.hint, labels.clear).clicked() {
                self.query.clear();
                self.restart = true;
                ui.focus(field);
                ui.request_repaint();
            }
        });
    }
}

/// The row `step` entries away from `at`, not counting headings.
fn moved(rows: &[Row<'_>], at: Option<usize>, step: isize) -> Option<usize> {
    let entries: Vec<usize> = (0..rows.len()).filter(|&row| rows[row].item().is_some()).collect();
    let Some(at) = at.and_then(|at| entries.iter().position(|&row| row == at)) else {
        return if step > 0 { entries.first().copied() } else { entries.last().copied() };
    };
    let to = at.saturating_add_signed(step).min(entries.len().checked_sub(1)?);
    Some(entries[to])
}

fn row_height(theme: &SegalTheme) -> f32 {
    (32.0 * scale(theme)).round()
}

fn heading(ui: &mut Ui<'_>, theme: &SegalTheme, group: &str) {
    let row =
        ui.row().w_fill().min_h(row_height(theme)).px(theme.spacing.medium).py(theme.spacing.small).items_center();
    row.children(|ui| {
        let text = ui.text(group).text_size(theme.typography.description).font_medium();
        text.text_color(theme.palette.secondary_text).aria_role(Role::Heading).aria_label(group).truncate();
    });
}

/// Group, detail or reason: what stands under an entry's name.
fn second_line<'a, Id>(item: &CommandItem<'a, Id>) -> &'a str {
    item.unavailable.unwrap_or(item.detail)
}

fn entry<Id>(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    item: &CommandItem<'_, Id>,
    active: bool,
    searching: bool,
) -> Response {
    let p = theme.control_palette();
    let mut style = Style::row()
        .w_fill()
        .min_h(row_height(theme))
        .px(theme.spacing.medium)
        .py(theme.spacing.small)
        .gap(theme.spacing.small)
        .items_center()
        .rounded(theme.radii.control);
    if active {
        style = style.bg(p.selected);
    }
    let detail = second_line(item);
    let ink = if item.unavailable.is_some() { p.secondary_text } else { p.text };
    let (_, response) = region_with_response(ui, style, Role::ListBoxOption, item.label, detail, |ui| {
        if let Some(icon) = item.icon {
            let size = (16.0 * scale(theme)).round();
            let canvas = ui.canvas(size, size).pointer_events_none();
            canvas.paint(|painter| painter.icon(icon, Rect::new(0.0, 0.0, size, size), p.secondary_text));
        }
        ui.column().w_fill().gap(theme.spacing.xsmall).children(|ui| {
            ui.text(item.label).text_color(ink).truncate();
            if !detail.is_empty() {
                let line = ui.text(detail).text_size(theme.typography.description);
                line.text_color(p.secondary_text).truncate();
            }
        });
        // The results of a search stand without headings, so each one names its group.
        if searching && !item.group.is_empty() {
            let group = ui.text(item.group).text_size(theme.typography.description);
            group.text_color(p.secondary_text);
        }
    });
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::{App, Context, Offscreen};

    fn item<'a>(id: u32, label: &'a str, group: &'a str) -> CommandItem<'a, u32> {
        CommandItem { id, label, detail: "", group, icon: None, aliases: &[], unavailable: None }
    }

    #[test]
    fn an_exact_name_stands_first_then_a_prefix_then_the_rest() {
        let mut items = vec![
            item(0, "Slab averaging", ""),
            item(1, "Autosave", ""),
            item(2, "Save Project As", ""),
            item(3, "Save", ""),
            item(4, "Store", ""),
            item(5, "Crop", ""),
        ];
        items[4].aliases = &["save"];
        let ids = |query: &str| -> Vec<u32> { ranked(&items, query).into_iter().map(|i| items[i].id).collect() };
        // "Store" is found by another word, so it stands after the label that matches as well.
        assert_eq!(ids("save"), [3, 4, 2, 1, 0]);
        assert_eq!(ids("  SAVE "), [3, 4, 2, 1, 0], "case and spaces around the words do not matter");
        assert_eq!(ids("save as"), [2]);
        assert!(ids("zzz").is_empty());
        let words = [item(0, "画像を保存", ""), item(1, "保存", "")];
        assert_eq!(ranked(&words, "保存"), [1, 0]);
    }

    #[test]
    fn groups_keep_the_order_of_their_first_entry() {
        let items = [item(0, "Crop", "Geometry"), item(1, "Blend", "Color"), item(2, "Resize", "Geometry")];
        use Row::*;
        assert_eq!(grouped(&items), [Heading("Geometry"), Item(0), Item(2), Heading("Color"), Item(1)]);
        assert_eq!(grouped(&[item(0, "Crop", "")]), [Item(0)], "no heading without a name");
    }

    #[test]
    fn the_arrows_skip_headings_and_stop_at_the_ends() {
        use Row::*;
        let rows = [Heading("A"), Item(0), Heading("B"), Item(1), Item(2)];
        assert_eq!(moved(&rows, None, 1), Some(1));
        assert_eq!(moved(&rows, None, -1), Some(4));
        assert_eq!(moved(&rows, Some(1), 1), Some(3));
        assert_eq!(moved(&rows, Some(1), -1), Some(1));
        assert_eq!(moved(&rows, Some(3), 8), Some(4));
        assert_eq!(moved(&[], None, 1), None);
    }

    struct Demo {
        theme: SegalTheme,
        list: CommandList<u32>,
        items: Vec<CommandItem<'static, u32>>,
        chosen: Vec<u32>,
    }
    impl App for Demo {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let labels = CommandLabels {
                prompt: "Search nodes",
                count: |found, all| format!("{found} of {all}"),
                empty: "No matching node",
                hint: "Try another word.",
                clear: "Clear search",
            };
            ui.column().fill().p(12).children(|ui| {
                self.chosen.extend(self.list.show(ui, &self.theme, &self.items, labels));
            });
        }
    }

    struct Stage(Context, Offscreen, Demo);
    impl Stage {
        fn new(scale: i64, count: u32) -> Self {
            let theme = SegalTheme::default().with_ui_scaling(scale).with_reduced_motion(true);
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let mut items = vec![item(1, "Resize", "Geometry"), item(2, "Crop", "Geometry"), item(3, "Blend", "Color")];
            items[2].unavailable = Some("Needs a mask input");
            items.extend((4..=count).map(|id| item(id, "Filter", "Filters")));
            let demo = Demo { theme, list: CommandList::default(), items, chosen: vec![] };
            let mut stage = Self(ctx, Offscreen::new(360., 320., 1.).unwrap(), demo);
            stage.frame();
            stage
        }
        fn frame(&mut self) {
            for _ in 0..4 {
                self.0.frame(&mut self.1, &mut self.2);
            }
        }
        fn key(&mut self, key: Key) {
            self.0.input.keys.push(key);
            self.frame();
        }
        fn type_text(&mut self, text: &str) {
            self.0.input.text = text.into();
            self.frame();
        }
        fn node(&self, label: &str) -> Option<cpui::accesskit::Node> {
            let nodes = self.0.accessibility().nodes;
            nodes.into_iter().map(|(_, node)| node).find(|n| n.label() == Some(label) || n.value() == Some(label))
        }
        fn click(&mut self, label: &str) {
            let b = self.node(label).unwrap().bounds().unwrap();
            self.0.input.pointer = Some(((b.x0 + b.x1) as f32 / 2., (b.y0 + b.y1) as f32 / 2.));
            self.frame();
            (self.0.input.down, self.0.input.pressed) = (true, true);
            self.frame();
            (self.0.input.down, self.0.input.released) = (false, true);
            self.frame();
        }
    }

    #[test]
    fn command_labels_follow_the_spacing_scale() {
        for scale in [100, 150] {
            let mut s = Stage::new(scale, 3);
            s.2.items[0].detail = "Change the pixel size";
            s.frame();
            let bounds = |label| s.node(label).unwrap().bounds().unwrap();
            let heading = bounds("Geometry");
            let count = bounds("3 of 3");
            let two_lines = bounds("Resize");
            let one_line = bounds("Crop");
            let space = s.2.theme.spacing;
            assert_eq!(heading.x0 - two_lines.x0, f64::from(space.medium));
            assert_eq!(two_lines.x1 - count.x1, f64::from(space.medium));
            // Shorter fonts leave extra space above and below the centered heading.
            let centered = (f64::from(row_height(&s.2.theme)) - heading.height()) / 2.0;
            assert_eq!(two_lines.y0 - heading.y1, centered.max(f64::from(space.small)));

            // The heading and detail can round to different heights at fractional scales.
            // Measure the gap on the same entry with and without spacing.
            s.2.theme.spacing.xsmall = 0.0;
            s.frame();
            let without_gap = s.node("Resize").unwrap().bounds().unwrap();
            assert!(without_gap.height() > one_line.height());
            assert_eq!(two_lines.height() - without_gap.height(), f64::from(space.xsmall));
        }
    }

    #[test]
    fn the_field_has_the_keyboard_and_enter_chooses_the_active_entry_once() {
        for scale in [100, 200] {
            let mut s = Stage::new(scale, 3);
            let tree = s.0.accessibility();
            let field = &tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap().1;
            assert_eq!((field.label(), field.description()), (Some("Search nodes"), Some("Resize")));
            s.key(Key::Down);
            assert_eq!(s.2.list.active(), Some(&2));
            s.key(Key::Enter);
            assert_eq!(s.2.chosen, [2]);
            // The reason can be read, and choosing the entry does nothing.
            s.key(Key::Down);
            assert_eq!(s.node("Search nodes").unwrap().description(), Some("Blend, Needs a mask input"));
            s.key(Key::Enter);
            s.click("Blend");
            assert_eq!(s.2.chosen, [2]);
        }
    }

    #[test]
    fn typing_goes_back_to_the_best_match_and_an_empty_result_can_be_cleared() {
        let mut s = Stage::new(100, 3);
        s.key(Key::Down);
        s.type_text("re");
        assert_eq!((s.2.list.query(), s.2.list.active()), ("re", Some(&1)));
        assert!(s.node("1 of 3").is_some());
        s.type_text("zz");
        assert_eq!(s.2.list.active(), None);
        s.key(Key::Enter);
        assert!(s.2.chosen.is_empty());
        s.click("Clear search");
        assert_eq!((s.2.list.query(), s.2.list.active()), ("", Some(&1)));
        let tree = s.0.accessibility();
        let focused = &tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap().1;
        assert_eq!(focused.label(), Some("Search nodes"), "the keyboard goes back to the field");
    }

    #[test]
    fn an_input_method_keeps_its_arrows_and_its_enter() {
        let mut s = Stage::new(100, 3);
        s.0.input.preedit = "さい".into();
        s.0.input.keys.push(Key::Down);
        s.0.frame(&mut s.1, &mut s.2);
        assert_eq!(s.2.list.active(), Some(&1));
        s.0.input.preedit = "さい".into();
        s.0.input.keys.push(Key::Enter);
        s.0.frame(&mut s.1, &mut s.2);
        assert!(s.2.chosen.is_empty());
    }

    #[test]
    fn an_entry_that_disappears_is_not_replaced_by_its_neighbour() {
        let mut s = Stage::new(100, 3);
        s.key(Key::Down);
        s.2.items.remove(1);
        s.frame();
        assert_eq!(s.2.list.active(), None);
        s.key(Key::Enter);
        assert!(s.2.chosen.is_empty());
        s.key(Key::Down);
        assert_eq!(s.2.list.active(), Some(&1));
    }

    #[test]
    fn the_arrows_bring_a_far_entry_into_view_past_a_resting_pointer() {
        let mut s = Stage::new(100, 60);
        s.0.input.pointer = Some((100., 200.));
        s.frame();
        for _ in 0..12 {
            s.key(Key::PageDown);
        }
        assert_eq!(s.2.list.active(), Some(&60));
        let list = s.0.accessibility().nodes;
        let last = list.iter().filter(|(_, n)| n.role() == Role::ListBoxOption).map(|(_, n)| n.bounds().unwrap().y1);
        assert!(last.fold(0., f64::max) <= 321.);
    }

    #[test]
    fn a_click_chooses_and_leaves_the_keyboard_in_the_field() {
        let mut s = Stage::new(100, 3);
        s.click("Crop");
        assert_eq!(s.2.chosen, [2]);
        s.key(Key::Enter);
        assert_eq!(s.2.chosen, [2, 2]);
    }
}
