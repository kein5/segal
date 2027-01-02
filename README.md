<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/docs/brand/logo-horizontal-dark.png">
    <img src="https://raw.githubusercontent.com/kein5/segal/main/docs/brand/logo-horizontal-light.png" width="600" alt="SEGAL">
  </picture>
</h1>

A shadcn/ui-inspired design system for native Rust desktop apps: components, themes, and tokens. No WebView. No GPU required.

Segal is a Rust library of themes, widgets and layouts for CPUI. Its settings rows stack when the window narrows.

Browse [74 component examples] or compare animations in the [motion playground].
In 61 examples you can switch between `view!` and function calls.
The default `cpui-05` feature enables ten examples that CPUI 0.4 lacks. These cover prompt and speech input,
microphone selection, copying text, star ratings, statistics, timelines, labeled separators, progress rings and confirmation popups.

[74 component examples]: https://kein5.github.io/segal/#components
[motion playground]: https://kein5.github.io/segal/#motion

## Getting started

Create a project with `cargo new segal-demo`. For Segal 0.7.2, use the following dependencies in `segal-demo/Cargo.toml`.

```toml
[dependencies]
cpui = "=0.5.0"
segal-cpui = "=0.7.2"
```

To use this checkout, clone the repository next to `segal-demo` and replace the Segal dependency with this line.

```toml
segal-cpui = { path = "../segal" }
```

Segal 0.7.2 also supports CPUI 0.4.1 through 0.4.3. To use any of these versions, disable default features and enable `cpui-04`. Replace `=0.4.2` below with the exact version your app uses.

```toml
[dependencies]
cpui = "=0.4.2"
segal-cpui = { version = "=0.7.2", default-features = false, features = ["cpui-04"] }
```

Choose one CPUI feature across the dependency graph. Cargo combines features, so any dependency that keeps the default `cpui-05` will conflict with `cpui-04`. Segal exposes CPUI types such as `Ui` and `Theme` in its public API. You can import `segal_cpui::cpui` instead of declaring CPUI separately. Both `view!` and `style!` use that same crate.

Replace `src/main.rs` and run `cargo run` from `segal-demo`. Focus the checkbox and press Space to toggle it.

```rust
use cpui::{App, Options, Ui};
use segal_cpui::{FontConfig, SegalTheme};

struct Settings {
    theme: SegalTheme,
    notifications: bool,
}

impl App for Settings {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        segal_cpui::checkbox(ui, &self.theme, "Show notifications", &mut self.notifications, false, false);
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

## Two ways to style the checkbox

Both examples replace the body of `Settings::ui` above. They put the same checkbox on a padded surface.

### Nest controls with `view!`

`view!` turns nested tags into CPUI and Segal calls at compile time. Use braces for Rust expressions.

```rust
use segal_cpui::view;

let theme = &self.theme;
view!(ui, theme, {
    <col class="p-sm bg-surface">
        <checkbox label="Show notifications" value={&mut self.notifications} />
    </col>
});
```

### Build a container style with `style!`

`style!` returns a `cpui::Style` for use with `ui.container`. You can keep calling widget functions inside the container.

```rust
use segal_cpui::{checkbox, style};

