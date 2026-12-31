# Node graph screens

Run `cargo run --locked --example graph` for a made-up photo pipeline. Its
[source](../../examples/graph.rs) uses Segal and CPUI parts only. It holds the
graph, the rules for connections and the undo history, because Segal has none
of these.

## Parts of the screen

| On the screen | Segal part | Module |
| --- | --- | --- |
| Ground, grid, wires, pan and zoom | `GraphCanvas`, `GraphView`, `Wire` | [graph_canvas](../../src/graph_canvas.rs) |
| Card with a switch and settings that fold | `NodeCard`, `CardSettingsLayout`, `card_setting_row`, `card_stepper`, `card_value_row`, `card_settings_foot` | [node_card](../../src/node_card.rs) |
| A named field in a panel | `property_row`, `NumberField`, or any CPUI field | [property](../../src/property.rs) |
| Tools floating over the canvas | `tool_panel` with `IconTools` | [workspace](../../src/workspace.rs), [compact_controls](../../src/compact_controls.rs) |
| List of workflows | `sidebar`, `sidebar_group_with_action`, `sidebar_entry` | [widgets](../../src/widgets.rs) |
| Long list with switches and row menus | `ItemList` ([guide](../item-list/README.md)) | [item_list](../../src/item_list.rs) |
| Bar with the state of a run and its button | `bottom_bar` | [workspace](../../src/workspace.rs) |
| Details of the selected node | `DetailPanel` | [workspace](../../src/workspace.rs) |
| Search for a node to add | `CommandList` in a `dialog` | [command_list](../../src/command_list.rs) |
| Question before a connected node is deleted | `confirm_dialog` | [widgets](../../src/widgets.rs) |

## Put a graph together

- Keep one `GraphView` per graph. `GraphCanvas::show` changes it when the user
  pans or zooms. Declare the cards in its closure, at graph coordinates.
- Place each `NodeCard` at `x - PORT_OVERHANG`, because its canvas also holds
  the ports. `port_center_at` gives the ends of the wires.
- `card_height` plus `CardSettingsLayout::height` is the height of a card before
  it is drawn. Showing the settings moves no port.
- Card geometry is in graph px and ignores the theme's UI scaling. Start the
  view at the user's scaling, so 200% is a zoom of 2, and divide by it before
  you show a percentage. Menus and tooltips then open at the usual size.
- Below about 75% the text of a card is hard to read. Turn `show_detail` off
  there. The card keeps its size and shows bars in place of its settings.
- Read a press from `NodeCardResponse::zone` and start a drag on
  `CardHitZone::Port`, `Resize` or the rest of the card. The example waits for
  4 px of movement, lets Escape cancel and records undo once per drag.
- Use `GraphCanvasResponse::double_clicked` to open a menu at the pointer.
  `Response::double_clicked` also counts a first click that closed a dialog.
- Pass a reason to `IconTools::command` or `CommandItem::unavailable` when an
  action is not possible. The control stays in place and says why.

| Input on the canvas | Result |
| --- | --- |
| Drag the ground, or drag with the middle button | Pan |
| Wheel, Ctrl and wheel, pinch | Zoom around the pointer |
| Two-finger scroll | Pan |
| Arrow keys | Pan by 32 px |
| Page Up and Page Down | Zoom by 1.25 |
| Home | Fit the content |

Zoom goes from 25% to 400%. Tab goes through each card and then its controls.
The example adds arrow keys to move a card, Enter for its details and Delete.
Without a pointer, connect an input from the list in the details.

## Not covered yet

The [graph design](../generic-api-and-node-graph.md) goes further than these
parts. There is no multiple selection, no minimap or view below 25%, no
automatic layout and no command registry. The two trials for connecting from
the keyboard have not been run, so the details panel is the only way for now.

## Offscreen fixtures

CI uses CPUI 0.5.0 Offscreen on Linux x86-64 at 1×, Graphite with reduced motion,
1600 × 900 at 100% UI scaling unless the caption says otherwise. The images use
the [font the showcase embeds](../../assets/showcase-jp.otf). They show the
software renderer and no real window. To regenerate them, run
`SEGAL_SHOTS=docs/node-graph cargo test --locked --example graph` from the
repository root. [CI draws them again](../development.md#committed-images-stay-current)
and fails when a committed file differs.

![The whole screen at 100%](screen.png)
![A wire held over a port that cannot take it. Ports that can are brighter.](connecting.png)
![Search for a node to add](add.png)
![Question before a node with three connections is deleted](delete.png)
![A run in progress](running.png)
![The canvas at 41%, with cards that leave out their text](overview.png)
![UI scaling at 200%](scaled.png)
![820 × 620, with an icon rail and the details over the canvas](narrow.png)
![An empty workflow at 820 × 620](empty.png)
