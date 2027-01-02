# Changelog

## 0.7.2 - 2027-01-02

- Choose a dialog width and add an optional close button with `dialog_with`. Use `dialog_footer` to right-align actions below a separator. Both features are also available in `view!`.
- Add a hint to a collapsible section with `fold_with_hint` or the `hint` attribute on `<fold>`.
- Pointer and keyboard tooltips now share the same arrow and width limit. Badges and state chips use the same corner radius.

No breaking changes or migration steps are required when upgrading from 0.7.1.

## 0.7.1 - 2027-01-02

- Light themes now use stronger highlights for selected navigation items, list rows and tabs.
- CI now runs tests on macOS alongside Linux and Windows.

No API changes or migration steps are required when upgrading from 0.7.0.

## 0.7.0 - 2027-01-01

### Upgrading from 0.6

- `tooltip` now returns a builder. Existing calls that end in a semicolon still work. If a closure must return `()`, use `|ui| { tooltip(ui, theme, &button, "Archive"); }`. Set the side, alignment, delay or keyboard trigger on the builder, or supply custom content with `.children(...)`.
- [Retired four theme IDs](https://github.com/kein5/segal/issues/328). Update settings and showcase links from `lilac` to `indigo`, `lagoon` to `burgundy`, `midnight` to `nocturnal` and `rose` to `amber`. The old IDs now select Graphite.

### Controls and layouts

- Pick a day or a range with `calendar`, `calendar_range`, `date_picker` and `date_range_picker`.
- Use `page_header` for a title and actions that wrap on narrow screens, `card` for a panel with an internal heading and `vertical_separator` between panes. The templates show how to combine them.
- The default CPUI 0.5.0 feature adds `copy_button`, `labeled_separator`, `popconfirm`, `progress_ring`, `rating`, `statistic` and `timeline`. It also adds `prompt_input`, `speech_input` and `mic_selector`. The host application handles consent, recording and delivery. CPUI 0.4.1 through 0.4.3 remain available with `cpui-04` and default features disabled.
- Use 43 more existing controls in `view!`. The showcase now includes 74 examples, 61 with both function calls and declarative markup.
- All five spinner patterns follow the theme primary color. Override it with `spinner_with_color` or the `color` attribute in `view!`. Sliders, checkboxes and radio buttons now share that accent. Keycaps, neutral badges, status actions, disabled send buttons and selected tool icons have clearer outlines.

## 0.6.1 - 2027-01-01

- Row action menus now stay open until you release the pointer. During drag previews, the selection highlight stays on its row.
- Selection highlights move directly to their destination with `EaseOutQuint` over 200 ms by default. If you match every variant of `MotionCurve`, add a case for `MotionCurve::EaseOutQuint` before upgrading. Existing exhaustive matches otherwise fail to compile.
- Choose a spinner style with `spinner_with_pattern` or the spinner's `pattern` attribute in `view!`. `SpinnerPattern::Ring` draws a rotating arc that grows and shrinks.
- The glass theme now covers panels, cards, dialogs and pills. The showcase adds themed loading skeletons and restores syntax colors in Graphite.

## 0.6.0 - 2026-12-31

- Segal 0.6.0 reads four legacy theme IDs in settings and showcase links. Before upgrading to 0.7.0, replace `lilac` with `indigo`, `lagoon` with `burgundy`, `midnight` with `nocturnal` and `rose` with `amber`. Lilac changes from purple to indigo, Lagoon from teal to burgundy red and Rose from pink to amber orange. [Segal 0.7.0 will remove these four aliases](https://github.com/kein5/segal/issues/328).
- Segal now uses CPUI 0.5.0 by default. Apps on CPUI 0.4.1 or 0.4.2 can [disable default features and enable `cpui-04`](README.md#getting-started).
- Import `segal_cpui::cpui` to use the same CPUI types as Segal and its macros.
- Use CPUI 0.5's native tab scrolling to keep the selected tab in view.
- The `cpui-04` feature now also accepts CPUI 0.4.3. Existing 0.4.1 and 0.4.2 lockfiles still work.
- Align unlabeled switches at the end of rows with CPUI 0.5's centered track.

## 0.5.1 - 2026-12-29

- Add the compact controls used by ASTAROT in #276. Use `SegalTheme::to_settings_cpui_theme()` and `compact_field_row` for dense settings pages. The new helpers also cover primary actions, notifications, toasts, status banners and state chips.
- Draw compact node cards and drag previews with `paint_compact_card_frame` and `paint_compact_ghost_card`. Use `graph_ground()` for the canvas background and `PORT_IMAGE_COLOR` for image ports.
- Shorten the default normal transition from 220 ms to 200 ms. Use `SegalMotion::continuous_enabled` to pause continuous animation when the window loses focus or motion is disabled.

## 0.5.0 - 2026-12-29

- Add three light presets alongside the six dark presets. Diurnal keeps the saved ID `paper` from its earlier name, Paper. Tabloid and Papyrus are new presets. Graphite remains the default.
- Use `ThemeColors::with_light(true)` to build a light palette from custom colors and `is_light()` to check the mode.
- Warn at compile time when `view!` or `style!` uses a fixed Brand or Neutral step. Use a role such as `bg-surface` to follow the current theme.
- Render showcase previews in WebAssembly. Compare motion presets, browse the macro reference and switch between `view!` and function calls in 36 of the 48 component examples.

## 0.4.0 - 2026-12-28

Segal 0.4.0 targets CPUI 0.4.2 and supports dark mode only. Graphite remains the default theme, and Lilac remains available as a preset.

- **Compile-time declarative layer (`view!` and `style!`).** Add the zero-dependency `segal-cpui-macros` procedural macro crate (`macros/`) and re-export `view!` and `style!` from `segal_cpui` and `segal_cpui::declarative`. Supports tag-like nesting, Tailwind-style utility classes backed by `SegalTheme` tokens, Segal component tags (`<group>`, `<sidebar>`, `<sidebar_group>`, `<sidebar_group_rule>`, `<sidebar_item>`, `<sidebar_entry>`, `<tab_panel>`, `<dialog>`, `<setting_group>`, `<setting_row>`, `<setting_toggle_row>`, `<search_field>`, `<message_bubble>`, `<loading_readout>`, `<text_link>`, `<named_choice>`, `<working_field>`, `<flow>`, and more), and compile-time validation while keeping the existing imperative API permanently as the lower layer.
- **Breaking: `notification_button` disabled state.** `notification_button` adds a sixth parameter `disabled: bool`, disabling the button and dimming the unread dot with `disabled_opacity`.
- **Breaking: `TitleBarConfig::workspace_top_padding`.** `TitleBarConfig` adds `workspace_top_padding: f32`, growing the title bar and shifting content downward while keeping circular window button discs sized to `bar_height`.
- **Compact icon tool locking and `value_command`.** `IconTools` adds `lock(&mut self, locked: bool)` to disable tools and suppress hints while a dialog covers the screen, and adds `value_command` alongside `command_with_value`.
- **Item list locking, aligned padding, and inline confirmation.** `ItemList::align_marks` removes trailing row padding (`ROW_END`) and updates `item_name_room` accordingly; `ItemList::lock_switches` locks the entire row (collapsed open button, row button, menu button, hover/active/tooltip, context menu, and drag); `ItemConfirmation` and `ItemFace::confirmation` add inline confirmation controls in place of a row switch.
- **Showcase migration.** Migrate 23 showcase samples (`graph-canvas`, `sidebar-group`, and 21 additional component samples) to `view!` with byte-for-byte identical renders across all six presets.

## 0.3.1

- Relax the `unicode-segmentation` dependency requirement from `=1.13.3` to `^1.13.3` so downstream workspaces pinned to `1.13.3` or `1.14.0` (and other `1.x` releases) can resolve a single version alongside `segal-cpui`. Keep `cpui = "=0.4.2"` pinned.

## 0.3.0 - 2026-12-26

Segal 0.3.0 targets CPUI 0.4.2 and supports dark mode only. Graphite is now the default theme.

- **Unified `NodeCard` settings API on `CardSettingsLayout`.** `NodeCard::settings` now accepts `&[CardField]` and `NodeCard::show` passes `(&SegalTheme, CardSettingsLayout)` into a `CardSettingsLayout` container with `CardSettingsLayout::field_theme` applied (replacing the removed `card_body_height`, `CARD_ROW_HEIGHT`, `CARD_ROW_GAP` and `CARD_BODY_PAD`). `CardSettingsLayout` also implements `Default` for 100% graph-px measurement.
- **Tool strips and tool islands.** Add the `tool_strip` module (`ToolStrip::lower_left` with automatic column-to-row fallback in short viewports, `tool_island`, `island_command`, `island_cell` and `island_height`).
- **Node card redesign.** `node_card` (`NodeCard` and `paint_card_frame`) adopts the 40 px darker header band, 32 px foot with `ItemMark` and lower-right drawer handle (`card_drawer_handle`), vertical double-ring capsules for multi-input ports (`CardPortSpec::multi`), and drawer layout helpers (`CardSettingsLayout`, `CardField`, `CardFeedback`, `card_setting_row`, `card_stepper`, `card_value_row`, `card_settings_foot`, `card_status_way`, `paint_ghost_card`).
- **Floating tool strip styling in `tool_panel` and `command_with_value`.** `workspace::tool_panel` now renders as an elevated strip (`surface_elevated`) with tight square cells (`36 px` at 100% UI scaling, `32..=56 px`), adds `tool_panel_cell` and `tool_panel_divider`, and `IconTools::command_with_value` keeps a fixed square matching neighboring icon buttons while fitting its value text inside.
- **Title bar default style.** `TitleBarConfig` adds an optional decorative `icon`, `window_frame` omits the divider hairline beneath the bar so it blends into a sidebar below, and window buttons paint as circular discs within their rectangular hit targets.
- **Boxless status readout and restart offer.** `status_readout` and `restart_offer` now draw status text directly on the surrounding surface without a card or pill border, placing a warning triangle before `Warning` and `Failed` messages.
- **Switch size and settings rows.** `scaled_switch` now draws at 80% of CPUI's track size at 100% UI scaling (growing to 100% at 125%) while keeping a full hit target, and `SwitchOptions` adds `skip_tab`. `setting_toggle_row` and `setting_toggle_row_with_lead` now return `RowInteraction` for full-row switch clicks; `setting_row_trailing`, `setting_row_trailing_with_lead`, `setting_group_with_hint`, `setting_content_max_width`, `trailing_row_label_width`, `loading_readout`, `text_link` and `text_link_if` are added. `status_readout` now preserves keyboard focus and typing in fields below it when shown or hidden.
- **Tooltips and dialogs.** `SegalTheme::to_cpui_theme` lifts tooltips to `surface_elevated`, and `on_raised` (used by `dialog`) lifts them one step further to `secondary_hover`.
- **New modules.** Add `state_mark` (`ItemMark`, `mark_turn`, `paint_item_mark`, `paint_mark_in`), `point_menu` (`PointMenu`), `named_choice` (`named_choice`, `NamedOption`) and `working_field` (`working_field`, `FieldWork`).
- **Item list and compact controls.** `ItemList` adds `show_with_faces` (`ItemFace`, `ItemLine`), `align_marks`, `folded`, `lock_switches`, `has_keyboard`, `item_name_room`, animated selection and reorder slides, and keyboard-only focus rings. `IconTools` adds `told_command`, `repeat_command` and `drawn_toggle`. `step_meter` caps its height at 40 px, and indeterminate `progress` pauses when unfocused and redraws at 25 Hz.
- **Graphite is the default theme.** `SegalTheme::default()`, `ThemeColors::DEFAULT` and `DEFAULT_PRESET` now name it, and it comes first in `PRESETS`. An unknown preset or an invalid custom color in a saved setting shows it too.
- Dark Studio is now called Lilac. Its colors and its saved ID, `dark_plum`, stay the same, so a saved setting keeps its look. Use `SegalTheme::lilac()` to keep it as your application's theme. `dark_studio()`, `DARK_STUDIO_BRAND` and `DARK_STUDIO_NEUTRAL` still work and are deprecated.
- Show a preset's name with `ThemePreset::name`.
- Build a node graph screen from Segal's parts. The [guide](https://github.com/kein5/segal/blob/main/docs/node-graph/README.md) and the `graph` example show one.
- Pan and zoom over cards and wires with `GraphCanvas`. `GraphView` converts between graph and window coordinates.
- Show a node with a working switch and settings that fold with `NodeCard`.
- Name compact fields with `property_row` and step numbers with `NumberField`.
- Float tools over a canvas with `tool_panel`, and frame it with `bottom_bar` and `DetailPanel`.
- Search grouped actions with `CommandList`, which explains why an action is not available.
- Put an action beside a sidebar group's name with `sidebar_group_with_action`.
- Show a value that acts as a button with `IconTools::command_with_value`, and choose the side of the tooltips with `IconTools::finish_beside`.
- See what ran when with `Waterfall`: work, waits and estimates in lanes on one axis, with the time under the pointer. `waterfall_strip` draws the same in a row of a list.

## 0.1.0

Segal's first crate release targets CPUI 0.4.2 and supports dark mode only.

- Add a virtual item list with per-row menus, controlled switches with disabled reasons and reordering, and a persistent status card for wide and compact layouts.
- Use compact icon commands, zoom and notification controls, step indicators and resizable node cards.
- Center painted text on a line with `centered_line_top`, which reads the font's own line height. Node cards take the window's `FontSystem` for it and report the strip that resizes them as `CardHitZone::Resize`.
- Keep long names accessible with `compact_text::identifier_label_with_focus` when managing Tab order.
- Use responsive switch rows, full-row settings highlights and theme previews.
- Choose one of six dark themes or set the base and accent colors.
- Apply Segal typography, spacing and colors to CPUI widgets and responsive settings rows.
- Configure font fallback with system fonts or fonts supplied by the application.
- Sample eight motion presets with reduced-motion alternatives.
