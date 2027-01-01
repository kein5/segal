//! The same screens drive the gallery canvases and interactive examples.
use cpui::{App, Context, FontWeight, IconName, Offscreen, TableColumn, Ui, accesskit::Role};
use segal_cpui::cpui;
use segal_cpui::{setting_surface::setting_group, *};

mod dashboard;
mod profiles;
mod settings;
mod setup;
mod shell;

const LOGICAL_W: f32 = 960.;
const LOGICAL_H: f32 = 600.;

trait Screen {
    fn draw(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme);
}

pub(super) struct Template {
    theme: SegalTheme,
    screen: Box<dyn Screen>,
}

impl Template {
    pub(super) fn new(id: &str, theme: SegalTheme) -> Option<Self> {
        let screen: Box<dyn Screen> = match id {
            "shell" => Box::new(shell::AppShell::new()),
            "settings" => Box::new(settings::Settings::new()),
            "setup" | "review" => Box::new(setup::SetupDialog::new(if id == "setup" { 1 } else { 2 })),
            "profiles" | "rules" => Box::new(profiles::ListDetail::new(id == "rules")),
            "dashboard" | "filter" => Box::new(dashboard::Dashboard::new()),
            _ => return None,
        };
        Some(Self { theme, screen })
    }
}

impl App for Template {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        #[cfg(target_arch = "wasm32")]
        let _ = super::web::apply_config(ui, &mut self.theme);
        self.screen.draw(ui, &self.theme);
    }
}

fn app_root(ui: &mut Ui<'_>, theme: &SegalTheme, body: impl FnOnce(&mut Ui<'_>)) {
    ui.column().fill().bg(theme.palette.canvas).children(body);
}

fn click(ctx: &mut Context, target: &mut Offscreen, app: &mut impl App, role: Role, label: &str) {
    let tree = ctx.accessibility();
    let bounds = tree
        .nodes
        .iter()
        .find(|(_, node)| node.role() == role && node.label() == Some(label))
        .and_then(|(_, node)| node.bounds())
        .unwrap_or_else(|| panic!("{role:?} `{label}` not found in accessibility tree"));
    let center = ((bounds.x0 + bounds.x1) as f32 / 2.0, (bounds.y0 + bounds.y1) as f32 / 2.0);
    ctx.input.pointer = Some(center);
    ctx.frame(target, app);
    ctx.input.down = true;
    ctx.input.pressed = true;
    ctx.frame(target, app);
    ctx.input.down = false;
    ctx.input.pressed = false;
    ctx.input.released = true;
    ctx.frame(target, app);
    ctx.input.released = false;
    ctx.input.pointer = None;
    for _ in 0..3 {
        ctx.frame(target, app);
    }
}

// Only gallery thumbnails start with the menu or filter open. Drive the actual
// trigger after layout, so its position can vary with the theme and font.
fn stage(id: &str, theme: SegalTheme) -> Option<(Context, Offscreen, Template)> {
    let theme = theme.with_reduced_motion(true);
    let mut app = Template::new(id, theme)?;
    let mut ctx = Context::new(theme.to_cpui_theme());
    ctx.set_window_focused(true);
    let mut target =
        Offscreen::with_fonts(LOGICAL_W, LOGICAL_H, 1., &super::fonts()).ok()?.with_threads(1).with_hinting(true);
    for _ in 0..4 {
        ctx.frame(&mut target, &mut app);
    }
    match id {
        "shell" => click(&mut ctx, &mut target, &mut app, Role::Button, "Actions"),
        "filter" => click(&mut ctx, &mut target, &mut app, Role::Button, "Filter"),
        _ => {}
    }
    Some((ctx, target, app))
}

