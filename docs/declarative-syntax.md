# Declarative syntax for SEGAL

Proposal and prototype design, 27 December 2026. Add a compile-time declarative
layer on top of SEGAL's existing immediate-mode API so screens can describe
nested structure with tags and visual appearance with Tailwind-style utility
classes backed by `SegalTheme` tokens.

All existing SEGAL components, tokens and CPUI interop stay intact. The
declarative layer is strictly additive and lowers directly to the same CPUI and
SEGAL calls, producing identical layout trees and pixels.

## Goals and constraints

- **Tag-like nesting** removes repeated `.children(|ui| { ... })` closures while
  keeping Rust control flow (`if`, `for`, and `{ ... }` escape blocks) inline.
- **Token-backed utility classes** cover spacing (`padding`, `margin`, `gap`),
  layout (direction, wrapping, alignment, sizing, positioning), typography
  (size, weight, slant, monospace, truncation), colors (strictly through
  `SegalPalette` roles and scales), corner radii (`SegalRadii`), borders,
  shadows, rings and opacity.
- **Zero runtime overhead** by expanding at compile time into direct CPUI and
  SEGAL method calls, with compile-time diagnostics on typos or unknown classes.
- **Zero new third-party dependencies** by implementing `segal-cpui-macros`
  using only Rust's built-in `proc_macro` crate, preserving the MIT license and
  `cargo deny` guarantees.

## Lowering architecture

The declarative layer consists of two macros re-exported from `segal_cpui` (and
`segal_cpui::declarative`):

1. `view!(ui, theme, { ... })` builds a UI subtree directly on `ui: &mut cpui::Ui<'_>`
   using `theme: &SegalTheme` (or owned `SegalTheme`).
2. `style!(theme, "...")` expands a utility string into a reusable `cpui::Style`
   value for callers that pass styles into `ui.container(...)` or `segal_cpui::group(...)`.

```text
view!(ui, theme, {
    <col class="w-full p-sm bg-rail">
        <sidebar_group title="Workflows" action={(IconName::Plus, "New workflow")}>
            <sidebar_item value={&mut page} id={0} label="Product photos" icon={Some(IconName::Image)} />
        </sidebar_group>
    </col>
});
```

expands at compile time to:

```rust
{
    let __segal_theme: &::segal_cpui::SegalTheme =
        ::segal_cpui::declarative::AsSegalTheme::as_segal_theme(&(theme));
    ui.column()
        .w_fill()
        .p(__segal_theme.spacing.small)
        .bg(__segal_theme.palette.rail)
        .children(|ui| {
            ::segal_cpui::sidebar_group_with_action(
                ui,
                __segal_theme,
                "Workflows",
                (IconName::Plus, "New workflow"),
                |ui| {
                    ::segal_cpui::sidebar_item(
                        ui,
                        __segal_theme,
                        &mut page,
                        0,
                        "Product photos",
                        Some(IconName::Image),
                    );
                },
            );
        });
}
```

Key lowering properties:

- **Exact CPUI tree identity**: container order, widget IDs, accessibility roles
  and painted pixels match handwritten imperative code byte for byte.
- **Hygiene for inline Rust**: when `ui` is passed as an identifier, nested
  `.children(|ui| { ... })` closures bind that same identifier so inline Rust
  escape blocks `{ ... }` can call any imperative SEGAL or CPUI function
  naturally.
- **Combined border lowering**: CPUI takes width and color together in
  `.border(width, color)`. The macro collects `border`, `border-2`, `border-[N]`,
  `border-<role>`, and `border-dashed`/`border-dotted`/`border-solid` from the
  same `class` string and emits one `.border(width, color)` call with defaults
  (`1.0` and `theme.palette.border`).
- **Ordered state variants**: CPUI requires `.hover(...)`, `.active(...)`, and
  `.focus_within(...)` to be called after base style methods. The macro partitions
  prefixed utilities (`hover:*`, `active:*`, `focus-within:*`) and emits them in
  order after base styles.
- **Compile-time conditional classes**: `when={(condition, "bg-selected border-primary")}`
  lowers to CPUI's `.when(condition, |__c| __c.bg(...).border(...))`, keeping
  conditional utilities compile-time validated.

## Tag vocabulary

### Layout and primitive tags