let theme = &self.theme;
let panel = style!(theme, "p-sm bg-surface");
ui.container(panel).children(|ui| {
    checkbox(ui, theme, "Show notifications", &mut self.notifications, false, false);
});
```

Both macros check class names at compile time. `p-sm` uses `theme.spacing.small` and `bg-surface` uses `theme.palette.surface`.

Prefer roles such as `bg-surface`. A fixed step such as `bg-neutral-600` triggers a warning because it stays at 600 in light mode.

See the [showcase API reference](https://kein5.github.io/segal/#api) for both macros and more examples.

## Platform coverage

These are the checks in the [test workflow] and the [Pages workflow].

[test workflow]: https://github.com/kein5/segal/blob/main/.github/workflows/test.yml
[Pages workflow]: https://github.com/kein5/segal/blob/main/.github/workflows/pages.yml

| Target | CI checks | Outside these checks |
| --- | --- | --- |
| Linux (Ubuntu) | Rust tests, showcase data generation and guide screenshot comparisons | Live X11 and Wayland windows, hardware rendering |
| Windows | Rust builds and tests | Window display, interaction and IME input |
| macOS (arm64) | Rust builds and tests | Intel Macs, window display, interaction and IME input |
| Web | Showcase build for `wasm32-unknown-unknown` | Browser compatibility and interaction |
| iOS and Android | None in these workflows | Build, display and interaction |

See the [build instructions] to run the catalog locally.

[build instructions]: https://github.com/kein5/segal/blob/main/docs/development.md#component-showcase

## Themes

Choose from twelve presets or supply your own base and accent colors. Graphite is the default.

<p>
<!-- readme-figure:themes -->
<picture><source media="(min-width: 481px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/themes-narrow-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/themes-narrow-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 480px), (min-width: 668px) and (max-width: 767px), (min-width: 932px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/themes-compact-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/themes-compact-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 667px), (min-width: 768px) and (max-width: 931px), (min-width: 1266px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/themes-mid-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/themes-mid-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 1265px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/themes-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/themes-light.svg" align="absbottom" alt="Twelve Segal theme presets shown as miniature interfaces: six dark presets (Graphite as default, Amber, Nocturnal, Forest, Indigo, Burgundy) and six light presets (Tabloid, Papyrus, Diurnal, Celeste, Sakura, Wisteria)."></picture>
<!-- /readme-figure -->
</p>

| Mode | Presets |
| --- | --- |
| Dark | Graphite, Amber, Nocturnal, Forest, Indigo, Burgundy |
| Light | Tabloid, Papyrus, Diurnal, Celeste, Sakura, Wisteria |

| Light preset | Background and accents |
| --- | --- |
| Tabloid | White with muted green surfaces and accents |
| Papyrus | Yellowed paper with brown accents |
| Diurnal | Cool white with indigo accents |
| Celeste | Pale sky blue with blue accents |
| Sakura | Cherry blossom pink with deeper pink buttons for white labels |
| Wisteria | Pale lavender with violet accents |

Use `ALL_PRESETS` for theme pickers. `PRESETS` keeps its nine-entry length. Save IDs because the order can change.

Indigo replaces Lilac, Burgundy replaces Lagoon and Amber replaces Rose.
The `SegalTheme::lilac()` and `SegalPalette::lilac()` constructors keep the original purple palette.
Diurnal keeps Paper’s colors and saved ID (`paper`). For new settings, use the IDs from `ALL_PRESETS`.
Before upgrading to 0.7.0, change saved settings and showcase links from `lilac` to `indigo`,
`lagoon` to `burgundy`, `midnight` to `nocturnal` and `rose` to `amber`.
[These four IDs](https://github.com/kein5/segal/issues/328) now fall back to Graphite.
`dark_plum`, `airmail` and `petal` still select Indigo, Celeste and Sakura.

### Optional Liquid Glass theme effect

Glass is off by default. Call `theme.with_glass(true)` before building the CPUI theme to apply it to controls, cards, bars and dialogs. The [segmented control](https://kein5.github.io/segal/?glass=on#components/segmented) shows how the background comes through the selected pill. CPUI supports transparency, gradients and shadows. It cannot blur or refract the background.

Use `theme.panel_background(style)` to add a gradient without changing the layout. For a rounded panel with a highlight and soft shadow, use `theme.control_group(ui, style, body)`.

Use the **Liquid Glass** switch beside the theme picker to compare the [dashboard with glass](https://kein5.github.io/segal/?glass=on#templates/dashboard) and the standard panels. The switch updates `glass=on` in the URL so you can share the view.

## Color system

<p>
<!-- readme-figure:color-system -->
<picture><source media="(min-width: 481px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-system-narrow-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-system-narrow-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 480px), (min-width: 668px) and (max-width: 767px), (min-width: 932px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-system-compact-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-system-compact-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 667px), (min-width: 768px) and (max-width: 931px), (min-width: 1266px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-system-mid-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-system-mid-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 1265px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-system-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-system-light.svg" align="absbottom" alt="Graphite palette. Brand runs from 50 (#e9ecf8) to 900 (#363e73) and Neutral runs from 50 (#fafafa) to 900 (#0d0d0d). White outlines mark the primary color at Brand 500 (#8491d6) and the window background at Neutral 700 (#1e1e1e)."></picture>
<!-- /readme-figure -->
</p>

Graphite uses greys for backgrounds, text and ordinary controls. The Neutral scale starts from `#202020`. The Brand scale starts from `#9aa8f0` and highlights primary actions, selections and keyboard focus. White outlines mark the primary color and window background.

