# Item lists and pinned status

Run `cargo run --locked --example items` for a synthetic 100-item collection.
The [example](../../examples/items.rs) shows how to handle every event.
The [module](../../src/item_list.rs) and the crate root export the same types.

Keep one `ItemList::default()` per list. Supply stable unique IDs, the
committed switch values and the selected ID. Put the list in a bounded
column above a sibling `StatusCard` under a stable `ui.key`. Leave a flexible
spacer between the compact trigger and the card. At 100% use 270 logical px,
230 below 960 and 70 below 680. Scale the available space and these widths
together. The settings rail retains its separate dimensions.

- Arrows, Home, End and Page Up/Down move focus. Enter or a click selects.
  Use `focus_row` to return to an item after navigating elsewhere.
- A switch sends one `Toggle` until `finish_toggle(id)`. Call it on success,
  rejection, cancellation or failure. Update the input value on success.
  After a dialog, call `focus_switch(id)` if the trigger should regain focus.
  Keep `busy` true for work started elsewhere. Validate pending operations
  and stale IDs in the application across all command sources.
- Set `toggle_disabled_reason` to a localized explanation to disable only
  the switch. Its reason is available in the row hint and switch description.
  Set `detail` to the short visible reason. It stays visible even if `busy`
  is also true. Tab skips disabled switches and `focus_switch` targets the row.
- Each row supplies its own `commands` slice. Omit unavailable actions so
  they have no menu entry or keyboard target. An empty slice keeps Reorder.
- Drag the name onto another name, or choose the reorder menu item or
  press Space. Use the arrow keys to preview, Enter to accept and Escape
  to cancel. On `Move`, remove the item by ID and insert it at `to`.
  Only the application changes the source order. It also owns the meaning,
  confirmation and undo policy of every menu command.
- `Open` requests the expanded list. Keep calling the list with `compact`
  set while folded. Supply a localized fallback for zero or unknown facts.
  Pass up to four facts in priority order. For a replacement state, change
  the title, fallback, alert border and action together. Reserve enough
  height for the card, including wrapped facts, outside any scroll area.

## Offscreen fixtures

Linux, CPUI 0.4.0 Offscreen at 1×, Dark Studio at 100%, system fonts via
`FontConfig::default()` with Noto Sans CJK JP installed. No bundled font.
These examples contain synthetic data only. To regenerate, set
`SEGAL_SHOTS` to an existing directory and run
`cargo test --locked --example items`.

![Four facts at 1000 × 620](four.png)
![Protected item with Duplicate but no Delete](protected.png)
![Read-only item with only Reorder](readonly.png)
![Disabled switch and its full reason](disabled.png)
![Long names and full hover text](hint.png)
![No facts at 820 × 620](empty.png)
![Compact rail at 640 × 620](compact.png)
![Replacement state in the reopened list](stopped.png)
![Keyboard move from first to second](moving.png)