| Tag | Lowers to | Notes |
| --- | --- | --- |
| `<col>` / `<box>` | `ui.column()` | Supports `class`, `when`, `w`, `h`, `left`, `top`, `right`, `bottom`, `disabled`, `key`, `on_response` |
| `<row>` | `ui.row()` | Same attributes as `<col>` |
| `<stack>` | `ui.stack()` | Same attributes as `<col>` |
| `<scroll>` | `ui.scroll()` | Adds `both_axes`, `stick_to_end`, `scrollbar_gutter` |
| `<grid>` | `ui.grid_cols(cols)` / `ui.grid(min)` | Takes `cols={n}` or `min={px}` |
| `<text>` / `<heading>` / `<title>` | `ui.text(...)` / `ui.heading(...)` / `ui.title(...)` | Accepts `"literal"` or `{expr}` body and typography/color/layout utilities |
| `<button>` | `ui.button(...)` | `variant`, `size`, `icon`, `icon_only`, `disabled`, `aria_label`, `class`, `on_click` |
| `<icon>` | `ui.icon(name)` | `name={IconName::...}`, `class` (`text-<color>`, `size-*`) |
| `<spacer />` | `ui.spacer()` | Self-closing |

### SEGAL component tags

Component tags lower directly to existing `segal_cpui::*` functions and pass the
bound `theme` automatically:

- Layout shells: `<section_header>`, `<setting_group>`, `<setting_row>`,
  `<setting_toggle_row>`, `<property_row>`, `<sidebar_group>`, `<sidebar_item>`,
  `<fold>`, `<message_scroller>`, `<graph_canvas>`, `<detail_panel>`
- Feedback and display: `<status_badge>`, `<status_readout>`, `<status_alert>`,
  `<separator />`, `<kbd />`, `<skeleton />`, `<spinner />`, `<avatar />`,
  `<progress />`, `<step_meter />`, `<empty_search />`
- Controls: `<slider />`, `<input />`, `<textarea />`, `<checkbox />`,
  `<switch />`, `<radio_group />`, `<combobox />`, `<tabs />`,
  `<danger_button />`, `<round_action />`

Control flow (`if cond { ... } else { ... }`, `for pat in iter { ... }`) and
escape blocks (`{ rust_stmts }`) are valid anywhere children are accepted.

## Utility reference

### Spacing (`p`, `px`, `py`, `pt`, `pr`, `pb`, `pl`, `m`, `mx`, `my`, `mt`, `mr`, `mb`, `ml`, `gap`, `gap-x`, `gap-y`)

- Theme tokens (scale with `ui_scaling_percent`): `xs`, `sm`, `md`, `lg`, `section`
  → `theme.spacing.{xsmall,small,medium,large,section}`
- Tailwind numeric scale (`0`, `px` = `1.0`, `N` = `N * 4.0`, including halves
  such as `0.5`, `1.5`, `2.5`)
- Exact logical pixels: `[N]` or `[Npx]`, including negative values for margins
  and insets (e.g. `gap-[6]`, `mt-[-4]`)

### Layout, sizing, alignment and positioning

- Direction and wrap: `flex-row`, `flex-col`, `flex-wrap`
- Main axis: `justify-start`, `justify-center`, `justify-end`, `justify-between`,
  `justify-around`, `justify-evenly`
- Cross axis: `items-start`, `items-center`, `items-end`, `items-stretch`,
  `items-baseline`, plus combined `center` / `place-items-center`
- Self alignment: `self-start`, `self-center`, `self-end`, `self-stretch`,
  `justify-self-start`, `justify-self-center`, `justify-self-end`
- Sizing: `w-full`, `h-full`, `size-full` (`fill`), `w-fit`, `h-fit`,
  `w-1/2`, `w-1/3`, `w-2/3`, `w-1/4`, `w-3/4`, numeric `w-N`/`h-N`/`size-N`,
  and arbitrary `w-[N]`, `h-[N]`, `min-w-[N]`, `max-w-[N]`, `min-h-[N]`,
  `max-h-[N]`, `size-[N]`
- Positioning: `absolute`, `inset-0`, `inset-[N]`, `inset-x-[N]`, `inset-y-[N]`,
  `top-[N]`, `right-[N]`, `bottom-[N]`, `left-[N]`
- Effects: `overflow-hidden`, `shadow-sm`, `shadow-md`, `shadow-lg`,
  `opacity-0`..`opacity-100`, `opacity-[N]`, `ring`, `ring-2`, `ring-[N]`,
  `ring-<color>`

### Typography (on text tags and inherited via containers)

- Size tokens: `text-description`, `text-readout`, `text-body`,
  `text-subheading`, `text-body-lg`, `text-title`, `text-heading`,
  `text-display`
