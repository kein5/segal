# SEGAL design guidelines and external references

Guidance for building and extending SEGAL screens and components alongside the
[ten color rules](../README.md#ten-rules-for-color), the
[component and motion direction](design.md) and the
[declarative syntax specification](declarative-syntax.md). This document records
cross-cutting design principles and reference boundaries; it introduces no
public Rust API changes on its own.

## 1. Token usage and color-mode safety

SEGAL supports both dark presets (default Graphite, Amber, Nocturnal, Forest,
Indigo, Burgundy) and light presets (Tabloid, Papyrus, Diurnal, Celeste, Sakura, Wisteria). Follow this consumption order so
screens stay readable when themes or color modes change:

1. **SEGAL components** (`segal_cpui::*` functions, builders and `view!`
   component tags) — preferred because they carry layout, keyboard handling,
   AccessKit roles and contrast-checked palette roles together.
2. **Semantic `view!` and `style!` utilities** (`bg-surface`, `text-muted`,
   `border-field-border`, `p-sm`, `rounded-control`) — use when composing
   custom layout regions.
3. **Semantic `SegalPalette` roles** (`theme.palette.canvas`,
   `theme.palette.surface`, `theme.palette.state_warning`) — use when custom
   painting or CPUI theme scoping is needed.

Additional color and elevation rules:

- **Avoid raw scale steps in theme-aware screens.** Scale steps (`brand-50..900`
  and `neutral-50..900`) keep a fixed lightest-to-darkest luminance order and do
  not adapt semantically across dark and light themes. `segal-cpui-macros` emits
  a compile-time `deprecated` warning whenever `view!` or `style!` uses a raw
  scale color utility (`bg-*`, `text-*`, `border-*`, `ring-*`, including state
  prefixes and `when`). Prefer role tokens whenever a screen must work across
  both modes, and suppress the warning with `#[allow(deprecated)]` only for
  intentional palette swatches or fixtures.
- **Prefer solid borders over overlapping alpha borders.** Use solid neutral
  roles (`border`, `field_border`) for dividers and control outlines so
  intersecting edges do not double-darken. Reserve alpha-blended roles
  (`shadow`, `scrim`, `selection`, `*_tint`) for overlays and surfaces where
  background bleed-through is intended.
- **Prefer clear borders over shadows alone on desktop surfaces.** Shadow
  contrast is weaker on dark grounds than on light grounds. Keep dialogs,
  inputs and raised panels distinguishable through surface step separation and
  explicit borders (`dialog_border`, `field_border`), not shadows alone.
- **Keep decorative chrome separate from semantics.** Visual elevation (fill,
  border, radius and shadow) does not replace AccessKit roles (`Role::Dialog`,
  `Role::Navigation`, `Role::Status`, `Role::Tooltip`) or visible focus rings.

## 2. Interactive states and feedback

### Disabled and read-only controls

When an action or field cannot be used, follow this preference order:

1. **Avoid disabling when inline explanation works better.** Prefer inline
   validation, contextual status readouts or a guided link to the prerequisite
   over silently greying out a control.
2. **Keep unavailable actions discoverable with a reason.** Follow the pattern
   already used by [`CommandItem::unavailable`](../src/command_list.rs) and
   [`ItemRow::toggle_disabled_reason`](../src/item_list.rs): keep the item
   reachable and explain why it cannot run in accessible text or an adjacent
   hint/tooltip.
3. **Remove a control from keyboard focus only when intentional.** Reserve
   unfocusable disabled controls (such as `EditMode::Disabled`) for cases where
   skipping the control is expected, and keep the field's outline geometry
   stable so neighboring rows do not shift.

Distinguish **read-only** from **disabled**:

- **Read-only** (`EditMode::ReadOnly`) allows focus, text selection, copying
  and screen-reader announcement without hover emphasis or edits.
- **Disabled** communicates that an input or action is inactive and blocks
  activation.

### Loading and refreshing

- **Keep geometry fixed.** Starting or stopping work must not shift surrounding
  controls (as enforced in [`working_field`](../src/working_field.rs)).
- **Do not combine a spinner and a skeleton** for the same loading region. Use
  a skeleton (`skeleton`, `history_skeleton`) for initial layout placeholders
  and a spinner (`spinner`, `ItemMark::Starting`) for in-place or action
  progress.
- **Avoid spinner flicker on brief operations.** When an asynchronous operation
  usually finishes immediately, wait roughly 100 ms before revealing a
  standalone spinner.
- **Name the operation in assistive text.** Supply a specific label (for
  example, `"Checking audio devices"`) rather than a generic `"Loading"`.
- **Prevent double submission on in-flight actions.** Keep an action visibly
  busy and ignore repeat activations until the request resolves, especially for
  destructive or state-changing commands (as in `ItemRow::busy`).
- **Keep existing data visible during refresh.** When refreshing an already
  populated list or view, retain the visible items instead of blanking the area
  to a skeleton. Surface refresh delays or partial failures beside the refresh
  control with an explicit Retry action.

### Empty, zero-results, empty value and error states

Treat these four cases distinctly:

| Case | Meaning | Expected treatment |
| --- | --- | --- |
| **Empty state** | No items exist yet or all items were deleted. | Clear heading, brief explanation when helpful, and a secondary next-step action. |
| **Zero-results state** | A search or filter matched nothing (see [`empty_search`](../src/conversation.rs)). | State that nothing matched, keep the query editable and provide a keyboard-accessible Clear action. |
| **Empty value** | A field or table cell has no value (neither an error nor a valid `0`). | Display a plain hyphen (`-`) rather than leaving ambiguous blank space or using error styling. |
| **Error state** | A load, save or connection failed. | Use a status readout or alert (`status_readout`, `status_alert`) with cause and Retry — never disguise an error as an empty state. |

### Action and selection emphasis

- **Do not fill a list with danger-styled buttons.** When every row offers a
  destructive command, keep row-level triggers in the neutral/default treatment
  (or behind the row menu) so the page hierarchy stays calm, and reserve
  destructive styling (`danger_button`, `confirm_dialog`) for the explicit
  destructive confirmation.
- **Keep multi-control selection calm.** In dense panels with many selectable
  controls, rely on neutral surface/selection cues first and reserve vivid
  brand fills for the primary action in a context, matching SEGAL's 60-30-10
  color rule.

### Modals, tooltips and badges

- **Standardize dialogs on two patterns.** Use `dialog_with` with
  `close_button: true` (top-right close button inline with the title) for viewing
  modals, and `close_button: false` paired with `dialog_footer` (horizontal,
  right-aligned actions below a separator) for confirmation, consent and input
  modals. Size presets (`DialogSize::Small`, `Medium`, `Large`, `Custom`) keep
  dialog widths consistent across screens.
- **Standardize tooltips on the inverted arrowed pill.** Use `segal_cpui::tooltip`
  for interactive hints so pointer hover and keyboard-focus hints share the same
  inverted surface (`palette.text` background, `palette.canvas` ink) and anchor
  arrow across headers, settings rows and controls.
- **Distinguish badge roles while unifying corner radius.** All badges (`badge`,
  `status_badge`, `state_chip`) share the `radii.group` pill corner radius. Use
  `badge` for static metadata tags or counts and `status_badge` (with its
  leading status icon) for runtime, connection or warning states; `state_chip`
  is a thin alias for `badge(..., BadgeStyle::State(tone), None)`.

## 3. Density, motion, typography and copy

- **Protect readability and hit targets under compact layouts.** When a caller
  adopts denser spacing in data-heavy views (see
  [sidebar-and-density.md](sidebar-and-density.md)), do not over-compact
  informational reading regions (alerts, help text, validation errors) or
  narrow-target popups (select menus, combobox dropdowns). Keep desktop hit
  targets at least 24 × 24 logical px and labels at least 12 logical px.
- **Separate everyday motion from arrival announcements.** Use short, subtle
  transitions (`Enter`, `Exit`, `ConfirmPress`) for routine work and reserve
  expressive motion (`AnnounceArrival`, `DrawAttention`) for occasional
  high-priority events.
- **Use non-exit easing for recallable panels.** Accelerate-out `Exit` curves
  signal permanent dismissal (dialogs, toasts). When a panel slides aside but
  stays ready to be recalled, prefer a smooth standard deceleration rather than
  an abrupt exit.
- **Do not use fragile hacks for optional motion.** Add animation only when it
  clarifies state cleanly within CPUI's frame model. Respect SEGAL's single
  `with_reduced_motion(true)` switch across all movement and repeating cues
  (including spinners and progress bars), stopping frame requests when idle.
- **Pair CJK font sizes with generous line height.** Japanese UI text wraps
  densely; keep comfortable vertical line spacing (roughly 1.5×–1.65× at body
  and label sizes) when laying out multi-line descriptions and settings labels.
- **Write device- and direction-independent UI copy.** Prefer neutral verbs
  such as *select* or *choose* over *click*, and avoid layout-relative words
  such as *above* or *below* when responsive stacking or narrow windows can
  reposition the control.

## 4. External reference systems

SEGAL uses [shadcn/ui](https://ui.shadcn.com/docs/components) as its primary
component composition reference ([design.md](design.md)). For cross-cutting
desktop, token, state and Japanese UI conventions, SEGAL also draws selectively
from established design systems while keeping its own CPUI-native boundaries:

| Reference | What SEGAL aligns with | What SEGAL intentionally does not adopt |
| --- | --- | --- |
| [Microsoft Fluent 2](https://fluent2.microsoft.design/) | Global-to-semantic token separation; preferring crisp borders on desktop surfaces; explicit rest/hover/pressed/selected/disabled states. | Multi-product M365 brand palette sprawl; translucent OS material dependencies that CPUI does not draw. |
| [IBM Carbon](https://carbondesignsystem.com/) | Productive vs. expressive motion distinction; non-exit easing for recallable panels; explicit layer contrast discipline and accessibility verification. | Light-mode alternating layer inversion (`White` ↔ `Gray 10`), which conflicts with SEGAL's monotonic `rail → canvas → surface → surface_elevated` tests in `src/rules.rs`. |
| [Adobe Spectrum](https://spectrum.adobe.com/) | Desktop tool-panel ergonomics; calm neutral selection in multi-control panels; keeping disabled field outlines stable; token/schema discipline. | Multi-package web/Figma data pipelines beyond SEGAL's single-crate Rust architecture. |
| [GitHub Primer](https://primer.style/) | Three-tier token discipline (forbidding raw scale steps in product code); clear component maturity signaling; high-contrast (7:1 + borders) and delta-override concepts. | DOM `data-color-mode` / CSS custom-property runtime mechanics. |
| [GitLab Pajamas](https://design.gitlab.com/) | Code consumption order (components → semantic utilities → raw tokens); three-tier disabled hierarchy; 100 ms spinner delay and loading double-click guards; calm list-row delete styling. | Keeping spinners animated under `prefers-reduced-motion` (SEGAL stops all repeating motion on `with_reduced_motion(true)`). |
| [AWS Cloudscape](https://cloudscape.design/) | Compact density carve-outs for alerts/help/dropdowns; empty vs. zero-results vs. empty-value (`-`) vs. error split; non-destructive refresh; device-independent copy. | Web-specific CSS global-style helpers and multi-package React slot wrappers. |
| [Vercel Geist](https://vercel.com/geist/introduction) | Solid neutral borders vs. alpha overlays (preventing double-darkened seams); grouping surface chrome by elevation role while keeping ARIA semantics separate. | Ten separate chromatic hue scales (SEGAL derives from one accent, one neutral base and fixed semantic hues). |
| [pixiv Charcoal](https://pixiv.github.io/charcoal/) | CJK-friendly font-size/line-height pairing; separating color-level hover/press effects from element-level disabled opacity; token-backed utility ergonomics. | CSS-in-JS / Tailwind build-time JS configuration packages. |
| [Ameba Spindle](https://spindle.ameba.design/) | Japanese accessibility-first mindset; design-doc-before-implementation workflow; avoiding hacks for optional animations. | Bundled proprietary brand fonts (SEGAL ships no font files in the crate and relies on system CJK fallbacks). |