pub(super) fn snapshot(id: &str, theme: SegalTheme) -> Option<Vec<u32>> {
    let (_, target, _) = stage(id, theme)?;
    Some(target.snapshot().pixels.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(ctx: &Context, text: &str) -> bool {
        ctx.accessibility().nodes.iter().any(|(_, n)| n.label() == Some(text) || n.value() == Some(text))
    }

    #[test]
    fn settings_divider_fills_the_pane_at_each_display_scale() {
        let theme = SegalTheme::default();
        let c = theme.palette.border;
        let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8);
        let border = u32::from_be_bytes([255, r, g, b]);
        for scale in [1., 2.] {
            let mut app = Template::new("settings", theme).unwrap();
            let mut ctx = Context::new(theme.to_cpui_theme());
            let mut target =
                Offscreen::with_fonts(LOGICAL_W, LOGICAL_H, scale, &super::super::fonts()).unwrap().with_threads(1);
            ctx.frame(&mut target, &mut app);
            let shot = target.snapshot();
            let x = (sidebar_width(&theme) * scale) as usize;
            for row in shot.pixels.chunks_exact(shot.width as usize) {
                assert!(row[x..x + scale as usize].iter().all(|&px| px == border), "scale {scale}");
            }
        }
    }

    #[test]
    fn gallery_shows_the_table_and_both_overlay_states() {
        for (id, labels) in [
            ("shell", &["Auto-save snapshots", "Capture", "Transcribe", "Sync"][..]),
            ("settings", &["Appearance"]),
            ("setup", &["Workspace name"]),
            ("review", &["Workspace folder"]),
            ("profiles", &["Sync settings"]),
            ("rules", &["Sync rules"]),
            ("dashboard", &["Memory"]),
            ("filter", &["Display options"]),
        ] {
            let (ctx, _, _) = stage(id, SegalTheme::default()).unwrap();
            for text in labels {
                assert!(has(&ctx, text), "{id} missing {text}");
            }
            if id == "profiles" {
                assert!(!has(&ctx, "Sync rules"));
            }
            if id == "dashboard" {
                assert!(!has(&ctx, "Display options"));
            }
        }
        assert_eq!(snapshot("shell", SegalTheme::default()).unwrap().len(), 960 * 600);
    }

    #[test]
    fn setup_and_profile_controls_change_the_visible_screen() {
        let (mut ctx, mut target, mut app) = stage("setup", SegalTheme::default()).unwrap();
        click(&mut ctx, &mut target, &mut app, Role::Button, "Next");
        assert!(has(&ctx, "Workspace folder"));
        click(&mut ctx, &mut target, &mut app, Role::Button, "Back");
        assert!(has(&ctx, "Workspace name"));

        let (mut ctx, mut target, mut app) = stage("profiles", SegalTheme::default()).unwrap();
        click(&mut ctx, &mut target, &mut app, Role::Tab, "Activity");
        assert!(has(&ctx, "No activity yet"));
        assert!(!has(&ctx, "Sync settings"));
        click(&mut ctx, &mut target, &mut app, Role::Button, "Rules…");
        assert!(has(&ctx, "Sync rules"));
    }
    #[test]
    fn cards_keep_their_headings_in_both_themes() {
        for preset in ["graphite", "paper"] {
            let theme = SegalTheme::for_setting(preset, "#123456", "#abcdef");
            for (id, titles) in [
                ("review", &["Readiness"][..]),
                ("dashboard", &["Memory", "Compute", "Pipeline", "Pipeline timing", "Workers"][..]),
            ] {
                let (ctx, _, _) = stage(id, theme).unwrap();
                let tree = ctx.accessibility();
                for title in titles {
                    assert!(
                        tree.nodes.iter().any(|(_, n)| n.role() == Role::Heading && n.label() == Some(*title)),
                        "{preset} {title}"
                    );
                }
            }
        }
    }

    #[test]
    fn page_actions_wrap_and_keep_tab_order() {
        struct Header(SegalTheme);
        impl App for Header {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                page_header(
                    ui,
                    &self.0,
                    "Profile settings",
                    None,
                    |_| {},
                    |ui| {
                        ui.button("Edit");
                        ui.button("Save");
                    },
                );
            }
        }
        for id in ["graphite", "paper"] {
            let theme = SegalTheme::for_setting(id, "#123456", "#abcdef");
            for width in [240., 720.] {
                let mut app = Header(theme);
                let mut ctx = Context::new(theme.to_cpui_theme());
                ctx.set_window_focused(true);
                let mut target =
                    Offscreen::with_fonts(width, 160., 1., &super::super::fonts()).unwrap().with_threads(1);
                ctx.frame(&mut target, &mut app);
                let tree = ctx.accessibility();
                let bounds =
                    |name| tree.nodes.iter().find(|(_, n)| n.label() == Some(name)).unwrap().1.bounds().unwrap();
                let title = bounds("Profile settings");
                let edit = bounds("Edit");
                assert_eq!(edit.y0 >= title.y1, width < 300.);
                assert!(bounds("Save").x1 <= width as f64);
                for label in ["Edit", "Save"] {
                    ctx.input.keys.push(cpui::Key::Tab);
                    ctx.frame(&mut target, &mut app);
                    let tree = ctx.accessibility();
                    assert!(tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.label() == Some(label)));
                }
            }
        }
    }
}
