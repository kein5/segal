<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/docs/brand/logo-horizontal-dark.png">
    <img src="https://raw.githubusercontent.com/kein5/segal/main/docs/brand/logo-horizontal-light.png" width="600" alt="SEGAL">
  </picture>
</h1>

Segal is a design system for CPUI. It gives Rust applications a shared theme for controls, settings layouts and notifications. Settings rows stack when the window narrows.

Segal supports dark mode only. Graphite is the default theme. In version 0.1.0 the default was Dark Studio, which is now called Lilac. Light mode is planned for a later release.

## Getting started

The registry instructions below apply once Segal 0.3.1 is published. Until then, see the [local package check](https://github.com/kein5/segal/blob/main/docs/generic-design-system.md#release-and-first-use).

Create a Rust project with `cargo new segal-demo`. Set the dependencies in its `Cargo.toml` as shown below. Segal uses CPUI types in its public API, so the versions must match.

```toml
[dependencies]
cpui = "=0.4.2"
segal-cpui = "=0.3.1"
```

Replace `src/main.rs` with this example and run `cargo run`. Focus the checkbox and press Space to toggle it.

```rust
use cpui::{App, Options, Ui};
use segal_cpui::{FontConfig, SegalTheme, checkbox};

struct Settings {
    theme: SegalTheme,
    notifications: bool,
}

impl App for Settings {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        checkbox(ui, &self.theme, "Show notifications", &mut self.notifications, false, false);
    }
}

fn main() -> Result<(), cpui::Error> {
    let theme = SegalTheme::default();
    let options = Options::new("Settings")
        .theme(theme.to_cpui_theme())
        .fonts(FontConfig::default().to_cpui_font_set());
    cpui::run(options, Settings { theme, notifications: true })
}
```

The default font configuration uses system fonts and prefers Japanese glyphs. The crate ships no font files.

## Platform coverage

These checks cover Segal 0.3.0 with CPUI 0.4.2. The CI links refer to #250 at `b0d462b`. These checks establish no minimum OS versions.

| Target | What we checked | What remains unverified |
| --- | --- | --- |
| Linux x86-64 | [CI tests](https://github.com/kein5/segal/actions/runs/51813796264/job/160184652608), Offscreen software-rendered showcase and guide fixtures, and a clean build of the README example against the packaged crate. An isolated X11 session (Xvfb, software rendering) was last verified on 0.1.0. | Physical desktop, KWin, live X11/Wayland window display on 0.3.0, and hardware rendering |
| Windows | [CI builds and tests](https://github.com/kein5/segal/actions/runs/51813796264/job/160184652587) | Window display, interaction and IME input |
| Web | The [component catalog](https://kein5.github.io/segal/) [builds for `wasm32-unknown-unknown`](https://github.com/kein5/segal/actions/runs/51813796237/job/160184652182). | Browser compatibility and interaction |
| macOS, iOS and Android | No checks recorded for this version | Build, display and interaction |

See the [build instructions](https://github.com/kein5/segal/blob/main/docs/development.md#component-showcase) to run the catalog locally.

## Color system

<p align="center"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/graphite.svg" width="900" alt="Graphite palette. Brand runs across the top and Neutral across the bottom. Both darken from 50 to 900. White outlines mark the primary color at Brand 500 and the window background at Neutral 700."></p>

This is **Graphite**, the default theme. Its accent color (`#9aa8f0`) sets the hue of the Brand scale, and its base color (`#1f1f22`) does the same for Neutral. The white outlines mark the primary color and the window background.

The other presets are **Lilac**, **Midnight**, **Lagoon**, **Forest** and **Rose**. Lilac is the former Dark Studio with the same colors. Its saved ID is still `dark_plum`, so existing settings keep their look.

<details><summary>Graphite hex values for all ten steps</summary>

| Step | Brand | Neutral |
| --- | --- | --- |
| 50 | `#e9ecf8` | `#fafafa` |
| 100 | `#dadff4` | `#c8c8ca` |
| 200 | `#cad1ef` | `#a5a5a7` |
| 300 | `#b3bde9` | `#808083` |
| 400 | `#9ca8e1` | `#454547` |
| 500 | `#8491d6` | `#373739` |
| 600 | `#7a87cd` | `#2b2b2d` |
| 700 | `#5b66a3` | `#1e1e20` |
| 800 | `#4f5994` | `#161618` |
| 900 | `#363e73` | `#0d0d0f` |

</details>

Follow the top row to see how a primary button responds to the pointer. The button starts at **500**. It gets one step lighter on hover (**400**) and one step darker when pressed (**600**). Components use role names so each state keeps its step when the theme changes.

| Primary button | Normal | Hover | Pressed |
| --- | --- | --- | --- |
| Role | `primary` | `primary_hover` | `primary_active` |
| Brand step | 500 | 400 | 600 |
| Graphite | `#8491d6` | `#9ca8e1` | `#7a87cd` |

| Window | Background | Input fields and menus | Body text |
| --- | --- | --- | --- |
| Role | `canvas` | `surface` | `text` |
| Neutral step | 700 | 600 | 50 |
| Graphite | `#1e1e20` | `#2b2b2d` | `#fafafa` |

Warnings, errors, success messages and speaker labels have dedicated colors. Their meanings stay the same across themes. Warnings use `#d4a162` and errors use `#e4938e`.

## Ten rules for color

### Palette and proportions

1. Derive the Brand scale from a single accent color.
2. Aim for a **60-30-10** split across backgrounds and rails, surfaces and borders, and accents. Keep accents to at most 10% of the screen.
3. Use the ten steps from 50 to 900 on each scale. Avoid adding colors for individual components.
4. Name colors by role. Use `canvas` for the window background and `focus` for keyboard focus.

### Controls and depth

5. Use the accent fill for primary actions. Use red text to distinguish destructive actions such as deletion.
6. Specify how each control looks in its normal, hover, pressed, selected, focused and disabled states.
7. In dark mode, make nearer layers lighter instead of inverting the palette. Rails are darkest, followed by the background, input fields and the selected tab.

### Contrast and meaning

8. Give body text a contrast ratio of at least **4.5:1**. Check text on buttons and status indicators against the actual fill.
9. Pair color with another cue. Add icons to notifications and move the switch knob to show whether the switch is on or off.
10. Tint grays and shadows with the base hue. Use Neutral 900 at 60% opacity for shadows.

## Structure of the CPUI version

SEGAL uses CPUI's built-in buttons, input fields and switches. `SegalTheme::to_cpui_theme` maps SEGAL roles to a CPUI theme. Individual widgets can then adjust colors and dimensions.

| Source | What it controls |
| --- | --- |
| [Tokens](https://github.com/kein5/segal/blob/main/src/tokens.rs) and [themes](https://github.com/kein5/segal/blob/main/src/themes.rs) | Colors, type sizes, spacing, corner radii and motion. Choose one of six presets or supply a base and an accent color. |
| [Fonts](https://github.com/kein5/segal/blob/main/src/fonts.rs) | System font fallback and optional fonts supplied by the application or selected by the user. |
| [Layout](https://github.com/kein5/segal/blob/main/src/components.rs) and [settings surfaces](https://github.com/kein5/segal/blob/main/src/setting_surface.rs) | Settings groups, rows that stack on narrow screens, status displays and restart prompts. |
| [Widgets](https://github.com/kein5/segal/blob/main/src/widgets.rs) | Colors and dimensions for sidebars, dialogs, progress bars and notifications. |
| [Named choice](https://github.com/kein5/segal/blob/main/src/named_choice.rs) and [working field](https://github.com/kein5/segal/blob/main/src/working_field.rs) | A searchable choice field that also matches hidden aliases, and an in-field loading ring and progress bar that keep the field's height fixed. |
| [Compact controls](https://github.com/kein5/segal/blob/main/src/compact_controls.rs) and [compact text](https://github.com/kein5/segal/blob/main/src/compact_text.rs) | A row of icon commands and toggles, a percent slider and the notification bell. Labels that shorten an identifier in the middle and keep the full name for the tooltip and assistive technology. |
| [State mark](https://github.com/kein5/segal/blob/main/src/state_mark.rs) and [step meter](https://github.com/kein5/segal/blob/main/src/step_meter.rs) | Unified state rings that distinguish states by shape and color, and a quiet readout of how many steps of a short sequence are done. |
| [Waterfall](https://github.com/kein5/segal/blob/main/src/waterfall.rs) | A chart of what ran when, with a lane for each task on one axis of time, and the same as a strip for a row of a list. |
| [Conversation](https://github.com/kein5/segal/blob/main/src/conversation.rs) | The search field, the empty result, message bubbles, a history that follows the newest message and rows of actions. |
| [Item list](https://github.com/kein5/segal/blob/main/src/item_list.rs) and [point menu](https://github.com/kein5/segal/blob/main/src/point_menu.rs) | A list of fixed-height rows with state marks, switches, row menus and reordering, a reusable point-anchored menu and the status card pinned below it. See the [guide](https://github.com/kein5/segal/blob/main/docs/item-list/README.md). |
| [Command list](https://github.com/kein5/segal/blob/main/src/command_list.rs) | A search field above grouped actions, for a command menu or a list of things to add. An action that is not available stays in the list with its reason. |
| [Node card](https://github.com/kein5/segal/blob/main/src/node_card.rs) | A graph node with its header, status, ports and the strip that resizes it, painted alone or with a working switch and settings that fold. The application owns the graph and the drag. |
| [Graph canvas](https://github.com/kein5/segal/blob/main/src/graph_canvas.rs) | The ground under node cards: grid, wires, pan and zoom. See the [guide](https://github.com/kein5/segal/blob/main/docs/node-graph/README.md). |
| [Property rows](https://github.com/kein5/segal/blob/main/src/property.rs) | A short name beside a compact field, and a number field with a button on either side. |
| [Workspace](https://github.com/kein5/segal/blob/main/src/workspace.rs) and [tool strips](https://github.com/kein5/segal/blob/main/src/tool_strip.rs) | What surrounds a canvas: floating tool panels, corner tool strips with column-to-row fallback, tool islands, the bar along the bottom and the details panel. |
| [Theme preview](https://github.com/kein5/segal/blob/main/src/theme_preview.rs) | A card that draws a miniature interface from any palette, for choosing a theme. |
| [Window frame](https://github.com/kein5/segal/blob/main/src/title_bar.rs) | The title bar, borders and controls to minimize, maximize or close the window. |
| [Motion](https://github.com/kein5/segal/blob/main/src/motion.rs) | Eight [motion presets](#motion-presets) and the curves they sample. |
| [Declarative syntax](https://github.com/kein5/segal/blob/main/src/declarative.rs) | Compile-time `view!` and `style!` macros lowering tags and token-backed utility classes directly to CPUI and SEGAL calls. See the [specification](https://github.com/kein5/segal/blob/main/docs/declarative-syntax.md). |

## Motion presets

To animate a dialog, ask the theme for its motion specification and sample it at a fraction of one cycle.

```rust
use segal_cpui::{MotionPreset, SegalTheme};

let theme = SegalTheme::default();
let spec = theme.motion.preset(MotionPreset::OpenDialog);
let halfway = spec.sample(0.5);
```

The screen tracks elapsed time, requests frames, draws the sampled values and stops repeating cues. If `spec.duration_ms` is zero, apply the result immediately and skip the division. Put new timings and curves in the preset collection so widgets can share them.

The default **fast** token is **120 ms** and **normal** is **220 ms**. With `with_reduced_motion(true)`, fades use the fast token. Existing CPUI widgets keep their own reduced-motion behavior.

**Showing and hiding content**

| Preset | Intent | Default motion | Reduced motion |
| --- | --- | --- | --- |
| `Enter` | Reveal content in place | 120 ms ease-out · opacity 0 → 1 | Fade in |
| `EnterForeground` | Introduce a new foreground element | 220 ms ease-out · scale 0.90 → 1 and opacity 0 → 1 | Fade in |
| `Exit` | Remove content from view | 120 ms ease-in · opacity 1 → 0 | Fade out |

Keep the layout stable as content fades in. Scale foreground elements around their center. Stop accepting input as soon as dismissal starts.

**Feedback, notifications and dialogs**

| Preset | Intent | Default motion | Reduced motion |
| --- | --- | --- | --- |
| `ConfirmPress` | Acknowledge a press | 120 ms ease-in-out · scale 1 → 0.96 → 1 | Rest immediately |
| `DrawAttention` | Draw attention to a target | 1,100 ms repeating ease-out · scale 1 → 1.5 and opacity 1 → 0 | Hide the ring immediately |
| `ShowNotification` | Bring a notification into view | 220 ms ease-out · horizontal offset −24 → 0 logical px and opacity 0 → 1 | Fade in |
| `OpenDialog` | Establish a dialog above its owner | 220 ms ease-out · scale 0.96 → 1 and opacity 0 → 1 | Fade in |
| `AnnounceArrival` | Announce a new arrival | 440 ms damped spring · scale from 0.90 past 1, then settle at 1 | Fade in |

Keep the hit area fixed during a press. Draw the repeating cue on a separate ring and stop it when the user acknowledges it.

Allow space on the left for notifications. Keep the backdrop still when a dialog opens. Save the spring's overshoot for occasional arrivals.

<details><summary>Curve and timing details</summary>

Ease-in and ease-out are cubic. Ease-in-out uses smoothstep on each half of the press. The spring starts at zero velocity with unit mass, stiffness 225 and damping 12 in normalized time. One spring cycle takes twice the normal duration. One ring cycle takes five times the normal duration.

</details>

## Tests

Run the color, rendering and component behavior tests with the CPUI version pinned in [Cargo.toml](https://github.com/kein5/segal/blob/main/Cargo.toml).

```sh
cargo test --locked
```

The [theme reference data](https://github.com/kein5/segal/blob/main/tests/data/theme_tokens.txt) preserves the output of
[ASTAROT's former TypeScript theme tests](https://github.com/kein5/astarot/blob/22f61071b6f9790d00f891a16d5ec6ce80686a7b/src-ui/logics/theme/themes.test.ts).
Run `cargo test --locked theme_reference` to compare the Rust presets, tokens and custom colors
with this snapshot. If a change affects the results, review the differences before updating the
reference data. Source references to `DESIGN.md` are relative to ASTAROT.

## Documentation in ASTAROT

[Theme and color rules](https://github.com/kein5/astarot/blob/main/docs/design/components/segal-theme.md) · [Component list and implementation status](https://github.com/kein5/astarot/blob/main/docs/design/components/segal-inventory.md)

## License

Segal code uses the [MIT License](https://github.com/kein5/segal/blob/main/LICENSE). The web catalog embeds a subset of [Noto Sans CJK JP Regular 2.004](https://github.com/notofonts/noto-cjk/releases/tag/Sans2.004) under the [SIL Open Font License 1.1](https://github.com/kein5/segal/blob/main/showcase/OFL.txt).
