# Changelog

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
