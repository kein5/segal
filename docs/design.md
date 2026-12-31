# SEGAL design

## Naming

SEGAL is a recursive acronym for **Segal's Engine Generating Accessible Looks**.

The name also belongs to a demon. In the *Grimorium Verum*, Segal is the tenth
of the eighteen spirits under Duke Syrach, and his office is to make prodigies
and chimeras appear. A design system could ask for a worse job description. The
eleventh spirit is Hicpacth, which is also the codename of ASTAROT Avatar Link,
so the two projects were neighbours long before either existed.

The spelling keeps good company in Hebrew as well. *Sigal* is a violet, *sagol*
is purple, *segalgal* is lavender, and *segula* is a treasured possession.
*Segol*, which the Latin tradition also uses for the demon, is a vowel mark said
to take its name from a cluster of grapes. These words do not share one origin,
and we would like to claim we planned all of it anyway.

## Components and motion

Decision of 2026-12-16. Expand SEGAL's component and animation library using
[shadcn/ui](https://ui.shadcn.com/docs/components) as the reference for appearance,
composition and interaction. Start with concrete ASTAROT tasks. Keep CPUI in charge
of input, focus and accessibility primitives. Add a SEGAL component where a screen
needs shared layout, semantic colors, behavior or motion.

For cross-cutting token usage, state handling, density, motion, Japanese copy
and external design-system reference boundaries, see
[design-guidelines.md](design-guidelines.md).

Preserve the [color rules](../README.md), including 4.5:1 text contrast against
the actual fill, existing tokens, reduced motion and compatibility with callers.
Record conflicts in the PR for a decision before adopting the conflicting treatment.
Reserve circular actions for compact icons with an accessible name, including title bar window
buttons painted as discs inside their rectangular hit targets. Use a regular rounded button for
visible text.

### Component inventory

Snapshot of the [component index](https://ui.shadcn.com/docs/components) against
SEGAL at `c618729` and CPUI 0.3.0. Each name appears once. A match identifies
the closest usable building block. It does not promise every web variant.

| Coverage | shadcn/ui entries | SEGAL or CPUI starting point |
| --- | --- | --- |
| SEGAL | Accordion, Collapsible, Combobox, Command, Dialog, Alert Dialog | `fold`, `combobox`, [`CommandList`](../src/command_list.rs), `dialog`, `confirm_dialog` |
| SEGAL | Sidebar, Tabs, Separator, Switch, Progress, Toast | [Widget helpers](../src/widgets.rs) including `scaled_switch` and `progress` |
| SEGAL, task-specific | Card, Field, Item, Label, Typography | [Setting groups, rows and headings](../src/components.rs), typography tokens |
| SEGAL, partial | Alert, Button, Tooltip | Status readouts, danger buttons and settings help. CPUI also has general controls. |
| [PR #34](https://github.com/kein5/segal/pull/34), task-specific | Input Group, Kbd, Button Group, Bubble, Message | Search and shortcut, grouped actions and translated messages. Check merge status before depending on these. |
| CPUI | Checkbox, Input, Radio Group, Select, Slider, Textarea, Toggle, Toggle Group | Themed form controls |
| CPUI | Avatar, Badge, Empty, Skeleton, Spinner | Feedback and loading primitives. Check each text and fill combination before use. |
| CPUI | Breadcrumb, Context Menu, Dropdown Menu, Hover Card, Menubar, Pagination, Popover, Drawer, Sheet | Navigation, menus and overlays |
| CPUI | Aspect Ratio, Calendar, Date Picker, Resizable, Scroll Area, Table | Layout, dates and tabular data |
| Composition needed | Data Table, Message Scroller, Navigation Menu | Combine search, lists, tables, scroll tracking or menus with screen state |
| SEGAL, one kind | Chart | [`Waterfall`](../src/waterfall.rs) shows what ran when. Defer other charts until a caller needs them. |
| No dedicated SEGAL equivalent | Attachment, Carousel, Code Block, Direction, Input OTP, Marker, Native Select, Questionnaire, Trace | Defer until a caller needs them. Native Select is browser-specific. |

### Motion inventory

[Presets](../src/motion.rs) describe one cycle. Screens own time and redraws.
Use one animation owner per interaction so a CPUI transition never runs twice.

| Interaction | Current coverage | Gap or constraint |
| --- | --- | --- |
| Surface entry and removal | `Enter`, `EnterForeground`, `Exit` | Use a fade for a replacement panel. Avoid scaling a whole settings page. |
| [Dialog](https://ui.shadcn.com/docs/components/radix/dialog) and popover | `OpenDialog` fades and scales, `Exit` fades | Check CPUI's existing transition before adding a paired closing zoom. |
| [Accordion](https://ui.shadcn.com/docs/components/radix/accordion) and disclosure | CPUI owns `fold` | No shared height interpolation for custom disclosures. |
| Switch, toggle and tabs | CPUI controls handle state changes. `ConfirmPress` gives momentary feedback. | A press does not indicate persistent selection. Custom tab panels need a handoff between old and new content. |
| Selection highlights | Item lists, sidebar entries and segmented controls use `EaseOutQuint` (200 ms by default). | Only the highlight moves. Reduced motion skips the slide. |
| Notification and arrival | `ShowNotification` slides in, `AnnounceArrival` springs into place | Keep repeat cues such as `DrawAttention` separate from message arrival. |
| Loading | CPUI pulses themed skeletons. Segal draws five spinner patterns and moves an indeterminate progress segment. | Use static placeholders with reduced motion and stop redrawing when idle. |

### Implementation order

1. **Conversation history loading.** Combine [Skeleton](https://ui.shadcn.com/docs/components/radix/skeleton) lines into a named placeholder for a list row. Verify pulse, stable geometry and static reduced motion.
2. **Search with no results.** Use [Empty](https://ui.shadcn.com/docs/components/radix/empty) for a heading, explanation and keyboard-accessible clear action. Check long Japanese labels at narrow widths.
3. **Settings panel changes.** Sample a fade between tab bodies with existing timings. Check interruption, zero duration and reduced motion. Keep keyboard focus on the selected tab.
4. **Connection feedback.** Check Badge and Alert for online, retry and failure states against every palette. Keep state explicit in words.
5. **History navigation.** Add message scrolling that preserves a reader's position, then evaluate Command for finding settings. Verify keyboard navigation and new arrivals while reading older messages.