- Tailwind size aliases: `text-xs` (`description`), `text-sm` (`readout`),
  `text-base` (`body`), `text-lg` (`body_large`), `text-xl` (`heading`),
  `text-2xl` (`display`), and arbitrary `text-[N]`
- Weight: `font-thin`, `font-extralight`, `font-light`, `font-normal`,
  `font-medium`, `font-semibold`, `font-bold`, `font-extrabold`, `font-black`
- Style and layout: `italic`, `not-italic`, `font-mono`, `tabular-nums`,
  `truncate`, `select-text`, `text-left` (`text-start`), `text-center`,
  `text-right` (`text-end`), `line-clamp-[N]`, `leading-[N]`, `tracking-[N]`

### Colors (strictly via `SegalPalette`)

To preserve SEGAL's ten color rules and contrast checks, color utilities resolve
only through `SegalPalette` semantic roles and ten-step scales (`bg-*`,
`text-*`, `border-*`, `ring-*`):

- Surfaces and borders: `canvas`, `rail`, `surface`, `surface-elevated`,
  `dialog`, `track`, `border`, `dialog-border`, `field-border`
- Brand and selection: `primary`, `primary-hover`, `primary-active`, `selected`,
  `on-primary`, `focus`, `secondary-hover`
- Text tiers: `default` (`palette.text`), `secondary` (`palette.secondary_text`),
  `muted` / `description` (`palette.description_text`)
- Semantic states: `active`, `warning`, `failed`, `danger`, `danger-active`,
  `on-danger`, `success`, `on-success`, `highlight-tint`, `warning-tint`,
  `failed-tint`, `readout-rule`, `shadow`, `scrim`, `selection`,
  `speaker-a`..`speaker-d`
- Scales: `brand-50`..`brand-900`, `neutral-50`..`neutral-900`

### Corner radii and borders

- Radii: `rounded-none`, `rounded-hairline`, `rounded-sm`, `rounded` /
  `rounded-md` / `rounded-control`, `rounded-lg` / `rounded-group`,
  `rounded-dialog`, `rounded-full`, `rounded-[N]`, plus side/corner forms
  (`rounded-t-*`, `rounded-r-*`, `rounded-b-*`, `rounded-l-*`, `rounded-tl-*`,
  `rounded-tr-*`, `rounded-br-*`, `rounded-bl-*`)
- Borders: `border`, `border-0`, `border-2`, `border-[N]`, `border-<color>`,
  `border-solid`, `border-dashed`, `border-dotted`

## Approach comparison

| Approach | Compile-time checks | Runtime cost | Tag nesting | Dependencies | Decision |
| --- | --- | --- | --- | --- | --- |
| Zero-dependency proc-macro (`segal-cpui-macros`) | Full (typos, target mismatch, tag mismatch) | Zero | Full HTML/JSX-like tags + `if`/`for` | None (`proc_macro` only) | **Adopted** |
| `macro_rules!` in `segal-cpui` | Partial (poor error spans, cannot split string literals) | Zero | Limited (recursion limits, hyphen/bracket friction) | None | Rejected |
| Runtime class-string parser (`ui.tw(theme, "...")`) | None (silent failure or runtime panic) | Per-frame string splitting and matching | None (keeps `.children(\|ui\| ...)` closures) | None | Rejected as primary; kept as comparison baseline |

## Open decisions for maintainer review

The prototype intentionally leaves four design decisions open before
stabilizing the syntax:

1. **Final syntax details and state variants**: whether `hover:`/`active:`/`focus-within:`
   prefixes should stay inside `class="..."` or move to separate attributes, how
   `disabled` should integrate with utilities vs attributes, and whether Tailwind
   size aliases (`text-sm` vs `text-readout`, `p-4` vs `p-md`) should be kept
   alongside SEGAL token names or restricted to SEGAL tokens only.
2. **Utility vs component boundary**: which domain behaviors (responsive
   breakpoints, AccessKit roles, contrast-checked pairs, motion presets) must
   remain encapsulated in SEGAL components rather than exposed as utilities.
3. **Future of the existing imperative API**: whether imperative functions and
   the declarative layer coexist permanently (with imperative functions as the
   lowering target), or whether screens gradually migrate while deprecating
   redundant helpers.
4. **ASTAROT `native/segal-cpui` rollout**: when and how to adopt the
   declarative layer in ASTAROT (e.g., waiting for the planned `segal-cpui`
   source switch, then migrating screen by screen without mixing redesigns into
   the dependency switch).
