# Presets, application policy and node graphs

Design proposal for [stage 2](generic-design-system.md) and the graph work
in [decision set 406](https://github.com/kein5/segal/pull/231). Examples
sketch proposed Rust APIs. The 0.1 candidate stays unchanged. “0.2” means
the generalization milestone here. If a breaking CPUI update takes a minor
release, move the work with its acceptance tests. Prototype graph components
privately before exporting them.

## People and acceptance targets

An independent developer wants to add a theme chooser to a settings window
and connect two cards in a diagram. They should need only Segal and the
matching CPUI, with their own strings and in-memory data. Prove this in a
fresh consumer before integrating a product screen.

An ASTAROT user returns to a saved workspace, needs to trace a connection,
change one endpoint and see why a choice is unavailable. They should keep
their preferences, recognize where the next key will act and recover from
a mistake without losing work. Test this separately with real host rules.

Set these desktop prototype targets before implementation. Count key presses
from focus on the first card in a two-card, one-port-each graph, with no
selection. Keep common edits within one short sequence.

| Task | Maximum | Sequence |
| --- | ---: | --- |
| Select the next card | 2 | Right, Space |
| Move the first card one step and commit | 3 | F2, Right, Enter |
| Connect the two ports | 3 | Enter, Space, Enter |
| Fit all, including from an empty viewport | 1 | Home |
| Abandon a preview | 1 | Escape |

Allow 25–400% editing zoom, with a separate whole-graph overview for larger
extents. Keep visible labels at least 12 logical px and desktop targets at
least 24 × 24 logical px after scaling. Require 4.5:1 text contrast, 3.5:1
field edges on fields and 3:1 for essential shapes, lines and focus against
adjacent colors after compositing. These are gates for the prototype.

## Part 1. A host can choose a theme without adopting a settings format

### Stable names and independent modes

Add the following in `themes`, re-export the types at the root and implement
the constructor on the existing `SegalTheme`. Keep the choice in host state
so existing theme literals still work.

```rust
enum PresetId { DarkPlum, Midnight, Lagoon, Forest, Rose, Graphite }
enum Mode { Dark, Light }
struct UnsupportedMode(Mode);

impl PresetId {
    const ALL: [Self; 6];
    const fn as_str(self) -> &'static str;
    fn parse(id: &str) -> Option<Self>;
}
impl Mode {
    const fn as_str(self) -> &'static str;
    fn parse(id: &str) -> Option<Self>;
    const fn is_supported(self) -> bool;
}
impl SegalTheme {
    fn new(id: PresetId, mode: Mode) -> Result<Self, UnsupportedMode>;
}
```

Both enums are closed, Copy, Eq, Debug and Hash. In declaration order,
`ALL` maps exactly to `dark_plum`, `midnight`, `lagoon`, `forest`, `rose`,
`graphite` from [the preset table](../src/themes.rs). Modes map to `dark`
and `light`. Match exact strings only. Localize display names outside the
crate. Never persist enum positions or derive mode from a name.

Dark always succeeds. Keep `default() == dark_studio()` in output and use
that path for DarkPlum in Dark. Until all six light palettes pass together,
hide Light and return `Err(UnsupportedMode(Mode::Light))` for explicit Light
requests. Provide a `mode()` getter on the error. Choose mode before the
dark default shortcut. Enabling Light changes support and palette resolution
only. Check the full six-by-two matrix including CPUI's dark classification.

### Read and write are separate operations

The host retains the original record, including absent and unknown fields.
Derive a display choice on read. Never serialize that choice back on load,
close, a system theme change or an unrelated settings save.

| Input | Display | Write policy |
| --- | --- | --- |
| Missing mode | Dark | Leave absent until a mode edit. |
| Known ID, even with malformed custom strings | Named preset in the resolved mode | Ignore both strings and preserve them. |
| Missing or unknown ID | `dark_plum` in the resolved mode | Preserve the original ID or absence. |
| Legacy `custom`, valid or malformed colors | Dark Studio with a host notice | Keep ID and both values until an explicit preset choice. |
| Unknown or unavailable mode | Dark with a host notice | Retain the requested mode for a future reader. |

Resolve mode first, then ID, with the legacy custom row overriding display.
A mode edit writes only mode. For custom, explain that a named preset must
be chosen first and disable mode editing. An explicit preset action writes
the chosen ID even if it equals the fallback. Only then may the host retire
custom fields. Preserve independent mode and unrelated keys. On write
failure retain the original record and show a retry action. Test round trips
with unknown fields, a mode-only edit and a failed save followed by reload.

```rust
// Before
let theme = SegalTheme::for_setting(id, base, accent);

// After, in the host. Keep the original record separately.
let preset = PresetId::parse(id).unwrap_or(PresetId::DarkPlum);
let requested = raw_mode.and_then(Mode::parse).unwrap_or(Mode::Dark);
let mode = if id == "custom" || !requested.is_supported() { Mode::Dark } else { requested };
let theme = SegalTheme::new(preset, mode)?
    .with_ui_scaling(percent).with_reduced_motion(reduced);
let cpui_theme = theme.to_cpui_theme();
```

Resolve system preference in the host. Install both themes in one frame
without recreating the application, resetting focus, changing graph state
or clearing the catalog's current example. Keep the old parser's validation
order intact for callers still using it.

### Categories and conversation

Add `SegalPalette::category(&self, index: usize) -> Option<cpui::Color>`.
Read indices 0 through 3 directly from `speaker_a` through `speaker_d` in
order, returning None otherwise. No duplicate mutable palette. The host
assigns stable indices and always shows names. For example, replace
`p.speaker_b` with `p.category(1).unwrap_or(p.text)`.

Add `conversation::bubble(ui: &mut Ui<'_>, theme: &SegalTheme, item: Bubble<'_>)`
returning unit. Re-export the function and these types at the root.

```rust
enum Align { Start, End, Fill }
struct Bubble<'a> {
    author: &'a str, timestamp: &'a str, body: &'a str,
    details: &'a [&'a str], align: Align, raised: bool,
}

// Before
message_bubble(ui, theme, name, time, original, translations, local);
// After, also the exact forwarding behavior of the old wrapper
bubble(ui, theme, Bubble {
    author: name, timestamp: time, body: original,
    details: translations, align: Align::Fill, raised: local,
});
```

Make the fields public. Fill retains the caller's column width and placement.
Start and End place a content-sized column at the corresponding inline edge,
capped at available width. Elevation is independent of alignment. Preserve
[metadata wrapping, spacing and type sizes](../src/conversation.rs), skip
blank details, and draw one separator only for nonempty details. Pass
`&[]` for none. Hosts supply formatted times, ordering, identity, history
and playback. Keep search, empty results, shortcuts, actions and scroller
follow behavior independent of the bubble.

### Migration inventory

Deprecate at the generalization milestone with replacement notes on defining
items, covering [all import paths](public-api-0.1.md). Keep behavior and
signatures through migration. Remove only just before 1.0, after at least
one release and after both consumers have moved.

| Deprecate | Replacement |
| --- | --- |
| `ThemeColors` (including DEFAULT, from_rgb, from_hex, for_setting, base, accent, base_hex, accent_hex), `ThemePreset`, `PRESETS`, `CUSTOM_PRESET`, `DEFAULT_PRESET` | Iterate `PresetId::ALL`, use parse/as_str and DarkPlum. Keep legacy RGB parsing in private fixture tests and data migration in the host. |
| `SegalPalette::from_colors`, `SegalTheme::from_colors`, `SegalTheme::for_setting` | Use `SegalTheme::new` and read its palette. |
| `SegalPalette::speaker_a` through `speaker_d` | Use category as above. |
| `message_bubble` | Forward to bubble as above. |
| `chosen_family`, `FontConfig::from_saved_family` | Host interprets empty/default sentinels, then calls `FontConfig::from_user_family`. |
| `FontStrategy::discover_bundled_in`, `fonts::BUNDLED_FONT_CANDIDATES` | Host supplies the ordered paths or embedded bytes. Preserve old search order and module-only constant during migration. |

Keep `SegalScale::new` for standalone ten-step scales. It does not choose a
theme. Before removal add read accessors for remaining palette fields, then
make storage private in the breaking cleanup. Audit literals, re-exports,
pattern matches and downstream builds with deprecation warnings denied.

```rust
// Replace from_saved_family(saved, built_in) and discover_bundled_in(dirs).
let family = if saved.trim() == built_in.trim() { "" } else { saved.trim() };
let source = path.map_or(FontStrategy::OsJapanese, |path|
    FontStrategy::FontFile { path, fallback_os: true });
let fonts = FontConfig::from_user_family(family).with_strategy(source);
```

The host owns keys, directory layout, candidate filenames, packaging and
localized copy. Segal keeps fallback, font projection and `packaged_font`
metadata. Treat its filename-derived family as a hint. Keep `restart_offer`
as a warning badge and button. The host decides whether to show it and what
a click does. Likewise supply `TitleBarConfig` and translated labels and
handle `TitleBarActions` in the host. No product strings or process control
in the new paths.

### Evidence required before migration

1. Freeze the same CPUI pin, fonts, renderer and target for old and new runs.
   Compare all six dark palettes token by token, including alpha, against
   [the original fixture](../tests/data/theme_tokens.txt) via the private
   key map. Keep the custom sweep, default shortcut and [role tests](../src/rules.rs).
   Compare every projected CPUI color and metric as well.
2. Render old and new settings, both bubble elevations, wrapped Japanese
   details and focused controls offscreen at 360 and 1024 logical px,
   100% and 200% UI scale, motion normal and reduced at rest. Require
   identical pixels on the same setup. Investigate each diff before changing
   a baseline. Test malformed named settings separately as an intentional
   parser change.
3. Build an external settings app, toggle a checkbox with Space and switch
   presets without losing its value. Repeat with mode when available.
   Test a temporary ASTAROT dependency override separately, including
   unchanged old calls and saved records. Keep the source switch separate
   from screen migrations.

## Part 2. A graph editor that requests edits

### Start with an independent diagram

A sketchbook has two index cards, each with one attachment point. The
author can link either way. The application can lock the drawing without
changing a port, a color or the editor. Here is the entire connection path
in one frame. The caller retains `state`, `edges` and its ID counter.

```rust
use segal_cpui::graph::*;

let a = Port::new(11, Side::Right, "Reference");
let b = Port::new(22, Side::Left, "Reference");
let oak = [a];
let birch = [b];
let cards = [
    Node::new(1, (40., 60.), "Oak", &oak),
    Node::new(2, (360., 60.), "Birch", &birch),
];
let view = Graph::new(&cards, &edges);
if let Some(request) = editor(ui, theme, &mut state, view, &labels) {
    let reply = match request.edit {
        Edit::Connect(first, second) if !locked => {
            edges.push(Edge::new(next_id, first, second));
            next_id += 1;
            Reply::Applied
        }
        Edit::Connect(..) => Reply::Rejected("Unlock the drawing to link cards"),
        _ => Reply::Rejected("This example only edits links"),
    };
    state.resolve(request.id, reply);
}
```

Start with an empty edge vector, counter 1, default state, unlocked and
host-supplied labels. This small example fixes card positions. The full
prototype also handles the other edits below. No registry, execution engine, settings file or product dependency is needed.

### Data and ownership contract

Propose a `graph` module. Constructors below take arguments in the order
shown. Use typed IDs internally. Node and Port constructors take u64 IDs,
and Edge takes a u64 ID and two PortId values. IDs are stable across frames and unique per kind across the
graph, including ports. Use finite f32 pairs in graph coordinates.

| Input or output | Contract |
| --- | --- |
| `Node(id, position, title, ports)` | Borrow title and ordered port slice. Position is the card's top left. Host order defines navigation and stacking, last on top. |
| `Port(id, side, label)` | Left or Right sets placement only. Keep slice order within each side. Include card and port names in the accessible label. |
| `Edge(id, first, second)` | Two port IDs in gesture order. Both endpoints must exist. Preserve parallel links and loops. |
| `Graph(nodes, edges)` | Borrow immutable slices for one frame. Index by ID. On duplicate IDs, nonfinite positions or dangling endpoints, disable edits and expose offending IDs through GraphState::errors(). |
| `Labels` | Host-localized Add, Connect, Move, Delete, Fit, zoom, pan, cancel, empty, busy and error text plus formatters for selection, endpoints, counts and percentage. |
| `GraphState` | One per editor. Own pan, zoom, focus target, single selection, transient preview, pending request and feedback. Default to origin, 100%, no selection and idle. |
| `editor(&mut Ui, &SegalTheme, &mut GraphState, Graph, &Labels) -> Option<Request>` | Draw the viewport, toolbar and accessible item list. Return at most one committed gesture per frame. The host owns the document. |

Use `Request { id: u64, edit: Edit }` with increasing IDs per state.
`Edit` has `Add(position)`, `Move(node, position)` (absolute),
`Connect(first, second)` and `Delete(Item)` where Item is Node or Edge
by ID. Add requests a location. The host picks content and IDs or opens a
chooser. The host can return `Reply::Cancelled` on dismissal. Preview
geometry and selection never mutate the input slices.

Allow one outstanding request. Show busy status, keep navigation available
and suppress further edits until `resolve(id, reply)`. Accept each ID once.
The host rechecks the current document before committing and supplies the
updated snapshot on the next frame for Applied. For Rejected, copy the
reason into visible, announced feedback and restore focus to the initiator.
Ignore stale replies. On external removal cancel affected previews, clear
missing selection and focus the next surviving item, then previous, then
Add. Replace state on document replacement and discard old callbacks.

### What stays in ASTAROT

| Host responsibility | Why Segal cannot decide it |
| --- | --- |
| Node catalog, names, parameters and inspectors | Only the application knows what a node does. |
| Port types, direction, compatibility, cardinality, cycles and duplicate policy | Even two ports on the same side may be legal in another editor. |
| Availability, permissions and localized rejection reasons | These depend on current product state and language. |
| Plan validation, routing, execution, scheduling and cancellation | Editing a visual connection grants no authority to run work. |
| Plugin discovery, configuration, credentials and runtime diagnostics | These require host services and trust decisions. |
| Document IDs, layout persistence, schema upgrades, undo and cascading deletion | The host must commit and recover an entire consistent document. |
| Product commands, history, translations and playback | Their ordering and side effects are specific to the application. |

### Layout, zoom and hit testing

Use a fixed, clipped viewport below a persistent action row. Wrap the row
at narrow widths and keep Add and Fit visible. Put the item list beside
the viewport, or behind a labeled toggle on narrow screens. In an empty
graph show Add at center, disable destructive actions and make Fit reset
the view. Distinguish loading and invalid data from an empty document.

Use [CPUI 0.4.0 Container](https://docs.rs/cpui/0.4.0/src/cpui/ui/container.rs.html)
on a plain stack. Its own clip stays fixed. Its children scale around the
content origin and then translate. Keep toolbar, feedback and menus outside.

```rust
ui.stack().fill().overflow_hidden()
    .scale(zoom).translate(pan.x, pan.y)
    .children(|ui| { /* absolutely positioned card bodies */ });
```

1. Measure each title and port row once per layout change using the current
   theme and fonts. Wrap long names and grow the card vertically. Derive
   anchors at the side edges and row centers from the same rectangles used
   for paint and input. Recompute incident lines during a move preview.
2. Place a viewport-sized, pointer-transparent CPUI canvas behind the stack.
   Draw polylines with Painter::line from each anchor via outward horizontal
   stubs and a joining segment. Offset parallel paths by stable edge order,
   route loops outside the card and show endpoint marks. Clip segments to
   the viewport. Paint cards above lines and a clipped interaction layer
   above cards for port targets, focus and previews.
3. In an unscaled parent, window point `s = origin + pan + zoom * world`.
   Paint the canvas at `s - origin`. Invert window pointers with
   `world = (s - origin - pan) / zoom`. CPUI response rectangles already
   use window logical units. Never apply display DPI again. For a scaled
   ancestor divide window deltas by its subtree scale first and account for
   CPUI's composed scale clamp (0.05–16). Prefer an unscaled viewport root.
4. For zoom around cursor or keyboard focus, recover its world point before
   changing zoom, then set `pan = s - origin - new_zoom * world`. Use
   ×1.25 and its reciprocal, clamped to 0.25–4. Pan by viewport deltas.
   Fit centers the union of cards and paths with 24 px padding. Guard zero
   available size. Below 25% show a read-only overview with a viewport
   outline and a return action. Keep editing available in the list.
5. Hit test visible ports, topmost cards, then nearest visible line within
   12 px, then background. Use distance to the painted segments, including
   zero-length ones. Resolve ambiguous hits through a named chooser. Never
   silently connect to the nearest port outside its target.

Keep strokes and handles in viewport units. If scaled labels would fall
below the floor, switch to silhouettes with a full-size focused label in
the interaction layer. If targets would overlap or clip below the floor,
replace direct hits there with a full-size chooser or the item list.
Expose all nodes, ports and edges in that list at every zoom, including
offscreen items. Use the same focus IDs and edit reducer in both views.
Keep the selected item in view on keyboard navigation. Check a known point
at origin (10,20), pan (30,-5), zoom 2 and world (8,9). Expect (56,33),
recover (8,9) and keep (56,33) fixed on zoom.

### Appearance and feedback

Use `canvas` for the workspace, `surface` for cards, `surface_elevated`
for hover and `text` for titles. Draw ordinary lines and outlined ports
with `secondary_text`. Use a check and `selected` header for selection,
a double stroke for a selected edge and a separate 2 px `focus` ring
with a 2 px canvas gap for the next keyboard action. Both can coexist.
A focused line gets a ring around its midpoint handle. Draw a dashed
preview with a named destination. Pair `state_failed` with a reason and
an error icon on rejection. Show disabled reasons in the list.

No new role proposed. Check actual adjacent pairs, including crossings
and selected plus focused states. Use a canvas halo to isolate a stroke
and fall back to tested `text` ink for essential marks. Block a failing
combination and record the pair before proposing a new role. Respect
`theme.motion.reduced` immediately, including mid-transition. Snap fit,
focus reveal and zoom to their final positions, disable inertia and pulses,
and keep drag tracking direct. Feedback survives without animation.

### One interaction model

Tab and Shift+Tab enter and leave the canvas as one stop. Give the toolbar
and list ordinary named controls. Expose current item, selection, operation
and rejection through accessible names, values and status text. Show key
hints beside actions. Consume keys only for the focused editor, after
dialogs, text editing and IME composition. Never bind a global Delete.

| State | Pointer | Keyboard |
| --- | --- | --- |
| Browse | Click card or line to select. Click background to clear. | Left/Right traverse cards, Up/Down traverse edges in host order. Space selects focused item. Enter on a card focuses its first port. |
| Place | Add places at viewport center or click a chosen location in placement mode. | Activate Add, use arrows to adjust center, Enter requests Add. |
| Move | Drag header past 4 px, release inside to request Move. | F2 on focused card begins preview. Arrows move 8 world units, Enter commits. |
| Ports | Click a port to start, then click a destination, or drag between ports. | Arrows cycle ports. Space sets the source and focuses the next port in document order. Arrows cycle all destinations including source. Enter requests Connect. |
| Remove | Select, then activate Delete. | Delete requests removal of the selected item only. Show its name and require host confirmation for cascading loss. |
| View | Drag background to pan. Zoom buttons anchor at center. | Home fits all. Page Up/Down zoom. Activate Pan, arrow by 32 px, Enter finishes. |

Show both endpoint names before commit. Empty ports leave focus on the
card with an explanation. Dropping on blank space cancels. For an illegal
pair the host rejects without replacing an existing link. To change an
endpoint, request the new connection first and let the host confirm any
replacement atomically. Otherwise remove the old edge explicitly.

Escape closes the innermost chooser first, then cancels an active gesture
and restores its starting geometry and focus. From port browsing it returns
to the card. At idle it clears selection, then passes to the host. Tab away,
lost window focus or lost capture cancels a preview. Ignore late releases.
After dispatch, Escape cannot undo a host commit. Treat a click and its
release as one activation, suppress repeats and coalesce a double activation
on the same target into one edit. Allow repeated navigation. Alternate Enter and Space
for connection steps because CPUI 0.4.0 exposes pressed editing keys
without a per-key repeat flag in Input::keys. Test held Enter
across state changes and a fast second Delete after a successful reply.

### Prototype gates before production

1. **Check the boundary.** Build the sketchbook outside both workspaces with
   only the paired crates. Replay 11 → 22 unlocked and locked. Expect the
   same request, then one edge versus zero and an announced reason. Reverse
   the gesture, allow a loop, then reject it by changing only host policy.
   Exercise add, move, delete and undo with an in-memory document. Inspect
   public signatures and dependencies for product types, keys or services.
   Repeat on an ASTAROT screen with its own validation. Any required product
   import or fork of the editor fails the boundary.
2. **Check mechanics.** Replay the key budgets above and pointer equivalents.
   Assert snapshots before and after cancel, duplicate input, stale replies,
   invalid IDs and removal during drag. Test crossing lines, zoom anchors,
   clipping, focus restoration and accessible bounds at 25, 100 and 400%,
   UI scaling 40, 100 and 200%, fractional DPI and both motion settings.
   Include long Japanese labels, a crowded graph and all available themes.
   Verify key repeat, capture loss and assistive announcements on the
   paired CPUI build. If raw input cannot distinguish repeats, require
   explicit confirmation for destructive edits and record the gap before
   shipping. Keep list controls usable without custom canvas hit testing.
3. **Observe uncoached use (DS-930 table 15).** Recruit five first-time
   users per host, at least two keyboard-only in each group. Start blank.
   Give only outcome cards, one at a time. Ask for two named cards, a link
   between them, removal of that link while keeping both cards, then a view
   showing all cards after the observer pans one offscreen. Repeat with
   a forbidden pair and an interrupted drag. Give no key names, gestures
   or hints beyond the UI. Record presses, wrong targets, assistance,
   recovery, final document and focus. Require at least four of five per
   group on each unaided task, all keyboard-only participants completing
   every task, and zero unintended commits or lost edits. Treat this as a
   formative gate. Fix failures and repeat with new participants before
   exposing the public API.