<details><summary>Graphite hex values for all ten steps</summary>

| Step | Brand | Neutral |
| --- | --- | --- |
| 50 | `#e9ecf8` | `#fafafa` |
| 100 | `#dadff4` | `#c9c9c9` |
| 200 | `#cad1ef` | `#a5a5a5` |
| 300 | `#b3bde9` | `#808080` |
| 400 | `#9ca8e1` | `#454545` |
| 500 | `#8491d6` | `#373737` |
| 600 | `#7a87cd` | `#2b2b2b` |
| 700 | `#5b66a3` | `#1e1e1e` |
| 800 | `#4f5994` | `#161616` |
| 900 | `#363e73` | `#0d0d0d` |

</details>

### Graphite color roles

The primary button starts at Brand 500, lightens to 400 on hover and darkens to 600 when pressed.

| Primary button | Normal | Hover | Pressed |
| --- | --- | --- | --- |
| Role | `primary` | `primary_hover` | `primary_active` |
| Brand step | 500 | 400 | 600 |
| Graphite | `#8491d6` | `#9ca8e1` | `#7a87cd` |

| Window | Background | Input fields and menus | Body text |
| --- | --- | --- | --- |
| Role | `canvas` | `surface` | `text` |
| Neutral step | 700 | 600 | 50 |
| Graphite | `#1e1e1e` | `#2b2b2b` | `#fafafa` |

Status colors stay separate from the primary action. Graphite uses cyan (`#76d4ff`) for information, green (`#5fcf8c`) for success, amber (`#d4a162`) for warnings and red (`#e4938e`) for errors. Forest and Tabloid use blue tones for active states so they stand apart from green actions. Amber uses a yellow warning and Papyrus uses burnt orange. Pair each state with a label or an icon so readers can identify it without relying on color.

## Ten rules for color

<p>
<!-- readme-figure:color-layers -->
<picture><source media="(min-width: 481px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-layers-narrow-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-layers-narrow-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 480px), (min-width: 668px) and (max-width: 767px), (min-width: 932px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-layers-compact-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-layers-compact-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 667px), (min-width: 768px) and (max-width: 931px), (min-width: 1266px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-layers-mid-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-layers-mid-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 1265px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-layers-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/color-layers-light.svg" align="absbottom" alt="Segal color proportions and dark-mode depth. A 60-30-10 split across backgrounds and rails (60%), surfaces and borders (30%) and accents (at most 10%). Four Graphite dark-mode layers that lighten as depth rises: rail (#161616), canvas (#1e1e1e), surface (#2b2b2b) and selected (#363e73)."></picture>
<!-- /readme-figure -->
</p>

### Palette and proportions

1. Derive the Brand scale from a single accent color.

2. Aim for a **60-30-10** split across backgrounds and rails, surfaces and borders, and accents. Keep accents to at most 10% of the screen.

3. Use the ten steps from 50 to 900 on each scale. Avoid adding colors for individual components.

4. Name colors by role. Use `canvas` for the window background and `focus` for keyboard focus.

### Controls and depth

5. Use the accent fill for primary actions. Use explicit labels for destructive actions such as deletion. The `state_failed` role adds red text.

6. Specify how each control looks in its normal, hover, pressed, selected, focused and disabled states.

7. In dark mode, make each layer lighter as you move from rails to the background, input fields and the selected tab.

### Contrast and meaning

8. Give body text a contrast ratio of at least **4.5:1**. Check text on buttons and status indicators against the actual fill.

9. Pair color with another cue. Add icons to notifications and move the switch knob to show whether the switch is on or off.

