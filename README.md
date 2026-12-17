<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-horizontal-dark.png">
    <img src="docs/brand/logo-horizontal-light.png" width="600" alt="SEGAL">
  </picture>
</h1>

<p align="center"><strong>ASTAROT's design system</strong></p>

<p align="center">The Rust crate <a href="src/lib.rs"><code>segal-cpui</code></a> implements SEGAL for CPUI.</p>

<p align="center"><a href="#color-system">Color system</a> &nbsp;·&nbsp; <a href="#ten-rules-for-color">Color rules</a> &nbsp;·&nbsp; <a href="#structure-of-the-cpui-version">CPUI components</a> &nbsp;·&nbsp; <a href="#motion-presets">Motion presets</a> &nbsp;·&nbsp; <a href="#tests">Tests</a> &nbsp;·&nbsp; <a href="#license">License</a></p>

<p align="center">
  <img src="https://img.shields.io/badge/CPUI-Rust-6644ad" alt="CPUI in Rust">
  <img src="https://img.shields.io/badge/License-MIT-261633" alt="MIT License">
</p>

SEGAL defines the colors, typography and spacing that ASTAROT uses across the app. It also specifies how a button responds to a press and how settings rows stack on narrow screens.

Try the [interactive showcase](https://kein5.github.io/segal/) or open the [local catalog](showcase/index.html) for native previews, Rust examples, tokens and motion. [Build the showcase](docs/development.md#component-showcase).

## Color system

<p align="center"><img src="assets/dark-studio.svg" width="900" alt="Dark Studio palette. Brand runs across the top and Neutral across the bottom. Both darken from 50 to 900. White outlines mark Lilac at Brand 500 and Dark Plum at Neutral 700."></p>

The white outlines mark the two colors that define **Dark Studio**, the default theme. Lilac (`#a47af5`) sets the hue of the Brand scale. Dark Plum (`#261633`) does the same for Neutral.

<details><summary>Dark Studio hex values for all ten steps</summary>

| Step | Brand | Neutral |
| --- | --- | --- |
| 50 | `#eee8fe` | `#fafafc` |
| 100 | `#e2d9fe` | `#cfc4d6` |
| 200 | `#d9c8fc` | `#aba0b5` |
| 300 | `#c8b0fa` | `#877a94` |
| 400 | `#b797f8` | `#4e3d5d` |
| 500 | `#a47af5` | `#3f2f4e` |
| 600 | `#9a70ea` | `#332341` |
| 700 | `#7551be` | `#261633` |
| 800 | `#6644ad` | `#1c0f27` |
| 900 | `#4e2888` | `#12081a` |

</details>

Follow the top row to see how a primary button responds to the pointer. The button starts at **500**. It gets one step lighter on hover (**400**) and one step darker when pressed (**600**). Components use role names so each state keeps its step when the theme changes.

| Primary button | Normal | Hover | Pressed |
| --- | --- | --- | --- |
| Role | `primary` | `primary_hover` | `primary_active` |
| Brand step | 500 | 400 | 600 |
| Dark Studio | `#a47af5` | `#b797f8` | `#9a70ea` |

| Window | Background | Input fields and menus | Body text |
| --- | --- | --- | --- |
| Role | `canvas` | `surface` | `text` |
| Neutral step | 700 | 600 | 50 |
| Dark Studio | `#261633` | `#332341` | `#fafafc` |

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
| [Tokens](src/tokens.rs) and [themes](src/themes.rs) | Colors, type sizes, spacing, corner radii and motion. Choose one of six presets or supply a base and an accent color. |
| [Fonts](src/fonts.rs) | Japanese glyphs and font priority, starting with the app's bundled Noto Sans JP or the user's chosen font. |
| [Layout](src/components.rs) | Settings groups, rows that stack on narrow screens, status displays and restart prompts. |
| [Widgets](src/widgets.rs) | Colors and dimensions for sidebars, dialogs, progress bars and notifications. |
| [Window frame](src/title_bar.rs) | The title bar, borders and controls to minimize, maximize or close the window. |
| [Motion](src/motion.rs) | Eight [motion presets](#motion-presets) and the curves they sample. |

## Motion presets

To animate a dialog, ask the theme for its motion specification and sample it at a fraction of one cycle.

```rust
use segal_cpui::{MotionPreset, SegalTheme};

let theme = SegalTheme::dark_studio();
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

Run the color, rendering and component behavior tests with the CPUI version pinned in [Cargo.toml](Cargo.toml).

```sh
cargo test --locked
```

The [theme reference data](tests/data/theme_tokens.txt) preserves the output of
[ASTAROT's former TypeScript theme tests](https://github.com/kein5/astarot/blob/22f61071b6f9790d00f891a16d5ec6ce80686a7b/src-ui/logics/theme/themes.test.ts).
Run `cargo test --locked theme_reference` to compare the Rust presets, tokens and custom colors
with this snapshot. If a change affects the results, review the differences before updating the
reference data. Source references to `DESIGN.md` are relative to ASTAROT.

## Documentation in ASTAROT

[Theme and color rules](https://github.com/kein5/astarot/blob/main/docs/design/components/segal-theme.md) · [Component list and implementation status](https://github.com/kein5/astarot/blob/main/docs/design/components/segal-inventory.md)

## License

SEGAL is available under the [MIT License](LICENSE).
