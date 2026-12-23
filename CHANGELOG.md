# Changelog

## Unreleased

- **Graphite is the default theme.** `SegalTheme::default()`, `ThemeColors::DEFAULT` and `DEFAULT_PRESET` now name it, and it comes first in `PRESETS`. An unknown preset or an invalid custom color in a saved setting shows it too.
- Dark Studio is now called Lilac. Its colors and its saved ID, `dark_plum`, stay the same, so a saved setting keeps its look. Use `SegalTheme::lilac()` to keep it as your application's theme. `dark_studio()`, `DARK_STUDIO_BRAND` and `DARK_STUDIO_NEUTRAL` still work and are deprecated.
- Show a preset's name with `ThemePreset::name`.
- Build a node graph screen from Segal's parts. The [guide](https://github.com/kein5/segal/blob/main/docs/node-graph/README.md) and the `graph` example show one.
- Pan and zoom over cards and wires with `GraphCanvas`. `GraphView` converts between graph and window coordinates.
- Show a node with a working switch and settings that fold with `NodeCard`. `paint_card_frame` draws the same pixels as before.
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
