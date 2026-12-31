//! Synthetic data only. Run with `cargo run --locked --example items`.
use cpui::{App, IconName, Options, Ui};
use segal_cpui::cpui;
use segal_cpui::{ConfirmDialog, FontConfig, SegalTheme, confirm_dialog, item_list::*};

const LABELS: ItemLabels<'static> = ItemLabels {
    open: "一覧を開く",
    selected: "選択中",
    pending: "確認中",
    menu: "操作",
    reorder: "並べ替える",
    moving: "移動中　↑↓で移動、Enterで決定、Escで取消",
};
const COMMANDS: &[ItemCommand<'static, u8>] = &[
    ItemCommand { action: 1, label: "複製", destructive: false },
    ItemCommand { action: 2, label: "削除", destructive: true },
];
const FACTS: &[StatusLine<'static, IconName>] = &[
    StatusLine { icon: IconName::Folder, text: "共有フォルダー" },
    StatusLine { icon: IconName::HardDrive, text: "外付けドライブ" },
    StatusLine { icon: IconName::Cloud, text: "クラウド" },
    StatusLine { icon: IconName::Printer, text: "プリンター" },
];
struct Example {
    list: ItemList<usize>,
    scale: i64,
    items: Vec<(usize, String, bool)>,
    next: usize,
    selected: Option<usize>,
    confirm: Option<(usize, Option<bool>)>,
    compact: bool,
    expanded: bool,
    count: usize,
    stopped: bool,
    #[cfg(test)]
    commands_sent: Vec<(usize, u8)>,
    requests: usize,
    saving: bool,
}
impl Default for Example {
    fn default() -> Self {
        Self {
            list: ItemList::default(),
            scale: 100,
            items: (1..=100)
                .map(|i| {
                    (
                        i,
                        match i {
                            1 | 2 => format!("展示会の配布資料と案内図・第{i}会場"),
                            3 => "会場マップ".into(),
                            4 => "参加者名簿".into(),
                            5 => "当日の進行表".into(),
                            _ => format!("写真集 {i}"),
                        },
                        i % 3 == 1,
                    )
                })
                .collect(),
            next: 101,
            selected: Some(1),
            confirm: None,
            compact: false,
            expanded: false,
            count: 4,
            stopped: false,
            #[cfg(test)]
            commands_sent: vec![],
            requests: 0,
            saving: false,
        }
    }
}
impl Example {
    fn event(&mut self, ui: &mut Ui<'_>, event: ItemEvent<usize, u8>) {
        #[cfg(test)]
        if let ItemEvent::Command { id, action } = event {
            self.commands_sent.push((id, action));
        }
        match event {
            ItemEvent::Open => {
                self.expanded = true;
                self.compact = false;
            }
            ItemEvent::Select(id) => self.selected = Some(id),
            ItemEvent::Toggle { id, on } => {
                self.requests += 1;
                if self.saving {
                    return;
                }
                self.confirm = Some((id, Some(on)));
                ui.open_dialog("confirm");
            }
            ItemEvent::Move { id, to } => {
                let pos = self.items.iter().position(|r| r.0 == id).unwrap();
                let item = self.items.remove(pos);
                self.items.insert(to, item);
            }
            ItemEvent::Command { id, action: 1 } => {
                let pos = self.items.iter().position(|r| r.0 == id).unwrap();
                let name = format!("{} のコピー", self.items[pos].1);
                self.items.insert(pos + 1, (self.next, name, false));
                self.selected = Some(self.next);
                self.next += 1;
            }
            ItemEvent::Command { id, .. } => {
                self.confirm = Some((id, None));
                ui.open_dialog("confirm");
            }
        }
    }
}
impl App for Example {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let t = SegalTheme::default().with_ui_scaling(self.scale);
        let width = ui.window_size().0;
        let compact = self.compact || (width < 680. && !self.expanded);
        let w = if compact { 70. } else { item_sidebar_width(width).max(230.) };
        ui.row().fill().children(|ui| {
            ui.column().w(w).h_fill().p(6.).gap(6.).bg(t.palette.rail).children(|ui| {
                if !compact {
                    ui.text(format!("資料  {}", self.items.len())).font_semibold();
                }
                let rows: Vec<_> = self
                    .items
                    .iter()
                    .map(|(id, name, on)| ItemRow {
                        id: *id,
                        name,
                        detail: match *id {
                            3 => "閲覧専用",
                            5 => "同期先なし",
                            _ if *on => "同期オン",
                            _ => "同期オフ",
                        },
                        toggle_disabled_reason: match *id {
                            3 => Some("読み取り専用のため同期を変更できません"),
                            5 => Some("同期先を選ぶまで同期を開始できません"),
                            _ => None,
                        },
                        commands: match *id {
                            1 => &COMMANDS[..1],
                            3 => &[],
                            _ => COMMANDS,
                        },
                        on: *on,
                        busy: false,
                    })
                    .collect();
                if let Some(e) = self.list.show(ui, &t, &rows, self.selected, compact, LABELS) {
                    self.event(ui, e);
                }
                if compact {
                    ui.column().fill().children(|_| {});
                }
                let stopped = self.stopped;
                let card = StatusCard {
                    title: if stopped { "同期を停止中" } else { "同期先" },
                    lines: if stopped || self.count > 4 { &[] } else { &FACTS[..self.count] },
                    fallback: StatusLine {
                        icon: IconName::Info,
                        text: if stopped {
                            "すべての同期を止めました。設定は残っています。"
                        } else if self.count > 4 {
                            "状態を確認できません"
                        } else {
                            "同期先はありません"
                        },
                    },
                    alert: stopped,
                    action: !stopped,
                    label: if stopped { "同期を再開" } else { "すべて停止" },
                    action_icon: if stopped { IconName::RotateCcw } else { IconName::Stop },
                    destructive: !stopped,
                };
                if let Some(next) = ui.key("footer", |ui| card.show(ui, &t, compact, |p, i, r, c| p.icon(i, r, c))) {
                    self.stopped = next;
                }
            });
            ui.column().fill().p(24.).gap(14.).children(|ui| {
                ui.heading("資料の同期");
                ui.text("操作例です。すべて架空のデータです。");
                if let Some((_, name, _)) = self.items.iter().find(|r| Some(r.0) == self.selected) {
                    ui.text(name).font_semibold();
                }
                if ui.button(if compact { "一覧を開く" } else { "一覧を畳む" }).clicked() {
                    self.compact = !compact;
                    self.expanded = compact;
                }
                ui.text("同期先の表示例");
                ui.row().gap(8.).children(|ui| {
                    for (n, label) in [(0, "なし"), (4, "4件"), (5, "不明")] {
                        if ui.button(label).outline().clicked() {
                            self.count = n;
                            self.stopped = false;
                        }
                    }
                });
                ui.text("行をドラッグするか、行のメニューから並べ替えられます。").w_fill();
                ui.text("Spaceで移動を始め、上下キーで位置を選びます。決定はEnter、取り消しはEscです。").w_fill();
            });
        });
        if let Some((id, on)) = self.confirm {
            let name = &self.items.iter().find(|r| r.0 == id).unwrap().1;
            let yes = confirm_dialog(
                ui,
                &t,
                "confirm",
                ConfirmDialog {
                    title: match on {
                        Some(true) => "同期を始めますか？",
                        Some(false) => "同期を止めますか？",
                        None => "資料を削除しますか？",
                    },
                    description: Some(name),
                    cancel: "キャンセル",
                    confirm: match on {
                        Some(true) => "開始",
                        Some(false) => "停止",
                        None => "削除",
                    },
                    destructive: on.is_none(),
                },
            );
            if !ui.is_dialog_open("confirm") {
                self.confirm = None;
                if let Some(value) = on {
                    if yes {
                        self.items.iter_mut().find(|r| r.0 == id).unwrap().2 = value;
                    }
                    self.list.finish_toggle(id);
                    self.list.focus_switch(id);
                } else if yes {
                    self.items.retain(|r| r.0 != id);
                    if self.selected == Some(id) {
                        self.selected = self.items.first().map(|r| r.0);
                    }
                    if let Some(id) = self.selected {
                        self.list.focus_row(id);
                    }
                }
            }
        }
    }
}
fn main() -> Result<(), cpui::Error> {
    cpui::run(
        Options::new("Segal")
            .size(1000, 620)
            .theme(SegalTheme::default().to_cpui_theme())
            .fonts(FontConfig::default().to_cpui_font_set()),
        Example::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::{
        Context, Key, Offscreen,
        accesskit::{Node, Role, Toggled},
    };
    struct Stage {
        app: Example,
        ctx: Context,
        target: Offscreen,
        now: std::time::Instant,
    }
    impl Stage {
        fn new(width: f32) -> Self {
            let mut ctx = Context::new(SegalTheme::default().to_cpui_theme());
            ctx.set_window_focused(true);
            // The fixtures in docs/item-list are redrawn by CI and must match byte for byte, so
            // they use the font the showcase embeds and never a font of the machine.
            let mut fonts = cpui::FontSet::default();
            fonts.ui = vec![cpui::FontSpec::Bytes(include_bytes!("../assets/showcase-jp.otf"))];
            fonts.mono = fonts.ui.clone();
            let target = Offscreen::with_fonts(width, 620., 1., &fonts).unwrap().with_threads(1).with_hinting(true);
            let mut stage = Self { app: Example::default(), ctx, target, now: std::time::Instant::now() };
            stage.frames();
            stage
        }
        fn frames(&mut self) {
            for _ in 0..4 {
                self.now += std::time::Duration::from_millis(16);
                self.ctx.input.time = Some(self.now);
                let _ = self.ctx.frame(&mut self.target, &mut self.app);
            }
        }
        fn key(&mut self, key: Key) {
            self.ctx.input.keys.push(key);
            self.frames();
        }
        fn node(&self, role: Role, label: &str) -> Node {
            let nodes = self.ctx.accessibility().nodes;
            nodes
                .into_iter()
                .find(|(_, n)| n.role() == role && n.label().is_some_and(|l| l.contains(label)))
                .unwrap_or_else(|| panic!("missing {role:?} {label}"))
                .1
        }
        fn focused(&self) -> String {
            let tree = self.ctx.accessibility();
            tree.nodes
                .into_iter()
                .find(|(id, _)| *id == tree.focus)
                .and_then(|(_, n)| n.label().map(str::to_owned))
                .unwrap_or_default()
        }
        fn click(&mut self, role: Role, label: &str) {
            let r = self.node(role, label).bounds().unwrap();
            self.click_at(((r.x0 + r.x1) as f32 / 2., (r.y0 + r.y1) as f32 / 2.));
        }
        fn open_second_row_menu(&mut self) {
            let bounds = self.node(Role::Button, "2 / 100").bounds().unwrap();
            self.ctx.input.pointer = Some((bounds.x0 as f32 + 15., bounds.y0 as f32 + 12.));
            self.frames();
            self.ctx.input.secondary = true;
            self.frames();
            assert_eq!(menu_labels(self), [LABELS.reorder, "複製", "削除"]);
        }
        fn click_at(&mut self, point: (f32, f32)) {
            self.ctx.input.pointer = Some(point);
            self.frames();
            self.ctx.input.down = true;
            self.ctx.input.pressed = true;
            self.frames();
            self.ctx.input.down = false;
            self.ctx.input.released = true;
            self.frames();
            self.ctx.input.pointer = None;
            self.frames();
        }
        fn shot(&self, name: &str) {
            if let Ok(dir) = std::env::var("SEGAL_SHOTS") {
                let shot = self.target.snapshot();
                let rgba: Vec<_> = shot
                    .pixels
                    .iter()
                    .flat_map(|v| {
                        let [_, r, g, b] = v.to_be_bytes();
                        [r, g, b, 255]
                    })
                    .collect();
                let bitmap = cpui::Bitmap::from_rgba(shot.width, shot.height, rgba).unwrap();
                let image = cpui::ClipboardImage::from_bitmap(&bitmap).unwrap();
                std::fs::write(format!("{dir}/{name}.png"), image.png()).unwrap();
            }
        }
    }
    fn menu_labels(s: &Stage) -> Vec<String> {
        s.ctx
            .accessibility()
            .nodes
            .into_iter()
            .filter(|(_, n)| n.role() == Role::MenuItem)
            .map(|(_, n)| n.label().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn context_actions_follow_the_row_without_changing_selection() {
        for scale in [100, 200] {
            let mut s = Stage::new(1000.);
            s.app.scale = scale;
            s.app.count = 0;
            s.ctx.set_theme(SegalTheme::default().with_ui_scaling(s.app.scale).to_cpui_theme());
            s.app.list.context_actions();
            s.app.list.focus_row(2);
            s.frames();
            s.ctx.input.shift = true;
            s.key(Key::F10);
            s.ctx.input.shift = false;
            assert_eq!(menu_labels(&s), [LABELS.reorder, "複製", "削除"]);
            s.key(Key::Escape);
            assert!(s.focused().contains("2 / 100"));
            s.open_second_row_menu();
            s.shot(if scale == 200 { "context-200" } else { "context" });
            s.key(Key::Down);
            assert_eq!(s.focused(), "複製");
            assert_eq!(s.app.selected, Some(1));
            s.key(Key::Enter);
            assert_eq!(s.app.commands_sent, [(2, 1)]);
            assert!(menu_labels(&s).is_empty());
        }
    }

    #[test]
    fn row_menu_waits_for_release_when_a_press_moves_focus() {
        for label in [COMMANDS[0].label, LABELS.reorder] {
            let mut s = Stage::new(1000.);
            s.app.list.context_actions();
            s.frames();
            s.open_second_row_menu();
            if label == LABELS.reorder {
                s.key(Key::Down);
            }
            let r = s.node(Role::MenuItem, label).bounds().unwrap();
            s.ctx.input.pointer = Some(((r.x0 + r.x1) as f32 / 2., (r.y0 + r.y1) as f32 / 2.));
            s.frames();
            let before = s.focused();
            assert_eq!(before, if label == LABELS.reorder { COMMANDS[0].label } else { LABELS.reorder });
            s.ctx.input.pressed = true;
            s.ctx.input.down = true;
            s.frames();
            assert_ne!(s.focused(), before);
            assert_eq!(menu_labels(&s), [LABELS.reorder, "複製", "削除"]);
            assert!(s.app.commands_sent.is_empty());
            assert!(!s.focused().contains(LABELS.moving));

            s.ctx.input.down = false;
            s.ctx.input.released = true;
            s.frames();
            assert!(menu_labels(&s).is_empty());
            if label == LABELS.reorder {
                assert!(s.focused().contains(LABELS.moving));
                assert!(s.app.commands_sent.is_empty());
            } else {
                assert_eq!(s.app.commands_sent, [(2, 1)]);
            }
        }
    }

    #[test]
    fn an_outside_click_dismisses_the_row_menu_without_choosing() {
        let mut s = Stage::new(1000.);
        s.app.list.context_actions();
        s.frames();
        s.open_second_row_menu();
        s.click_at((970., 590.));
        assert!(menu_labels(&s).is_empty());
        assert!(s.app.commands_sent.is_empty());
        assert_eq!(s.app.selected, Some(1));
    }

    #[test]
    fn menus_follow_item_ids_and_omit_unavailable_commands() {
        let mut s = Stage::new(1000.);
        let first = format!("操作 {}", s.app.items[0].1);
        let second = format!("操作 {}", s.app.items[1].1);
        s.click(Role::Button, &first);
        assert_eq!(menu_labels(&s), [LABELS.reorder, "複製"]);
        s.shot("protected");
        s.key(Key::Escape);
        assert_eq!(s.focused(), first);
        s.click(Role::Button, &second);
        assert_eq!(menu_labels(&s), [LABELS.reorder, "複製", "削除"]);
        let b = s.node(Role::MenuItem, "削除").bounds().unwrap();
        s.key(Key::Escape);
        s.app.items.swap(0, 1);
        s.frames();
        s.click(Role::Button, &first);
        assert_eq!(menu_labels(&s), [LABELS.reorder, "複製"]);
        // Try the old delete target at exactly the same row position.
        s.click_at(((b.x0 + b.x1) as f32 / 2., (b.y0 + b.y1) as f32 / 2.));
        assert!(s.app.commands_sent.is_empty());
        s.key(Key::Escape);
        s.click(Role::Button, &second);
        s.click(Role::MenuItem, "削除");
        assert_eq!(s.app.commands_sent, [(2, 2)]);
        assert_eq!(s.app.confirm, Some((2, None)));
    }

    #[test]
    fn keyboard_menu_skips_missing_actions_and_restores_focus() {
        let mut s = Stage::new(1000.);
        s.app.list.focus_row(3);
        s.frames();
        s.key(Key::Tab);
        assert_eq!(s.focused(), "操作 会場マップ");
        s.key(Key::Enter);
        assert_eq!(menu_labels(&s), [LABELS.reorder]);
        s.frames();
        s.frames();
        s.shot("readonly");
        s.key(Key::Down);
        s.key(Key::Up);
        s.key(Key::Enter);
        assert!(s.focused().contains(LABELS.moving), "{}", s.focused());
        s.key(Key::Down);
        s.key(Key::Enter);
        assert_eq!(s.app.items[3].0, 3);
        assert!(s.app.commands_sent.is_empty());
        s.key(Key::Tab);
        s.key(Key::Enter);
        s.key(Key::Escape);
        assert_eq!(s.focused(), "操作 会場マップ");
    }

    #[test]
    fn disabled_switch_keeps_its_reason_and_row_selection() {
        let mut s = Stage::new(1000.);
        let name = "当日の進行表";
        let reason = "同期先を選ぶまで同期を開始できません";
        let switch = s.node(Role::Switch, name);
        assert!(switch.is_disabled());
        assert_eq!(switch.description(), Some(reason));
        assert_eq!(switch.toggled(), Some(Toggled::False));
        let row = s.node(Role::Button, "5 / 100");
        assert!(row.label().unwrap().contains("同期先なし"));
        assert!(!row.label().unwrap().contains(LABELS.pending));
        assert!(row.description().unwrap().contains(reason));
        let b = row.bounds().unwrap();
        s.ctx.input.pointer = Some((b.x0 as f32 + 32., b.y0 as f32 + 20.));
        for _ in 0..6 {
            s.frames();
        }
        s.shot("disabled");
        s.click(Role::Switch, name);
        assert_eq!(s.app.selected, Some(1));
        s.app.list.focus_switch(5);
        s.frames();
        assert!(s.focused().starts_with("5 / 100"));
        s.key(Key::Enter);
        assert_eq!(s.app.selected, Some(5));
        s.key(Key::Tab);
        assert_eq!(s.focused(), "操作 当日の進行表");
        s.click(Role::Button, "3 / 100");
        assert_eq!(s.app.selected, Some(3));
        assert_eq!(s.app.requests, 0);
        assert_eq!(s.node(Role::Button, "5 / 100").bounds(), row.bounds());
    }

    #[test]
    fn pending_and_unavailable_switches_have_distinct_feedback() {
        let mut s = Stage::new(1000.);
        s.app.saving = true;
        s.app.list.focus_switch(2);
        s.frames();
        s.key(Key::Space);
        let busy = s.node(Role::Button, "2 / 100");
        assert!(busy.label().unwrap().contains(LABELS.pending));
        let locked = s.node(Role::Button, "3 / 100");
        assert!(locked.label().unwrap().contains("閲覧専用"));
        assert!(!locked.label().unwrap().contains(LABELS.pending));
        s.click(Role::Switch, "第2会場");
        s.click(Role::Switch, "会場マップ");
        assert_eq!(s.app.requests, 1);
        s.app.list.finish_toggle(2);
        s.frames();
        assert!(!s.node(Role::Switch, "第2会場").is_disabled());
        assert!(s.node(Role::Switch, "会場マップ").is_disabled());
        assert_eq!(s.node(Role::Button, "2 / 100").bounds(), busy.bounds());
    }

    #[test]
    fn hover_and_scroll_leave_the_footer_in_place() {
        let mut s = Stage::new(1000.);
        s.ctx.input.pointer = Some((54., 52.));
        for _ in 0..6 {
            s.frames();
        }
        s.shot("hint");
        let before = s.node(Role::Button, "すべて停止").bounds();
        let first = s.node(Role::Button, "1 / 100").bounds().unwrap();
        assert_eq!(first.height(), 52.);
        s.ctx.input.scroll = first.height() as f32 * 10.;
        s.frames();
        assert_eq!(s.node(Role::Button, "すべて停止").bounds(), before);
        assert_eq!(s.node(Role::Button, "11 / 100").bounds().unwrap().y0, first.y0);
        assert_eq!(s.app.selected, Some(1));
    }

    #[test]
    fn empty_list_and_unknown_status_keep_a_named_action() {
        assert_eq!([679., 680., 959., 960.].map(item_sidebar_width), [70., 230., 230., 270.]);
        let mut s = Stage::new(640.);
        s.app.count = 5;
        s.app.items.clear();
        s.app.selected = None;
        s.frames();
        s.node(Role::Image, "状態を確認できません");
        s.click(Role::Button, "すべて停止");
        assert!(s.app.stopped);
        s.app.expanded = true;
        s.frames();
        s.node(Role::Button, "同期を再開");
    }

    #[test]
    fn two_presses_during_save_emit_one_request() {
        let mut s = Stage::new(1000.);
        s.app.saving = true;
        let name = s.app.items[1].1.clone();
        let before = s.node(Role::Switch, &name).bounds();
        s.click(Role::Switch, &name);
        assert_eq!(s.node(Role::Switch, &name).toggled(), Some(Toggled::False));
        s.click(Role::Switch, &name);
        assert_eq!(s.app.requests, 1);
        assert_eq!(s.node(Role::Switch, &name).bounds(), before);
        s.app.list.finish_toggle(2);
        s.frames();
        s.click(Role::Switch, &name);
        assert_eq!(s.app.requests, 2);
    }

    #[test]
    fn menu_restores_focus_and_can_start_a_move() {
        let mut s = Stage::new(1000.);
        let label = format!("操作 {}", s.app.items[0].1);
        s.click(Role::Button, &label);
        s.key(Key::Escape);
        assert_eq!(s.focused(), label);
        s.key(Key::Enter);
        s.click(Role::MenuItem, LABELS.reorder);
        assert!(s.focused().contains(LABELS.moving), "{}", s.focused());
        s.key(Key::Escape);
        assert!(!s.focused().contains(LABELS.moving));
    }

    #[test]
    fn drag_releases_or_cancels() {
        for cancel in [true, false] {
            let mut s = Stage::new(1000.);
            let b = s.node(Role::Button, "1 / 100").bounds().unwrap();
            let x = b.x0 as f32 + 15.;
            let y = b.y0 as f32 + 20.;
            s.ctx.input.pointer = Some((x, y));
            s.frames();
            s.ctx.input.pressed = true;
            s.ctx.input.down = true;
            s.frames();
            s.ctx.input.pointer = Some((x, y + 2. * b.height() as f32));
            s.frames();
            assert!(s.node(Role::Button, "1 / 100").label().unwrap().contains(LABELS.moving));
            if cancel {
                s.key(Key::Escape);
            }
            s.ctx.input.released = true;
            s.ctx.input.down = false;
            s.frames();
            assert_eq!(s.app.items[if cancel { 0 } else { 2 }].0, 1);
            assert_eq!(s.app.selected, Some(1));
        }
    }

    #[test]
    fn cancel_and_confirm_keep_selection() {
        let mut s = Stage::new(1000.);
        let name = s.app.items[1].1.clone();
        s.click(Role::Switch, &name);
        assert_eq!(s.app.requests, 1);
        assert_eq!(s.app.selected, Some(1));
        assert!(!s.app.items[1].2);
        assert!(s.app.confirm.is_some());
        s.key(Key::Escape);
        assert_eq!(s.node(Role::Switch, &name).toggled(), Some(Toggled::False));
        assert!(s.app.confirm.is_none());
        assert_eq!(s.focused(), name);
        s.key(Key::Space);
        s.key(Key::Enter);
        assert_eq!(s.app.requests, 2);
        assert!(s.app.items[1].2);
        assert_eq!(s.node(Role::Switch, &name).toggled(), Some(Toggled::True));
    }
    #[test]
    fn key_move_previews_and_cancels() {
        let mut s = Stage::new(1000.);
        s.shot("four");
        let first = s.app.items[0].1.clone();
        s.app.list.focus_row(1);
        s.frames();
        assert!(s.focused().contains(&first));
        s.key(Key::Space);
        s.key(Key::Down);
        s.shot("moving");
        assert!(s.focused().starts_with("2 / 100"), "{}", s.focused());
        assert!(s.focused().contains(LABELS.moving));
        s.key(Key::Escape);
        assert_eq!(s.app.items[0].0, 1);
        assert!(s.focused().starts_with("1 / 100"));
        s.key(Key::Space);
        s.key(Key::Down);
        s.key(Key::Enter);
        assert_eq!(s.app.items[1].0, 1);
    }
    #[test]
    fn reveal_and_restore() {
        let mut s = Stage::new(820.);
        s.app.count = 0;
        s.frames();
        s.shot("empty");
        let first = s.app.items[0].1.clone();
        let row = s.node(Role::Button, "1 / 100");
        assert!(row.label().unwrap().contains(&first));
        assert!(row.label().unwrap().contains(LABELS.selected));
        assert_eq!(row.description().unwrap().lines().next(), Some(first.as_str()));
        s.app.selected = Some(100);
        s.frames();
        let b = s.node(Role::Button, "100 / 100").bounds().unwrap();
        assert!(b.y0 >= 0. && b.y1 <= s.node(Role::Button, "すべて停止").bounds().unwrap().y0);
        assert!(s.ctx.accessibility().nodes.iter().filter(|(_, n)| n.role() == Role::Switch).count() < 50);
        s.app.list.focus_row(100);
        s.frames();
        s.key(Key::Up);
        assert!(s.focused().starts_with("99 / 100"), "{}", s.focused());
        assert_eq!(s.app.selected, Some(100));
        s.app.compact = true;
        s.frames();
        assert_eq!(s.focused(), LABELS.open);
        s.app.compact = false;
        s.frames();
        assert!(s.focused().starts_with("99 / 100"));
        s.key(Key::Enter);
        assert_eq!(s.app.selected, Some(99));
    }
    #[test]
    fn end_and_escape_across_virtual_pages() {
        let mut s = Stage::new(1000.);
        s.app.list.focus_row(1);
        s.frames();
        s.key(Key::Space);
        s.key(Key::End);
        assert!(s.focused().starts_with("100 / 100"), "{}", s.focused());
        s.key(Key::Escape);
        assert!(s.focused().starts_with("1 / 100"), "{}", s.focused());
        assert_eq!(s.app.items[0].0, 1);
    }

    #[test]
    fn keyboard_reaches_action_and_keeps_it_on_resize() {
        let mut s = Stage::new(640.);
        for _ in 0..8 {
            s.key(Key::Tab);
            if s.focused() == "すべて停止" {
                break;
            }
        }
        assert_eq!(s.focused(), "すべて停止");
        s.app.expanded = true;
        s.frames();
        assert_eq!(s.focused(), "すべて停止");
        s.key(Key::Enter);
        assert!(s.app.stopped);
    }

    #[test]
    fn footer_survives_collapse() {
        let mut s = Stage::new(640.);
        s.shot("compact");
        for fact in FACTS {
            let icon = s.node(Role::Image, fact.text);
            assert_eq!(icon.label(), Some(fact.text));
            assert_eq!(icon.description(), Some("同期先"));
        }
        let b = s.node(Role::Button, "すべて停止").bounds().unwrap();
        assert_eq!(b.y1 - b.y0, 44.);
        assert!(b.x1 <= 70. && b.y1 <= 620.);
        s.click(Role::Button, "すべて停止");
        s.node(Role::Button, "同期を再開");
        s.app.expanded = true;
        s.frames();
        s.shot("stopped");
        s.click(Role::Button, "同期を再開");
        assert!(!s.app.stopped);
    }
}