10. Tint grays and shadows with the base hue. Use Neutral 900 at 60% opacity for shadows.

## Source guide

`SegalTheme::to_cpui_theme` maps Segal colors and dimensions to CPUI controls.

| Source | What it controls |
| --- | --- |
| [Tokens](https://github.com/kein5/segal/blob/main/src/tokens.rs) and [themes](https://github.com/kein5/segal/blob/main/src/themes.rs) | Colors, type sizes, spacing, corner radii and motion. Choose one of twelve presets (six dark and six light) or supply a base and an accent color. |
| [Fonts](https://github.com/kein5/segal/blob/main/src/fonts.rs) | System font fallback and optional fonts supplied by the application or selected by the user. |
| [Layout](https://github.com/kein5/segal/blob/main/src/components.rs) and [settings surfaces](https://github.com/kein5/segal/blob/main/src/setting_surface.rs) | Settings groups, rows that stack on narrow screens, status displays and restart prompts. |
| [Widgets](https://github.com/kein5/segal/blob/main/src/widgets.rs) | Colors and dimensions for sidebars, dialogs, progress bars and notifications. |

### Fields and controls

| Source | What it controls |
| --- | --- |
| [Named choice](https://github.com/kein5/segal/blob/main/src/named_choice.rs) and [working field](https://github.com/kein5/segal/blob/main/src/working_field.rs) | A searchable choice field that also matches hidden aliases, and an in-field loading ring and progress bar that keep the field's height fixed. |
| [Compact controls](https://github.com/kein5/segal/blob/main/src/compact_controls.rs) and [compact text](https://github.com/kein5/segal/blob/main/src/compact_text.rs) | A row of icon commands and toggles, a percent slider and the notification bell. Labels that shorten an identifier in the middle and keep the full name for the tooltip and assistive technology. |
| [State mark](https://github.com/kein5/segal/blob/main/src/state_mark.rs) and [step meter](https://github.com/kein5/segal/blob/main/src/step_meter.rs) | Rings that distinguish states by shape and color, and a count of completed steps. |
| [Waterfall](https://github.com/kein5/segal/blob/main/src/waterfall.rs) | A timeline with one lane per task and a compact version for list rows. |

### Lists and conversations

| Source | What it controls |
| --- | --- |
| [Conversation](https://github.com/kein5/segal/blob/main/src/conversation.rs) | The search field, the empty result, message bubbles, a history that follows the newest message and rows of actions. |
| [Item list](https://github.com/kein5/segal/blob/main/src/item_list.rs) and [point menu](https://github.com/kein5/segal/blob/main/src/point_menu.rs) | A list of fixed-height rows with state marks, switches, row menus and reordering, a reusable point-anchored menu and the status card pinned below it. See the [guide](https://github.com/kein5/segal/blob/main/docs/item-list/README.md). |
| [Command list](https://github.com/kein5/segal/blob/main/src/command_list.rs) | A search field above grouped actions, for a command menu or a list of things to add. An action that is not available stays in the list with its reason. |

### Graphs and workspaces

| Source | What it controls |
| --- | --- |
| [Node card](https://github.com/kein5/segal/blob/main/src/node_card.rs) | A graph node with its header, status, ports and the strip that resizes it, painted alone or with a working switch and settings that fold. The application owns the graph and the drag. |
| [Graph canvas](https://github.com/kein5/segal/blob/main/src/graph_canvas.rs) | Grid, wires, panning and zooming under node cards. See the [guide](https://github.com/kein5/segal/blob/main/docs/node-graph/README.md). |
| [Property rows](https://github.com/kein5/segal/blob/main/src/property.rs) | A short name beside a compact field, and a number field with a button on either side. |
| [Workspace](https://github.com/kein5/segal/blob/main/src/workspace.rs) and [tool strips](https://github.com/kein5/segal/blob/main/src/tool_strip.rs) | Floating panels, corner tool strips that switch from columns to rows, tool islands, the bottom bar and the details panel. |

### Previews, windows and macros

| Source | What it controls |
| --- | --- |
| [Theme preview](https://github.com/kein5/segal/blob/main/src/theme_preview.rs) | A card that draws a miniature interface from any palette, for choosing a theme. |
| [Window frame](https://github.com/kein5/segal/blob/main/src/title_bar.rs) | The title bar, borders and controls to minimize, maximize or close the window. |
| [Motion](https://github.com/kein5/segal/blob/main/src/motion.rs) | Eight [motion presets](#motion-presets) and the curves they sample. |
| [Declarative syntax](https://github.com/kein5/segal/blob/main/src/declarative.rs) | The `view!` and `style!` macros. See the [specification](https://github.com/kein5/segal/blob/main/docs/declarative-syntax.md). |

## Motion presets

The [motion playground] has 17 cards. Compare the eight presets below with five curves
(`EaseIn`, `EaseOut`, `EaseOutQuint`, `EaseInOut` and `ArrivalSpring`) and four examples
(tabs, alert entry, alert exit and a spinner).

<p>
<!-- readme-figure:motion-curves -->
<picture><source media="(min-width: 481px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/motion-curves-narrow-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/motion-curves-narrow-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 480px), (min-width: 668px) and (max-width: 767px), (min-width: 932px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/motion-curves-compact-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/motion-curves-compact-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 667px), (min-width: 768px) and (max-width: 931px), (min-width: 1266px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/motion-curves-mid-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/motion-curves-mid-light.svg" width="100%" align="absbottom" alt=""></picture><picture><source media="(max-width: 1265px)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/hide.svg" width="0" height="0"><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/motion-curves-dark.svg"><img src="https://raw.githubusercontent.com/kein5/segal/main/assets/readme/motion-curves-light.svg" align="absbottom" alt="Five Segal motion curves plotted from 0 to 1: EaseIn (Exit, 120 ms), EaseOut (Enter and OpenDialog), EaseOutQuint (Selection, 200 ms without overshoot), EaseInOut (ConfirmPress, 120 ms) and ArrivalSpring (AnnounceArrival, 400 ms with damped overshoot settling at 1). Default timing tokens: fast 120 ms, normal 200 ms, spring 400 ms and ring 1,000 ms."></picture>
<!-- /readme-figure -->
</p>

Selection highlights use `EaseOutQuint` over the normal duration (200 ms by default).
The highlight stops at the destination without overshooting. Reduced motion moves it there immediately.

The [spinner example](https://kein5.github.io/segal/#components/spinner) shows all five patterns.
`spinner` uses `SpinnerPattern::Spokes`. Pass `Orbit`, `Dots`, `Bars` or `Ring` from the same enum
as the last argument to `spinner_with_pattern`. Reduced motion holds the first frame.

To animate a dialog, ask the theme for its motion specification and sample it at a fraction of one cycle.

```rust
use segal_cpui::{MotionPreset, SegalTheme};

let theme = SegalTheme::default();
let spec = theme.motion.preset(MotionPreset::OpenDialog);
let halfway = spec.sample(0.5);
println!("{halfway:?}");
```

Track elapsed time, request frames, draw each sample and stop repeating cues when appropriate.

If `spec.duration_ms` is zero, apply the result immediately and skip the division.

Put new timings and curves in the preset collection so widgets can share them.

The default `fast` token is 120 ms and `normal` is 200 ms.

With `with_reduced_motion(true)`, fades use the fast token. Existing CPUI widgets keep their own reduced-motion behavior.

**Showing and hiding content**

| Preset | Intent | Default motion | Reduced motion |
| --- | --- | --- | --- |
| `Enter` | Reveal content in place | 120 ms ease-out · opacity 0 → 1 | Fade in |
| `EnterForeground` | Introduce a new foreground element | 200 ms ease-out · scale 0.90 → 1 and opacity 0 → 1 | Fade in |
| `Exit` | Remove content from view | 120 ms ease-in · opacity 1 → 0 | Fade out |

Keep the layout stable as content fades in. Scale foreground elements around their center. Stop accepting input as soon as dismissal starts.

**Feedback, notifications and dialogs**

| Preset | Intent | Default motion | Reduced motion |
| --- | --- | --- | --- |
| `ConfirmPress` | Acknowledge a press | 120 ms ease-in-out · scale 1 → 0.96 → 1 | Rest immediately |
| `DrawAttention` | Draw attention to a target | 1,000 ms repeating ease-out · scale 1 → 1.5 and opacity 1 → 0 | Hide the ring immediately |
| `ShowNotification` | Bring a notification into view | 200 ms ease-out · horizontal offset −24 → 0 logical px and opacity 0 → 1 | Fade in |
| `OpenDialog` | Establish a dialog above its owner | 200 ms ease-out · scale 0.96 → 1 and opacity 0 → 1 | Fade in |
| `AnnounceArrival` | Announce a new arrival | 400 ms damped spring · scale from 0.90 past 1, then settle at 1 | Fade in |

Keep the hit area fixed during a press. Draw the repeating cue on a separate ring and stop it when the user acknowledges it.

Allow space on the left for notifications. Keep the backdrop still when a dialog opens. Save the spring's overshoot for occasional arrivals.

<details><summary>Curve and timing details</summary>

Ease-in and ease-out are cubic. Ease-in-out uses smoothstep on each half of the press.

The spring starts at zero velocity with unit mass, stiffness 225 and damping 12 in normalized time.

One spring cycle takes twice the normal duration. One `DrawAttention` ring cycle takes five times the normal duration.

</details>

## Tests

### CPUI compatibility

| Segal checkout | CPUI | Configuration or test result |
| --- | --- | --- |
| 0.7.2 | 0.5.0 | Default (`cpui-05`) |
| 0.7.2 | 0.4.1 | Disable default features and enable `cpui-04` |
| 0.7.2 | 0.4.2 | Disable default features and enable `cpui-04` |
| 0.7.2 | 0.4.3 | Disable default features and enable `cpui-04` |
| 0.5.1 | 0.4.1 | Workspace build, tests and native showcase build passed |
| 0.5.1 | 0.4.2 | Workspace build, tests and native showcase build passed |

Both Windows x86-64 (GNU) runs on the 0.5.1 checkout used `cpui-icons` and `cpui-render` 0.4.2. For Segal 0.7.2, [Cargo.lock] selects CPUI, icons and renderer 0.5.0 by default and 0.4.2 with `cpui-04`. CI also tests 0.4.1 and 0.4.3 with temporary lockfiles.

[Cargo.lock]: https://github.com/kein5/segal/blob/main/Cargo.lock

Run the color, rendering and component behavior tests with the locked dependencies.

```sh
cargo test --workspace --locked
```

The [theme reference data] preserves the output of
[ASTAROT's former TypeScript theme tests].

[theme reference data]: https://github.com/kein5/segal/blob/main/tests/data/theme_tokens.txt
[ASTAROT's former TypeScript theme tests]: https://github.com/kein5/astarot/blob/22f61071b6f9790d00f891a16d5ec6ce80686a7b/src-ui/logics/theme/themes.test.ts

Run `cargo test --locked theme_reference` to compare the Rust presets, tokens and custom colors
with this snapshot.

If a change affects the results, review the differences before updating the
reference data.

Source references to `DESIGN.md` are relative to ASTAROT.

## Documentation in ASTAROT

[Theme and color rules](https://github.com/kein5/astarot/blob/main/docs/design/components/segal-theme.md) · [Component inventory (record up to 2026-12-15)](https://github.com/kein5/astarot/blob/main/docs/design/components/segal-inventory.md)

## License

Segal code uses the [MIT License](https://github.com/kein5/segal/blob/main/LICENSE).

The web catalog uses [Inter](https://github.com/kein5/segal/blob/main/showcase/fonts/Inter-OFL.txt)
and [Noto Sans JP, SC, TC and KR](https://github.com/kein5/segal/blob/main/showcase/fonts/NotoSans-OFL.txt)
for HTML. Canvas previews embed [Noto Sans CJK JP Regular 2.004].
All font subsets use the [SIL Open Font License 1.1].

[Noto Sans CJK JP Regular 2.004]: https://github.com/notofonts/noto-cjk/releases/tag/Sans2.004
[SIL Open Font License 1.1]: https://github.com/kein5/segal/blob/main/showcase/OFL.txt
