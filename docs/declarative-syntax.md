# Declarative syntax for SEGAL

Design specification for Segal 0.7.2, based on Decision Set 592. SEGAL
provides a compile-time declarative layer on top of its existing immediate-mode
API so screens can describe nested structure with tags and visual appearance
with Tailwind-style utility classes backed by `SegalTheme` tokens.

All existing SEGAL components, tokens and CPUI interop remain permanently
supported as the lower layer. The declarative layer is strictly additive,
aligns component composition with [shadcn/ui](https://ui.shadcn.com/docs/components),
and lowers directly to the same CPUI and SEGAL calls, producing identical
layout trees and pixels across all presets (default Graphite, plus Amber,
Nocturnal, Forest, Indigo, Burgundy, Tabloid, Papyrus, Diurnal, Celeste, Sakura and Wisteria).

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
| `<col>` / `<box>` | `ui.column()` | Supports `class`, `when`, `w`, `h`, `min_w`, `max_w`, `min_h`, `max_h`, `left`, `top`, `right`, `bottom`, `disabled`, `opacity`, `key`, `on_response` |
| `<row>` | `ui.row()` | Same attributes as `<col>` |
| `<stack>` | `ui.stack()` | Same attributes as `<col>` |
| `<flow>` | `ui.flow()` | Wrapping horizontal flow; same attributes as `<col>` |
| `<scroll>` | `ui.scroll()` | Adds `both_axes`, `stick_to_end`, `scrollbar_gutter` |
| `<grid>` | `ui.grid_cols(cols)` / `ui.grid(min)` | Takes `cols={n}` or `min={px}` |
| `<text>` / `<heading>` / `<title>` | `ui.text(...)` / `ui.heading(...)` / `ui.title(...)` | Takes a literal or `{expr}` body and supports `class`, `aria_role` and `aria_label` |
| `<button>` | `ui.button(...)` | `variant`, `size`, `icon`, `icon_only`, `disabled`, `aria_label`, `class`, `on_click`, `on_response` |
| `<icon>` | `ui.icon(name)` | `name={IconName::...}`, `class` (`text-<color>`, `size-*`) |
| `<spacer />` | `ui.spacer()` | Self-closing |

### SEGAL component tags

Component tags lower directly to existing `segal_cpui::*` functions and pass the
bound `theme` automatically, following shadcn/ui composition patterns:

- Layout shells and navigation: `<group>`, `<section_header />`, `<setting_group>`,
  `<setting_row>` (with optional `lead` + `details`), `<setting_toggle_row>`
  (shorthand `value={&mut bool}` or custom control child, with optional `lead` + `details`),
  `<property_row>`, `<sidebar>`, `<sidebar_group>`, `<sidebar_group_rule>`,
  `<sidebar_item />`, `<sidebar_entry />`, `<tab_panel>`,
  `<dialog>` (optional `size`, `close_button`, `close_label`, or `options`), `<dialog_footer>`,
  `<fold>` (optional `hint`), `<message_scroller>`, `<graph_canvas>`, `<detail_panel>`
- Feedback and display: `<badge />`, `<status_badge />`, `<status_readout />`, `<status_alert />`,
  `<loading_readout />`, `<message_bubble />`, `<separator />`, `<vertical_separator />`, `<kbd />`,
  `<skeleton />`, `<spinner />`, `<avatar />`, `<progress />`, `<step_meter />`,
  `<empty_search />`, `<text_link />`, `<tooltip />`, `<identifier_label />`,
  `<theme_preview_card />`, `<waterfall />`
- Controls and inputs: `<slider />`, `<percent_slider />`, `<number_field />`,
  `<input />`, `<textarea />`, `<prompt_input />`, `<speech_input />`, `<mic_selector />`, `<checkbox />`,
  `<switch />` (`disabled`, `name`, `description`, `at_row_end`, `on_change`, or `options`),
  `<radio_group />`, `<combobox />`, `<settings_command />`, `<named_choice />`,
  `<working_field>`, `<search_field />`, `<tabs />`, `<danger_button />`,
  `<round_action />`, `<notification_button />`, `<toggle />`, `<select />`, `<segmented />`
- Fields and empty states: `<field>`, `<empty>`
- Overlays and menus: `<popover>`, `<dropdown_menu>`, `<context_menu>`,
  `<menu_item />`, `<menu_heading />`,
  `<menu_separator />`, `<sheet>`, `<sheet_footer>`

A spinner requires `label` and `size`. Omit `pattern` for Spokes or choose a
pattern explicitly, as in the [spinner example](https://kein5.github.io/segal/#components/spinner).
All five patterns use `theme.palette.primary`. Set `color` to override it for one
spinner. In Rust, use `spinner_with_color` or `SpinnerPattern::show_at_with_color`
for a frame on your own timeline.

```rust
use segal_cpui::{SpinnerPattern, SpinnerSize, view};

view!(ui, theme, {
    <spinner label="Loading" size={SpinnerSize::Small} pattern={SpinnerPattern::Ring} color={theme.palette.text} />
});
```

### Control flow and exceptions

At the root of a view and in ordinary child lists, use `if`, `if let`, `else if`,
`else`, `for pat in iter { ... }` and Rust blocks (`{ rust_stmts }`). Put `match`
and local `let` bindings inside a Rust block. The following bodies have narrower
rules and cannot contain a direct control-flow node:

- `<text>`, `<heading>`, `<title>` and `<button>` require one display value.
  Put a conditional inside the expression, as in
  `<text>{if ready { "Ready" } else { "Waiting" }}</text>`.
- `<setting_row>` with both `lead` and `details` requires a single `<switch />`
  or one Rust block returning a focus boolean, such as
  `{ ui.button("Test").response().focused() }`. It never accepts `value`.
  Without that pair it accepts an ordinary child list.
- `<setting_toggle_row>` without `value` takes the same single switch or focus
  block, with or without `lead` and `details`. With `value={&mut enabled}` it
  creates its own switch and takes no children.
- Leaf tags take no children. Place the conditional around the whole tag,
  as in `if ready { <separator /> }`.

### Attribute validation

Each attribute may appear only once per tag. Combine utilities in one
`class="p-sm gap-md"`. A container accepts one `when={(condition, "classes")}`
with exactly two arguments and an optional trailing comma. For independent
conditions use separate elements or Rust control flow.

Choose one button variant, either `variant` or one shorthand flag. The flags
`primary`, `outline`, `ghost`, `danger`, `link`, `icon_only` and the scroll flags
`both_axes`, `stick_to_end`, `scrollbar_gutter` take no value. Duplicate attributes
and extra arguments are compile errors.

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

Use a positive integer for column spans and line limits. Both `col-span-2` and
`col-span-[2]` span two columns. Both `line-clamp-2` and `line-clamp-[2]` limit
text to two lines. Zero is a compile error in either form.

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
- Scales (deprecated in utilities): `brand-50`..`brand-900`,
  `neutral-50`..`neutral-900` — still compile for palette swatches and
  migration, but emit a compile-time `deprecated` warning because raw steps do
  not adapt across dark and light modes (suppress with `#[allow(deprecated)]`
  when intentional)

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

## Finalized decisions (Decision Set 592)

All four design decisions from the initial prototype (#256) were approved as
option A:

1. **Syntax and state modifiers (Q1 = A)**: SEGAL token names (`p-sm`,
   `text-heading`, `rounded-control`) serve as the primary vocabulary alongside
   Tailwind numeric scales and size aliases (`gap-2`, `text-sm`). Interactive
   state prefixes (`hover:`, `active:`, `focus-within:`) remain inside `class`,
   while `disabled` is expressed as an attribute (`disabled={expr}`). Color
   utilities resolve exclusively through `SegalPalette` tokens.
2. **Utility vs component boundary (Q2 = A)**: Utility classes cover layout,
   spacing, sizing, typography, color tokens, corner radii, borders, shadows,
   rings and opacity. Responsive wrapping, AccessKit roles, focus management,
   motion presets and stateful input behavior remain encapsulated in SEGAL
   component tags.
3. **Permanent coexistence with the imperative API (Q3 = A)**: Existing
   function and builder APIs remain permanently as the lower layer. `view!` and
   `style!` stay a thin compile-time layer lowering onto them so callers can
   mix declarative markup with imperative Rust where dynamic layout or custom
   painting is clearer.
4. **Phased ASTAROT adoption (Q4 = A)**: Declarative API work stays in
   `kein5/segal`. ASTAROT adopts `view!` screen by screen after its `segal-cpui`
   source switch, keeping dependency switches separate from screen rewrites.

## Migrating tooltips from 0.6

A statement such as `tooltip(ui, theme, &button, "Archive");` still works.
The builder draws when dropped. If a closure must return `()`, change
`|ui| tooltip(ui, theme, &button, "Archive")` to
`|ui| { tooltip(ui, theme, &button, "Archive"); }`.

Use `.side(...)`, `.align(...)`, `.delay(...)` and `.focus_trigger(&button)`
to configure the hint. The default is centered above the target with no delay.
Keyboard focus skips the hover delay. With `.children(|ui| { ... })`, the
original text describes the hint to screen readers.

```rust
view!(ui, theme, {
    <tooltip target={&label} text="Archive this message (E)" focus_trigger={&button}
        side={cpui::Side::Right} align={cpui::Align::Start}
        delay={std::time::Duration::from_millis(300)}>
        <text>"Archive this message"</text>
        <text>"Find it later in All mail."</text>
        <kbd keys={&["E"]} />
    </tooltip>
});
```

## CPUI 0.5 controls

These tags require the default `cpui-05` feature. Their attributes match the
Rust arguments after `ui` and `theme`. Use `on_response` to receive the result,
including the confirmation boolean from `popconfirm`.

```rust
view!(ui, theme, {
    <copy_button label="Copy link" text={url} />
    <rating label="Rating" value={&mut stars} max={5} />
    <labeled_separator text="Performance" />
    <statistic label="Latency" value="23" unit={Some("ms")} change={None} />
    <progress_ring tone={ReadoutTone::Active} label="Export" fraction={Some(0.6)} />
    <timeline events={|events| { events.item("Started"); events.item("Saved"); }} />
    <popconfirm trigger={&remove} dialog={question} on_response={|ok| confirmed = ok} />
});
```

## Additional component tags

Pass each named argument as an attribute. For optional Rust values, pass
`{None}` or `{Some(value)}`. A `state` attribute on a component with a
`show` method supplies its receiver. Use `on_response` to capture the return
value. A callback attribute such as `row` receives the same arguments as
its Rust counterpart.

```rust
view!(ui, theme, {
    <status_banner tone={ReadoutTone::Info}>
        <text>"Waiting for a connection"</text>
    </status_banner>
    <table columns={&columns} rows={names.len()} selected={&mut selected}
        row={|row, i| { row.text(names[i]); }} />
});
```

| Tag | Required attributes and content |
| --- | --- |
| `setting_surface` |  + children |
| `setting_row_with_focus` | `label`, `description`, `control` |
| `setting_row_trailing` | `label`, `description`, `kind`, `control`, `under` |
| `setting_row_trailing_with_lead` | `label`, `lead`, `details`, `kind`, `control`, `under` |
| `compact_field_row` | `label`, `description`, `control` |
| `restart_offer` | `badge`, `button`, `description` |
| `status_banner` | `tone` + children |
| `state_chip` | `words`, `tone` |
| `identifier_label_with_focus` | `key`, `text`, `font`, `color` |
| `primary_action` | `label`, `disabled` |
| `named_primary` | `label`, `name`, `disabled`, `small` |
| `compact_notification_button` | `label`, `unread`, `open`, `disabled` |
| `sidebar_action` | `entry`, `tooltip` |
| `confirm_dialog` | `key`, `dialog` |
| `toast` | `tone`, `text` |
| `compact_toast` | `tone`, `text` |
| `point_menu` | `state`, `key`, `items` |
| `command_list` | `state`, `items`, `labels` |
| `table` | `columns`, `rows`, `selected`, `row` |
| `list_header` | `title`, `count`, `close` |
| `list_input` | `value`, `label`, `hint` |
| `item_list` | `state`, `rows`, `selected`, `compact`, `labels` |
| `status_card` | `state`, `compact`, `draw_icon` |
| `shortcut_hint` | `binding` |
| `action_row` | `navigation`, `navigate`, `actions`, `act` |
| `history_message` | `speaker`, `time`, `text`, `local` |
| `history_skeleton` | `label` |
| `preview_card` | `label`, `preview_height`, `preview`, `caption` |
| `fading_tab_panel` | `bar`, `label`, `body` |
| `window_frame` | `config`, `state` + children |
| `bottom_bar` | `label`, `status`, `actions` |
| `tool_panel` | `label`, `axis`, `tools` |
| `tool_panel_divider` | `axis` |
| `tool_strip` | `state`, `tools` |
| `tool_island` | `tools` |
| `island_command` | `icon`, `label`, `labelled`, `unavailable` |
| `node_card` | `state`, `draw_icon`, `settings` |
| `card_drawer_handle` | `card_width`, `grown`, `name`, `detail`, `keyboard` |
| `card_status_way` | `card_width`, `settings`, `mark`, `words`, `name`, `detail`, `keyboard` |
| `card_settings_foot` | `layout`, `card_width`, `words`, `name`, `keyboard` |
| `card_setting_row` | `layout`, `card_width`, `label`, `kind` + children |
| `card_stepper` | `show` |
| `card_value_row` | `layout`, `card_width`, `label`, `value` |

## Dates

Keep the selection in an `Option<cpui::Date>` for a single day or an
`Option<(cpui::Date, cpui::Date)>` for a range. Calendars stay on screen.
Pickers open from a button. All four controls accept inclusive bounds,
disabled dates and disabled weekdays. CPUI 0.5 also supports ISO week
numbers through `DateOptions::week_numbers`.

```rust
let options = DateOptions { disabled_weekdays: &[5, 6], ..Default::default() };
view!(ui, theme, {
    <calendar label="Arrival" value={&mut day} options={options} />
    <calendar_range label="Trip" value={&mut trip} options={options} />
    <date_picker label="Arrival" value={&mut day} placeholder="Choose a day" options={options} />
    <date_range_picker label="Trip" value={&mut trip} placeholder="Choose dates" options={options} />
});
```

## Chat and voice input

These three controls require the default `cpui-05` feature. Recording requests
go through the host's existing consent flow before capture starts.
The host owns the draft, list of microphones and recording session. Give each
microphone a stable ID so that reordering or renaming a device preserves the
selection. Pass the current list every frame. On `MicStatus::Missing`, stop
capture and ask for a replacement. Reconnecting a device never starts recording.

```rust
let options = PromptInput {
    label: "Message", send: "Send", stop: "Stop",
    suggestions: &["Summarize", "Translate"], sending,
};
view!(ui, theme, {
    <mic_selector label="Microphone" placeholder="Choose a microphone"
        missing="Disconnected" selected={&mut selected} devices={&devices}
        on_response={|status| mic_status = status} />
    <speech_input state={speech} labels={labels} on_response={|event| audio = event} />
    <prompt_input draft={&mut draft} options={options} on_response={|event| request = event} />
});
```

Suggestions fill an empty draft and focus the editor. Enter adds a line.
The send button stays disabled during IME composition and for blank text.
Keep the draft while sending and clear it only after delivery succeeds.
`PromptAction::Stop` asks the host to cancel the request.

A press on Record returns `SpeechAction::Start`. Show tentative words with
`SpeechState::Listening`. On Finish, stop capture and switch to Processing
until the recognizer returns a final transcript. Review offers Play and Stop
for a short clip. Insert lets the host put the final text in the draft for
editing. On Cancel, stop playback or capture and discard late results for
that session. Use Failed for a retryable error and Unavailable when no input
device can be used. The showcase simulates these controls without audio.
