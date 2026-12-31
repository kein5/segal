# Presets, application policy and node graphs

Design for [stage 2](generic-design-system.md) and the graph work
in [decision set 406](https://github.com/kein5/segal/pull/231). Sets 407 and
408 establish ownership and first-release commitments. Set 409 refines
the custom format and connection trial and adds shared interaction design.
The Rust signatures are sketches. Fix the comparison protocol before trials.
The 0.1 candidate stays unchanged. “0.2” and “0.3” identify milestones.
If a breaking CPUI update takes a minor release, move the work with its
acceptance tests. Prototype components privately before exporting them.

Winc is licensed under GPL-3.0-or-later. This design draws only on the
reported UX observations and patterns. We neither read nor imported its code.

The six presets and two modes below describe the original proposal.
The [current catalog](../src/themes.rs) has twelve presets, six dark and
six light. Each preset has one mode. Use `ALL_PRESETS` for the full list.
The original `PRESETS` array retains its nine entries.

## People and acceptance targets

An independent developer wants to add a theme chooser to a settings window
and connect two cards in a diagram. They should need only Segal and the
matching CPUI, with their own strings and in-memory data. Prove this in a
fresh consumer before integrating a product screen.

An ASTAROT user returns to a saved workspace, needs to trace a connection,
change one endpoint and see why a choice is unavailable. They should keep
their preferences, recognize where the next key will act and recover from
a mistake without losing work. Test this separately with real host rules.

Use these desktop prototype targets. Count key presses
from focus on the first card in a two-card, one-port-each graph, with no
selection. Keep common edits within one short sequence.

| Task | Maximum | Sequence |
| --- | ---: | --- |
| Select the next card | 2 | Right, Space |
| Move the first card one step and commit | 3 | F2, Right, Enter |
| Connect by cycling in this small fixture only | 3 | Enter, Space, Enter |
| Fit all, including from an empty viewport | 1 | Home |
| Abandon a preview | 1 | Escape |

Allow 25–400% editing zoom, with a separate whole-graph overview for larger
extents. Keep visible labels at least 12 logical px and desktop targets at
least 24 × 24 logical px after scaling. Require 4.5:1 text contrast, 3.5:1
field edges on fields and 3:1 for essential shapes, lines and focus against
adjacent colors after compositing. These are gates for the prototype.

## Part 1. A host can choose a theme without adopting a settings format

### Decision 1 (408 Q1, refined by 409 Q2). Presets and custom themes

**Adding a preset needs no saved-data migration.** Store a stable string
such as `indigo`, never an enum position. When an ID changes, keep the old
ID as a read alias. Indigo still accepts `dark_plum`. Older readers display an
unknown ID as their default and retain the original ID. They never write
the fallback to storage on load, close, system theme change or unrelated save.

Save one of two shapes. A preset follows the chosen mode. A custom theme
inherits a specific palette and stores only changed fills. For example,

```json
{"preset":"nocturnal","mode":"dark"}
```

```json
{"custom":{"source":{"id":"nocturnal","variant":"dark"},"overrides":{"surface":"#20304a"}}}
```

The source ID and variant together identify the starting palette even
after light palettes ship. Freeze that reference when creating the custom
theme. Only an explicit change of source can replace it. Custom has no
mode control, top-level mode field or response to system mode changes.
Removing a key restores inheritance. The host owns serialization. The
editor comes later. This supersedes the preset-only policy in the
[earlier plan](generic-design-system.md).

### Rust API sketch

Keep the choice in host state so existing theme literals still work.
Define the new types in `themes` and re-export them at the root.

```rust
enum ThemeChoice {
    Preset { id: PresetId, mode: Mode },
    Custom(ThemeDelta),
}
struct ThemeDelta {
    source: PaletteRef,
    overrides: std::collections::BTreeMap<Fill, [u8; 3]>,
}
struct PaletteRef { id: PresetId, variant: Mode }
#[non_exhaustive]
enum Fill { Canvas, Surface, SurfaceElevated, Primary, Selected }
impl ThemeDelta {
    fn new(source: PaletteRef) -> Self;
    fn set(&mut self, role: Fill, rgb: [u8; 3]);
}
#[non_exhaustive]
enum PresetId { Graphite, Amber, Nocturnal, Forest, Indigo, Burgundy }
enum Mode { Dark, Light }
struct UnsupportedMode(Mode);

impl PresetId {
    const ALL: &'static [Self];
    const fn as_str(self) -> &'static str;
    fn parse(id: &str) -> Option<Self>;
}
impl Mode {
    const fn as_str(self) -> &'static str;
    fn parse(id: &str) -> Option<Self>;
    const fn is_supported(self) -> bool;
}
impl SegalTheme {
    fn new(choice: ThemeChoice) -> Result<Self, UnsupportedMode>;
    fn resolve(choice: ThemeChoice) -> Result<(Self, Vec<RoleWarning>), UnsupportedMode>;
    fn legacy_colors(pair: ThemeColors) -> Self;
}
```

PresetId and Mode implement Copy, Eq, Debug and Hash. Initially
`ALL` maps in order to `graphite`, `amber`, `nocturnal`, `forest`,
`indigo`, `burgundy` from [the preset table](../src/themes.rs). Modes map to `dark`
and `light`. Match exact strings only. Localize display names in the host.

**Rust compatibility is separate.** The [current lookup](../src/themes.rs)
compares string IDs and returns the default colors for an unknown ID.
Only the host can preserve the original string. The public `PRESETS` array
includes its length in its type. Keep the array length and its [historical fixture](../tests/data/theme_tokens.txt)
unchanged during migration. Add new presets to the slice-backed catalog
behind `PresetId::ALL` and test their IDs and colors separately.

Mark `PresetId` as `#[non_exhaustive]` from its first release. Downstream
matches must include a fallback arm, so adding a variant keeps those
matches valid. Check downstream builds against the
[public API policy](generic-design-system.md#release-and-first-use).
Changing the legacy array length or breaking exhaustive matches requires
a new minor before 1.0 or a new major afterward.

Use the existing two-color derivation internally for dark presets. They
always succeed. Graphite in Dark equals `default()`, and Indigo in Dark uses
the colors of the `indigo` preset.
For preset requests the sketch keeps `UnsupportedMode` with a `mode()`
getter. Hide Light and return `Err(UnsupportedMode(Mode::Light))` on explicit
Light requests until all launch presets pass together. Test both modes of
each preset including CPUI's dark classification as the catalog grows.

### Resolve one role at a time

The five initial keys are `canvas`, `surface`, `surface_elevated`, `primary`
and `selected`. Use opaque sRGB `#rrggbb`. These are existing semantic fills,
independent of fixture keys and scale positions. Keep state colors and
foregrounds under Segal's control. Apply valid changes in the order above
to a resolved source palette. Inherit omitted roles. Start from a fresh
source on each edit so file order and edit history cannot affect output.

1. Try each requested fill unchanged. Check all actual foreground/background
   pairs after blending and [CPUI projection](../src/tokens.rs). Include
   text, secondary text, descriptions, status and category labels on their
   grounds, selection text, bubble details, and `on_primary` across normal,
   hover and pressed fills. Include disabled explanations and panel counts.
2. Keep passing ink. For each failing foreground search both lighter and
   darker OKLCH tones at its hue, reducing chroma into gamut and including black
   and white. Pick the nearest passing lightness (darker on ties), testing
   rounded bytes against **every** fill sharing that ink. Require 4.5:1 for
   text, 3.5:1 for field edges on fields and 3:1 for focus, ports, lines and
   essential outlines against adjacent colors. Apply the same search to
   machine-owned edges and focus. Preserve category swatches and fixed
   status hues. If a label would fail, use passing body ink beside the
   original mark and check the mark against its ground. Recheck the full
   set after projection.
3. If no common ink or edge passes, roll back only this fill and its derived
   changes to the last passing palette, report the role and failed pair,
   and continue. Never persist derived ink or silently change a requested
   value. Attach diagnostics to the role via a resolver returning the theme
   and warnings. Keep `new` as the theme-only convenience path. A broken
   source palette itself fails the preset release gate.

### Read and write are separate operations

Keep the raw record alongside the typed display choice. The host decodes
each key independently, collects notices and patches only explicit edits.
Never normalize on load, close, system changes or unrelated saves.

| Input | Display | Write policy |
| --- | --- | --- |
| Known preset, even with stray invalid legacy colors | Named palette, missing mode means Dark | A mode edit patches only mode. Leave absent fields absent otherwise. |
| Unknown or missing preset ID | `graphite` in the resolved mode | Preserve the ID or absence even on mode edits. |
| Unknown or unavailable preset mode | Dark with notice | Keep the raw mode until explicitly changed. |
| Custom with unknown source ID | Start from `graphite` in the referenced variant and apply valid overrides | Keep the unknown string even when another role changes. |
| Missing source or unavailable variant | Use Graphite for a missing source, otherwise the source's dark variant, with notice | Preserve the raw reference. Retry it when supported. |
| Unknown role or malformed value | Ignore that entry, inherit its fill where applicable and identify the key. Other valid changes still apply. | Preserve the raw entry until explicitly replaced or removed. |
| Empty overrides | Show the source unchanged, still custom | Keep the empty map and ignore mode edits. |
| Valid old `custom` with `base` and `accent` | Use the exact legacy two-color renderer | Keep both strings untouched. On explicit custom edit preview the conversion below and save only on confirmation. |
| Missing or damaged legacy color | Graphite with notice | Keep the damaged record for recovery. |

The legacy `base` is an RGB seed. It never identifies a preset. On the
first explicit conversion, start from Indigo/Dark, compare the old
rendered palette's five editable fills to that source and keep only
differences. Apply the edit, run the contrast checks and show any changes
to inherited scales, derived ink or rejected fills before confirmation.
This conversion can change appearance. Cancel or failed writes preserve
the old record and rendering. A successful replacement writes the delta
atomically. An explicit preset selection instead writes its ID and mode.
On later edits remove a known override when reset to its actual source.
Never prune against a fallback for an unresolved source.

```rust
// Before
let theme = SegalTheme::for_setting(id, base, accent);

// After. The host keeps the raw data, resolves unknown references using
// the table and supplies validated entries. The legacy path is read-only.
enum Saved<'a> {
    Preset(PresetId, Mode),
    Delta(PaletteRef, &'a [(Fill, [u8; 3])]),
    Legacy(&'a str, &'a str),
}
let theme = match saved {
    Saved::Preset(id, mode) => SegalTheme::new(ThemeChoice::Preset { id, mode })?,
    Saved::Delta(source, entries) => {
        let mut delta = ThemeDelta::new(source);
        for &(role, rgb) in entries {
            delta.set(role, rgb);
        }
        let (theme, warnings) = SegalTheme::resolve(ThemeChoice::Custom(delta))?;
        for warning in warnings { notice(&format_warning(warning)); }
        theme
    }
    Saved::Legacy(base, accent) => match ThemeColors::from_hex(base, accent) {
        Some(pair) => SegalTheme::legacy_colors(pair),
        None => {
            notice("Incomplete or invalid colors");
            SegalTheme::default()
        }
    },
};
let theme = theme.with_ui_scaling(percent).with_reduced_motion(reduced);
let cpui_theme = theme.to_cpui_theme();
```

Use Copy and Ord for Fill. Give PaletteRef public fields. RoleWarning
identifies the fill, foreground, ground and measured ratio. The host
formats warnings for its notice sink. The legacy adapter recognizes the old
`custom` marker before preset lookup. Keep the old parser's validation order
for existing callers. Install both themes in one frame without recreating
the application, resetting focus, changing graph state or clearing the
catalog's current example.

### Decision 2 (408 Q2). Preserve the four category colors

Add `SegalPalette::category(&self, index: usize) -> Option<cpui::Color>`.
Read indices 0 through 3 directly from `speaker_a` through `speaker_d` in
order, returning None otherwise. No duplicate mutable palette. The host
assigns stable indices and always shows names. For example, replace
`p.speaker_b` with `p.category(1).unwrap_or(p.text)`.

Deprecate all four speaker fields at generalization. Keep their exact colors.

### Conversation API sketch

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
| `ThemePreset`, `PRESETS`, `DEFAULT_PRESET` | Iterate `PresetId::ALL`, use parse/as_str and Graphite. |
| `CUSTOM_PRESET`, `ThemeColors::for_setting`, `SegalTheme::for_setting` | Decode legacy records in the host as above. New custom writes use source plus overrides. |
| `SegalPalette::from_colors`, `SegalTheme::from_colors` | Use the compatibility renderer `SegalTheme::legacy_colors(pair)` for old seeds and read its palette. For new choices resolve a ThemeDelta as above. |
| `SegalPalette::speaker_a` through `speaker_d` | Use category as above. |
| `message_bubble` | Forward to bubble as above. |
| `chosen_family`, `FontConfig::from_saved_family` | Host interprets empty/default sentinels, then calls `FontConfig::from_user_family`. |
| `FontStrategy::discover_bundled_in`, `fonts::BUNDLED_FONT_CANDIDATES` | Host supplies the ordered paths or embedded bytes. Preserve old search order and module-only constant during migration. |

Keep `ThemeColors` for legacy decoding, including DEFAULT, from_rgb,
from_hex, base, accent, base_hex and accent_hex. Only its settings parser
is deprecated. Keep `SegalScale::new` for standalone ten-step scales.
Before removal add read accessors for remaining palette fields, then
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

### Settings and Reset (409 Q4, timing only)

When ASTAROT builds its graph-centered settings screen (target 0.10.0),
the host will own the settings schema and save only differences from
defaults, as with inherited theme values. Segal will expose a changed
indicator and a subdued Reset action only on changed rows. This is a
record for that milestone, outside the current acceptance tests.

### Density tokens (409 Q5)

Choose density by surface role. Standard keeps the existing shadcn/ui
settings geometry and every current token and pixel. Compact lets people
scan more entries in new floating panels and lists without tightening
settings. Existing screens retain Standard, including embedded settings
controls. A host may opt a compact surface back into Standard locally.
There is no global user preference or compact override for settings.

Expose `Density::{Standard, Compact}` through a scoped layout helper so
existing theme literals stay valid. Only preferred row height, padding
and gaps change. As a starting point use three quarters of their nominal
values for Compact. Keep typography, colors, radii and motion unchanged.
Choose nominal density first, apply the clamped `with_ui_scaling` factor
once, then enforce minima. Never multiply already scaled spacing again.

For new panels, lists and graph controls in either density, grow rows or
wrap before violating 12 logical px labels or 24 × 24 desktop targets.
The [current typography scaler](../src/tokens.rs) allows descriptions as
small as 10 px. Enforce the higher floor locally on new surfaces to avoid
changing existing Standard screens. Compare old and Standard captures
pixel for pixel and measure new targets at 40%, 100% and 200% in both
densities, including wrapped Japanese names.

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
4. Round-trip a valid old pair with exactly the old palette. Cancel the
   first conversion, then confirm one and reload the sparse delta. Test
   bad legacy strings, one malformed override beside a valid one, an unknown
   key, an empty custom map and a future source ID. Recover the future ID
   in a newer reader. Save unrelated settings and simulate write failure
   for every case. Compare raw fields including absence. Change only mode
   on an unknown preset and verify mode events leave custom data unchanged.
5. Exercise extreme black and white fills and incompatible shared grounds.
   Check each contrast gate, role-specific warning, unaffected valid fill
   and original stored value. Compare category indices 0–3 with the original
   four fields on each preset, a legacy pair and a delta. Expect None at
   4 and usize::MAX.

## Part 2. A graph editor that requests edits

### Decision 3 (407 Q3). Segal navigates and the host edits

Segal draws a borrowed graph, pans, zooms and moves focus. It uses existing
color roles, provides a separate screen-reader-accessible list and switches
to a separate overview when the whole graph cannot fit at editing zoom.
The host accepts or rejects each edit and owns validation, mutation,
persistence, undo and execution.

Legal connections, save formats and the unit of undo vary by application.
Choosing any of them in Segal could prevent another application from using
the component. This costs each host more code. To cover that cost we will
provide a complete independent example alongside the minimal sketch below.
It will implement Add, Move, Connect and Delete on an in-memory document,
show and announce rejection reasons, and undo accepted edits. A rejected
edit must leave both the document and undo history unchanged.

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
prototype also handles the other edits below. The standalone editor
requires no command registry, execution engine, settings file or product
dependency. Hosts can route actions directly through its request API.

### Data and ownership contract

The API sketch uses a `graph` module. Constructors take arguments in the order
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

### Command registration and floating panels (409 Q1)

Build both at the graph milestone (target 0.3). CPUI supplies controls,
focus and accessibility. A set of controls alone cannot keep labels,
availability and keyboard behavior consistent across entry points. Segal
shares that interaction layer. The existing [settings command](../src/widgets.rs)
selects a page and remains usable without adopting this layer.

Register each command once per host in a `CommandRegistry`. A descriptor
holds a stable ID, localized name, aliases, optional binding and host
availability (enabled or disabled with a reason). Reject duplicate IDs and
suppress conflicting bindings and report them to the host. Menus, shortcuts,
palette rows and buttons reference the same ID. Show one uniform list
regardless of origin. Every activation returns an ID to the host, which
rechecks permission and owns all effects. Direct and registered graph
actions share one request path and the same pending guard.

Keep disabled features discoverable with subdued readable labels, a
disabled state and visible, announced reason. Allow inspection but never
dispatch. Match trimmed, case-folded text by exact label, prefix, then
fuzzy subsequence. Break ties by shorter label then stable ID. Rank alias
hits within their match class after label hits. Verify that searching
“save” puts Save above Save Project As and both above fuzzy matches.
The reported Winc search ranked Save Project As above an exact Save hit.

Use one `FloatingPanel<Id>` over the window, outside the clipped graph.
The host supplies a title, rows (ID, label, availability), scope reason
and optional preview. Segal owns query, active ID, scroll offset, result
count and return focus. It emits highlight, choose and back events.
The panel also works with plain host rows without a command registry.
For a registered action, `CommandRegistry::activate(id)` returns an
optional command ID. The host opens the appropriate panel. A
`PanelEvent<Id>` carries `Highlight(Id)`, `Choose(Id)` or `Back`.
Use the same renderer for both flows. Only the host interprets row IDs.

| First use | Rows and count | Preview and handoff |
| --- | --- | --- |
| Add node | Host catalog filtered by name, with matching count | Preview the highlighted kind. Return its ID to the host handling the pending Add. Cancel resolves that request as Cancelled. |
| Find connection | Host port IDs and names with a count at each stage, first outputs then eligible inputs | Outline the active port on the graph. Only the final choice submits Connect through the editor's request path. |

Focus the labeled query on open. Keep a list with an accessible active
option. Up/Down move the highlight and scroll it into view. Enter chooses
an enabled item. Tab and Shift+Tab move within the panel's controls.
Show the matching count beside a quiet scope explanation, for example
“3 of 12 · compatible with A”. Announce the stage, count, scope, active
name, position and disabled reason through CPUI accessibility. At zero
show the reason and a clear-query action. Enter does nothing. If clearing
still leaves zero, offer Back. On narrow panels wrap labels and move or
omit the optional preview before truncating names.

Route input to the IME first. During composition leave arrows, Enter and
Escape to it. Update results on committed text. Consume the commit event
even when it ends composition in that frame. Never forward a panel key to
the canvas. Escape pops one stage with its previous query and highlight,
or closes the first stage. On close restore the invoking control or the
editor's surviving focus fallback. Loss of window focus cancels the preview.
Discard stale row IDs on refresh and require a fresh choice if the active
row disappeared. Test both uses with pointer, keyboard, Japanese IME,
a screen reader, no results, disabled rows and a removed invoker.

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

Use the existing roles only. Check actual adjacent pairs, including crossings
and selected plus focused states. Use a canvas halo to isolate a stroke
and fall back to tested `text` ink for essential marks. Block a failing
combination and record the pair for correction. Respect
`theme.motion.reduced` immediately, including mid-transition. Snap fit,
focus reveal and zoom to their final positions, disable inertia and pulses,
and keep drag tracking direct. Feedback survives without animation.

### Decision 4 (408 Q3). Keyboard connections ship in the first graph release

**Keyboard connection and cancellation ship in the first release.**
Set 409 Q3 requires two prototypes before choosing the entry points.
Both produce the same `Edit::Connect`. Neither requires an upstream change.

- **Cycle.** Keep the 408 sequence **Enter → Space → Enter**. Enter focuses
  the first port, Space sets the source and Enter requests the connection.
  Arrows cycle through ports. CPUI 0.4.0 exposes no repeat flag in
  `Input::keys`. Alternating keys prevents a held key advancing the next step.
- **Search.** Open Find connection, filter host-supplied outputs by name,
  then choose one. Ask the host for compatible inputs for that source and
  document revision. Omit incompatible ports entirely. Side and label
  never imply type. Show the count and host's filter reason in both stages.
  Highlight the active port on the graph with a focus outline and name.
  Escape from inputs returns to outputs, then closes. Revalidate on submit.
  Keep disabled commands visible even though incompatible ports are absent.

In search, consume each stage's Enter once. Require a new selection gesture
(typing, arrow navigation or click) before accepting Enter in the next
stage. Provide a way to select the sole row with Down. Test held Enter,
IME commit plus Enter and repeated submission. One composition commit
must cause zero edits. One deliberate final choice must cause one request.

The following canvas bindings describe the cycling prototype.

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

Escape returns one panel stage per press. On the canvas it cancels a gesture
and restores its starting geometry and focus. From port browsing it returns
to the card. At idle it clears selection, then passes to the host. Tab away,
lost window focus or lost capture cancels a preview. Ignore late releases.
After dispatch, Escape cannot undo a host commit. Treat a click and its
release as one activation, suppress repeats and coalesce a double activation
on the same target into one edit. Allow repeated navigation. Test held
Enter and Space across state changes and a fast second Delete after a
successful reply.

### Connection trial protocol (409 Q3)

Freeze this protocol before testing. Use the same named output and input task for both methods on each fixture.
Start with the canvas focused on the first card, idle, no query or
selection. In the search trial F3 opens the panel. Reset the camera,
document, focus and query before each run. Give equal practice, then
counterbalance method order across ten users. Run near and far targets
in both orders. Use identical labels, port order and host rules per pair.

| Fixture | Cards × ports per card | Target placement |
| --- | --- | --- |
| Small | 2 × 1 | First output to the only input. The three-key ceiling applies only to cycling here. |
| Medium | 8 × 4 | First and last eligible inputs, with two outputs and two inputs per card. |
| Crowded | 32 × 12 | Six outputs and six inputs per card, repeated prefixes, offscreen targets and incompatible neighbors. |

Use one fixed pair in Small. In the larger fixtures use the first output
for near and the last output for far. Freeze target IDs and compatible
sets before trials. Repeat the paired tasks with Latin and Japanese names.
Count physical key presses from the first action through the correct
accepted link, including opening, modifiers, query, IME conversion,
navigation, corrections and retries. Use an observer's physical press
count because CPUI cannot separate auto-repeat. Compare against the
editor's event count in a separate held-key test.
Stop at 120 seconds and record incomplete trials. Keep wrong endpoint
selections, cancellations, unintended commits and completion counts per
method, fixture and language. Record counts only, without capturing text.

Compare median paired key-count differences on completed pairs per size
and language. Report raw counts and incomplete pairs alongside medians.
Prefer fewer presses only with no extra wrong selections or cancellations,
no lower completion and zero unintended commits. Treat ties, conflicting
language results or worse safeguards as inconclusive. A split by size
can justify keeping both, for example cycling on small graphs and search
on crowded ones. The prototype owner returns the numbers, failures and
recommendation to the project owner for a recorded decision before
choosing one or both. The prototype itself does not select a winner.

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
   Hold each activation key across state changes and count requests
   (at most one per gesture). Lose capture mid-drag and release (zero
   commits). With a screen reader, verify both endpoint names, the result
   and any rejection reason. Decide whether CPUI needs upstream work only
   after reproducing any remaining gap on the paired build. If raw input
   cannot distinguish repeats, require explicit confirmation for destructive
   edits and record the gap before shipping. Keep list controls usable
   without custom canvas hit testing.
3. **Observe uncoached use (DS-930 table 15).** Recruit five first-time
   users per host, at least two keyboard-only in each group. Start blank.
   Give only outcome cards, one at a time. Ask for two named cards, a link
   between them, removal of that link while keeping both cards, then a view
   showing all cards after the observer pans one offscreen. Repeat with
   a host-rejected compatible pair and an interrupted drag. Give no key
   names, gestures or hints beyond the UI. Record presses, wrong targets,
   assistance, recovery, final document and focus. Require at least four of five per
   group on each unaided task, all keyboard-only participants completing
   every task, and zero unintended commits or lost edits. Treat this as a
   formative gate. Fix failures and repeat with new participants before
   exposing the public API.
