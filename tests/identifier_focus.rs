use cpui::{App, Context, Font, Offscreen, Ui};
use segal_cpui::cpui;
use segal_cpui::{SegalTheme, compact_text::identifier_label_with_focus};

#[test]
fn tab_stops_follow_the_current_frame_when_a_name_changes() {
    #[derive(Default)]
    struct Label {
        text: &'static str,
        tab_stop: bool,
    }

    impl App for Label {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let color = ui.theme().foreground;
            let (response, tab_stop) = identifier_label_with_focus(ui, "name", self.text, Font::mono(14.), color);
            self.tab_stop = tab_stop;
            assert!(!response.focused() || tab_stop);
        }
    }

    let mut label = Label::default();
    let mut ctx = Context::new(SegalTheme::lilac().to_cpui_theme());
    let mut target = Offscreen::new(180., 80., 1.).unwrap();
    for (name, expected) in
        [("short", false), ("a name that cannot fit in the available width", true), ("short", false)]
    {
        label.text = name;
        ctx.frame(&mut target, &mut label);
        ctx.frame(&mut target, &mut label);
        assert_eq!(label.tab_stop, expected, "{name}");
    }
}
