# SEGAL

SEGAL is **ASTAROT's design system**. It brings together the rules and components shared across the whole app. It defines not only the colors, typography, and spacing of screens, but also how buttons change when pressed and how settings screens are laid out.

The [segal-cpui](src/lib.rs) library for native UI is developed in this repository. The React version for ASTAROT remains in [packages/segal](https://github.com/kein5/astarot/tree/main/packages/segal).

## Color system

In the default theme, **Dark Studio**, the **Brand** scale is derived from the accent color Lilac (`#a47af5`). The **Neutral** scale is derived from the base color Dark Plum (`#261633`). In the swatches, the base color of each scale is the one marked with a white outline.

![Dark Studio color swatches. The top row is Brand and the bottom row is Neutral. The shades darken across 10 steps, from 50 on the left to 900 on the right.](assets/dark-studio.svg)

Component colors are specified by role name. For example, a primary button becomes one step lighter than normal when the pointer hovers over it, and one step darker while it is pressed. The steps used for each state stay the same even when the theme changes.

| Usage | SEGAL role | Step | Dark Studio |
| --- | --- | --- | --- |
| Primary button, normal | `primary` | Brand 500 | `#a47af5` |
| On hover | `primary_hover` | Brand 400 | `#b797f8` |
| While pressed | `primary_active` | Brand 600 | `#9a70ea` |
| Window background | `canvas` | Neutral 700 | `#261633` |
| Background of input fields and menus | `surface` | Neutral 600 | `#332341` |
| Body text | `text` | Neutral 50 | `#fafafc` |

Dedicated colors are used for warnings, errors, success, and speaker identification. Changing the theme does not change what the colors mean. For example, warnings use `#d4a162` and errors use `#e4938e`.

## Ten rules for color

1. **One brand color.** The Brand scale is derived from a single accent color.
2. **Aim for a 60-30-10 distribution.** Most of the screen is taken up by the background and rails, and by surfaces and borders such as input fields. Keep the accent to no more than 10%.
3. **Each scale has 10 steps.** Use the steps from 50 to 900. Do not create new colors for individual components.
4. **Name colors by role.** Use `canvas` for backgrounds and `focus` for keyboard focus.
5. **One color signals what can be clicked.** Use the accent color for the fill of primary actions. Distinguish actions such as deletion with red text.
6. **Design every state.** Decide how each component looks in each state: normal, hover, pressed, selected, focused, and disabled.
7. **Do not simply invert for dark mode.** Make layers closer to the front lighter. From darkest to lightest: rails, background, input fields, and the selected tab.
8. **Body text contrast ratio of at least 4.5:1.** Also check text on colored status indicators and buttons against their actual backgrounds.
9. **Do not convey meaning by color alone.** Add icons to notifications. Switches also indicate on and off by the position of the knob.
10. **Give grays and shadows a hint of the brand color too.** Neutral incorporates the hue of the base color. Shadows use Neutral 900 at 60% opacity.

## Structure of the CPUI version

Buttons, input fields, switches, and the like are standard CPUI components. SEGAL maps each role to a CPUI theme with `SegalTheme::to_cpui_theme`, adjusting individual components as needed.

| Component | Main role |
| --- | --- |
| Design tokens and themes | Define colors, font sizes, spacing, corner radii, and motion. Support six presets plus custom themes that specify a base color and an accent color |
| [Motion presets](#motion-presets) | Resolve eight intents from the motion tokens and sample their curves |
| Fonts | Prioritize the bundled Noto Sans JP and fonts chosen by the user, and render Japanese glyphs |
| Layout | Provide settings groups, settings rows that stack vertically when the width is narrow, status displays, and restart prompts |
| Interactive components and notifications | Adjust the colors and dimensions of sidebars, dialogs, progress bars, notifications, and more |
| Window frame | Draw the title bar, borders, and the minimize, maximize, and close buttons |

## Motion presets

Use `theme.motion.preset(MotionPreset::OpenDialog)` to get a [motion specification](src/motion.rs). Segal evaluates one cycle with `spec.sample(fraction)`. The screen tracks time, requests frames, draws the result and decides when to stop a repeating cue. Apply a zero-duration result immediately without dividing by its duration. Add new timings and curves to the preset collection so widgets can share them.

The default fast and normal tokens are 120 and 220 ms. The last column applies when the theme uses `with_reduced_motion(true)`. Fades use the fast token. Existing CPUI widgets keep their own reduced-motion behavior.

| Preset | Intent | Default motion | Usage note | Reduced motion |
| --- | --- | --- | --- | --- |
| `Enter` | Reveal content in place | 120 ms ease-out, opacity 0 to 1 | Keep layout stable during the fade | Fade in |
| `EnterForeground` | Introduce a new foreground element | 220 ms ease-out, scale 0.90 to 1 and opacity 0 to 1 | Scale around the center | Fade in |
| `Exit` | Remove content from view | 120 ms ease-in, opacity 1 to 0 | Stop accepting input when dismissal starts | Fade out |
| `ConfirmPress` | Acknowledge a press | 120 ms ease-in-out, scale 1 to 0.96 and back | Keep the hit area fixed | Immediate rest |
| `DrawAttention` | Draw attention to a target | 1,100 ms repeating ease-out, scale 1 to 1.5 and opacity 1 to 0 | Apply to a separate ring and stop when acknowledged | Hide ring immediately |
| `ShowNotification` | Bring a notification into view | 220 ms ease-out, horizontal offset −24 to 0 logical px and opacity 0 to 1 | Leave room on the left for the entry | Fade in |
| `OpenDialog` | Establish a dialog above its owner | 220 ms ease-out, scale 0.96 to 1 and opacity 0 to 1 | Keep the backdrop stationary | Fade in |
| `AnnounceArrival` | Announce a new arrival | 440 ms damped spring, scale 0.90 past 1 and back to 1 | Reserve the overshoot for occasional arrivals | Fade in |

Ease-in and ease-out are cubic. Ease-in-out uses smoothstep on each half of the press. The spring starts at zero velocity with unit mass, stiffness 225 and damping 12 in normalized time. Its cycle lasts twice the normal token. A ring takes five normal tokens per cycle.

## Tests

You can check the color rules and the rendering and behavior of components with `cargo test --locked`. CPUI is pinned to 0.2.0.

The [theme reference data](tests/data/theme_tokens.txt) is generated by ASTAROT's [themes.test.ts](https://github.com/kein5/astarot/blob/main/src-ui/logics/theme/themes.test.ts). When you change how themes are calculated, copy the generated file here as well and run the tests. Paths in the source such as `DESIGN.md` and `src-ui/` are relative to ASTAROT.

## Documentation in ASTAROT

[Theme and color rules](https://github.com/kein5/astarot/blob/main/docs/design/components/segal-theme.md) · [Component list and implementation status](https://github.com/kein5/astarot/blob/main/docs/design/components/segal-inventory.md)

## License

This repository is under the [MIT License](LICENSE).
