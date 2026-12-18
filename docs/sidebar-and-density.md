# Persistent status, sidebar lists and settings density

Decision sets 413 and 414, 19 December 2026. This is a design for
[Segal's generic components](generic-design-system.md) and their first
consumer, ASTAROT. It makes no release or public API commitment.
[PR #232 at adeed8e](https://github.com/kein5/segal/blob/adeed8e5bc30ca6ec6360d84fd555e439bc58663/docs/generic-api-and-node-graph.md)
records the graph boundary (Decision 3), keyboard model, command registry
and panel (409 Q1) and original density assignment (409 Q5).

| Decision | What users can rely on |
| --- | --- |
| 413 · 1 | The desktop and headset always show the same route facts and a way to stop output. |
| 413 · 2 | Voices, models and destinations share one row structure. People can preview a voice in place and read terms before requesting a model. |
| 413 · 3 | Only the current plan's model references appear in the sidebar. The full catalog stays separate. |
| 413 · 4 | Use the examples' generous spacing throughout, including settings, lists and floating panels. This supersedes the recommendation to vary density by task. |
| 414 (follow-up to 413 Q4) | Put a switch on each plan card. The switch, graph Bypass and keyboard share one registered operation. Build the registry first. |

Dobroslav Radosavljevič's ten stills inform the structure. Voxwell pairs
a voice with playback and anchors status below the list. Criterion shows
a small working set. Neither the item count nor the dark palette transfers.
The following interaction, recovery, localization and overflow rules are our
design. We used only the supplied Winc observations for comparison.

## People and fixed prototype gates

Freeze these tests before choosing geometry. Count deliberate activations
from the named starting point, excluding typing the query. Record scrolling
separately. A failed test blocks rollout until it passes or the owner rules
on a documented exception.

- A preset user opens Text to speech to check mode, translation slot and
  output. At 100%, fit all three including Refresh without scrolling in
  the row budgets below. Fit at least eight ordinary rows at 1280 × 720
  and three at 640 × 560. Include one extra Japanese label line per row
  in the narrow test. From an open voice list, start or stop a sample
  with one activation each and leave the saved selection unchanged.
- A graph editor must reach any indexed setting or its disabled explanation
  with one search invocation and one exact, unique result choice, without
  manual scrolling. From a missing model, reach its catalog review with
  one activation. No implicit download, graph edit or start.
- A headset wearer with the desktop hidden must identify the exposed
  destination and stop all project output in one activation from the
  visible control. No scrolling, unlocking or confirmation for Stop all.
  Any false claim of private output or successful stop fails the test.

## 1. One status record for both displays

Use a pinned footer outside the desktop sidebar scroll region. Keep
Settings and the existing resource readout reachable above it. In the
headset, anchor a persistent strip outside the scrolling log and independent
of whether the log window is open. Give Stop all the first, widest target.
Use an opaque backing, at least 16 logical px text and a provisional
48 × 48 minimum VR target. Verify at viewing distance with controller rays.
Keep the existing separate file control distinct.

For example, both surfaces can say “Conversation · Headset mic → Virtual
cable” and “Others may hear this through Virtual cable”. On desktop use
a labeled input/output pair under the route name. In VR stack those lines
and omit decorative plots. Never require hover, color or a desktop
confirmation to see the audience or stop. Repeat the destination and
audience above any scrolling consent list.

### Publication and failure semantics

Today [the VR worker](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/app/src/vr_panel.rs)
samples an active count and sends `ProjectAction::StopAll`.
A feature count cannot establish where audio goes. Add one ASTAROT
session owner upstream of both renderers.

1. Serialize successful settings commits, effective device and sink
   observations, disconnects and stop replies. Publish an immutable
   snapshot with a session ID, increasing revision, delivery epoch and
   stable route IDs. Include committed names and device IDs, actual
   endpoints, freshness, audience, operation state and localized words.
   Join observations by epoch and route. Reject late replies. Never join
   a new saved destination to evidence about an old one.
2. Both adapters subscribe to the same latest snapshot, read one complete
   revision per frame and invalidate on publication. Resubscribe with a
   full read after suspension. Never infer status from local toggles or
   poll separately. Equal revisions must yield equal ordered records,
   words and action availability. Frames can arrive apart. On a lost
   feed or expired observation show “Status unknown · others may hear
   this” until refreshed, retaining last known names as such. Test delayed
   delivery, reorder and reconnect against the owner's revision.
3. A draft stays by its switch. On save failure keep the committed value
   on both cards and mark the attempted change “Not saved” with Retry
   and Discard. Inject a switch that stays on after a rejected write.
   Both cards must still show the previous saved setting and the mismatch
   must be visible. If output actually changed, show both “Saved” and
   “Live” endpoints and warn about the live exposure.
4. Use the same Stage 4 audience rule for consent before activation and
   warnings during execution. A confirmed local-only path says “Only
   you can hear this”. A path to other people requires consent and names
   that destination. Treat uncertain routing as potentially audible,
   block new exposure pending resolution and keep Stop available.
   Never infer privacy from a mute request, silence or an unplug event.

| State | Pinned content and response on both surfaces |
| --- | --- |
| Loading or disconnected | Show checking or unknown, preserve the emergency action and report delivery failure explicitly. |
| Confirmed idle | “No active route · no audio sent by this project”. Keep Stop all in place as a safe no-op. |
| Device removed | Name the missing device, show any actual fallback and reassess exposure. Offer device setup on desktop. Never silently authorize a replacement. |
| Several active | Show count, worst exposure and the highest-risk route first, then stable ID order. List every route with both endpoints in an expandable scrolling region. Pin the aggregate and Stop all even at 100 routes. Announce changes without moving focus. |
| Stopping | Keep audience and destination visible until confirmed. Coalesce repeated requests for the same epoch across both displays. |
| Rejected, partial or timed out | “Stop unconfirmed · others may still hear you”. Identify remaining or unknown paths and offer Retry on both displays. Clear only on fresh confirmation. |

Route all Stop all entry points through the host's existing project stop
path, including [delivery revocation and reply checks](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/ui/src/core_link/project.rs).
Preserve the ten-second deadline. A new epoch must be stoppable immediately.
Keep Stop separate from Mute, Bypass and file-only stop. Show press feedback
immediately, commit on release inside, cancel on drag out or Escape before
release. Ignore key repeat. Once dispatched, closing a view cannot retract
a stop. Never restart automatically.

### Collapsing the desktop sidebar

The 19 December addendum makes the upper-right icon in Voxwell the
location for a sidebar toggle. The behavior is our own. Keep the button
in the fixed header in both states. Show a split pane with a chevron
pointing toward the closing or opening edge. Name the next action
“Collapse sidebar” or “Expand sidebar” in the tooltip and accessible
name. Expose the controlled region and its actual expanded state.

| Desktop state | Navigation | Persistent status |
| --- | --- | --- |
| Expanded | Show icons with labels, section headings and full item rows. The middle scrolls between header and footer. | Pin the card in the footer while it fits. |
| Collapsed | Keep the toggle and one icon per destination or section, including Settings. Open a section to browse its labeled rows in a temporary drawer. | Move the same card to a fixed full-width band outside the rail. |
| Temporary drawer open | Overlay the expanded sidebar on the work area. Keep the toggle visible and scroll the drawer body. | Keep the band above the drawer, outside its clipping and dismissal area. |

Use 240 and 72 logical px at 100% for the main sidebar and icon rail.
This gives the canvas back 168 px without tightening vertical spacing.
Keep the separate [settings navigation widths](../src/widgets.rs) of
208 and 56. Collapsing never selects Compact density. Keep the same
current-plan filter, list scroll anchors and section disclosures.
Use a microphone for Voices, a package for Models and a connector for
Destinations. Show the localized name on hover and keyboard focus,
announce it to assistive technology and mark the current destination
with fill and a check. Opening the labeled drawer also works without
hover. Never turn individual voices or model variants into unlabeled icons.

Tab to the toggle and press Enter or Space once. Keep focus on the
toggle across a width change. If resize hides the focused row, focus
its section icon and restore the row by ID on reopening if it survives.
Escape, another toggle press or a press outside closes a temporary
drawer and restores its invoker. Choosing a destination moves focus to
that view. Preserve focus on Stop all when the card moves. Give the
IME and nested panels first refusal of Escape.

ASTAROT saves the user's explicit wide-window choice per local profile,
independent of the plan. Default to expanded. If saving fails, keep the
session choice, show “Sidebar preference not saved” and offer Retry.
At or below 800 logical px times the UI scale, or when the expanded
layout cannot fit, automatically use the icon rail. The toggle then opens
or closes the temporary drawer. Neither resize nor temporary expansion
writes a preference. On widening, dismiss the drawer and restore the
last wide choice. Segal renders the supplied state and emits toggle and
dismiss events. Changing sidebar width never changes a plan.

### Safety during a width change

Use the band whenever collapsed or the footer cannot fit. Move one
card with its existing snapshot and command binding in the same layout
pass. Never hide the audience, an active warning or the text button
“Stop all” behind an icon, tooltip or drawer. Keep the highest-risk
route name, labeled input and output in the band when space allows.
One Details press reveals the full route and audience list without
expanding navigation. Keep the headset unchanged. If a resize interrupts
a press, cancel it to prevent activation of a different target.

Wrap Japanese at legal boundaries. Allow end ellipsis
on long names only, with a stable distinguishing suffix in a separate
field and full text on focus or explicit Details. In very short windows
pin audience and Stop, scroll the named details independently. Tab reaches
Stop and Details, Enter or Space activates, arrows browse routes and
Escape returns to Details. Controller selection follows the same order.
Grow the band beyond the 80 px fixture if needed and give the remaining
height to scrolling content. Test collapse during a failed stop with two
routes, then open the drawer and retry directly. Verify the same warning,
one dispatch per retry and no gap in status. At 100%, test 801 → 800 → 801 px
with short labels for both saved choices, then restart at each width.

## 2. One row with three uses

A fixed leading mark aligns with a two-level text column. Align a trailing
action or status to the end. Let either text level grow. Use a single
quiet heading with a disclosure and at most one separate section action.
Show a plain count for a bounded collection or “3 of 12” for results.
Only a condition requiring action earns a badge, with a reason such as
“2 need consent”. Omit meaningless counts on commands.

| Subject | Mark, name and secondary information | Trailing action or state |
| --- | --- | --- |
| Voice | Optional portrait or an equally sized waveform glyph on the normal surface, name, language and style. No empty photo frame. | Play sample, then Stop sample. Selection is a separate action. |
| Model | Kind glyph, model and variant, language, download size, installed state, license name and consent requirement. | Review terms, Get after approval, progress or Retry. Unknown terms or size block acquisition with a reason. |
| Destination | Generic device or service glyph, text name and endpoint. A vendor logo never replaces a name. | “Connected · last success 14:32 JST”, “Connecting”, “Never connected” or “Disconnected” with last success if known. A dot is optional. |

Play a bounded built-in sample to a verified private monitor only. If
the sample is empty or no safe output exists, explain why Play is disabled.
Do not select, record, transmit or install to preview. One host playback
token covers loading and playback. A double press cannot start two streams.
Cancel loading or stop playback with the same control or Escape. Cancel
on leaving the list. Ignore late completions, stop the old sample before
another starts and show a retryable cause on failure. Retain the same
target during the transition and require a fresh press for a new action.

### Lists under load

- Distinguish “No voices configured”, “No destinations configured” and
  “No matches”. Offer setup or Clear search respectively. Model emptiness
  depends on the plan below. During first load show a named operation.
  During refresh keep previous results marked stale and revalidate actions.
- For a multi-minute fetch show phase, bytes and total when known, elapsed
  time otherwise, and Cancel. Keep the job visible on return. Closing the
  panel leaves an approved download running. Cancellation waits for
  acknowledgement. On failure keep the item, reason and Retry together.
  Recheck terms and available storage before retry. Never label partial
  files installed. A failed list load offers Retry in that section.
- At 100+ items scroll the middle independently with a visible thumb.
  Retain the top ID and offset across refresh, measure wrapped heights
  and keep the focused item mounted. A collapsed section keeps its count
  and warnings. Return focus to its heading before hiding descendants.
- At narrow widths move actions below text before shortening names. Wrap
  first, then end-ellipsize at a grapheme boundary after two name lines.
  Show the full name on focus and expandable tap, including in the
  accessible name. Keep differing versions visible separately. Never clip
  license, consent, failure or audience text.
- Tab between groups and the active row's distinct actions. Up/Down,
  Home/End and Page Up/Down move the active row into view without playing
  or selecting. Left/Right collapse or expand at a heading. Enter chooses
  the focused enabled action. Space toggles disclosure or presses a button.
  Hover only highlights. Use a selected fill **and** a check with accessible
  selection state, plus a separate focus ring. Announce status changes
  without reading every progress tick.

## 3. Membership follows the applied plan

Define “used” as a model binding on a reachable, enabled, non-bypassed
path from a configured source to an enabled sink in the current applied
plan revision. Count bindings even while idle or blocked on missing files.
Resolve defaults through the host's plan resolver. Deduplicate by stable
model ID and variant, keep all referring node IDs and order by first
use in plan order. For an unresolved binding show its slot and “Model
required” without guessing a catalog item.

| Event | What the user sees |
| --- | --- |
| No plan | “Choose a plan to see its models” and All models. |
| No qualifying references | “This plan uses no models” and All models. |
| Switch or apply | Show “Loading models for …” and atomically replace membership on commit. Ignore stale results by revision. On failure retain the previous named plan with Retry. Live routes stay truthful even during handover. |
| Referenced but absent | Keep the row, “Not downloaded” and Review. A failed metadata lookup leaves a named unresolved row with Retry. |
| Last reference removed or bypassed | Remove on commit. Move lost focus to the section heading. Downloads and saved files have their own lifetime. |

Label the section “Models used by [plan name]”. All models opens the
existing [grid/list catalog](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/ui/src/model_downloads.rs)
with the originating slot when available. Show “Appears here when used
by the applied plan” beside the return path. Browsing, highlighting and
downloading alone never add a row. Use in plan returns a candidate to
the chosen compatible node. Validate and apply through the host, then
recompute and reveal the resulting row. If there is no compatible slot,
explain and offer graph navigation. Back cancels the choice and restores
query, scroll and focus. Recheck the originating revision before applying.

In graph-centered layout C, keep the canvas large and show parameters only
for a selected node. A row can reveal a referring node, with a chooser for
several. Model rows cannot edit parameters or toggle the plan. Keep
unsaved graph previews out of the live card and model set.
The [offline graph operations](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/core/src/controller/messages/plan/graph.rs)
alone cannot supply live state.

### Set 414. One switch per plan, one operation across views

On 19 December 2026 at 04:30 JST the owner accepted the recommended
option for 413 Q4, including the later delivery of the card. Build the
command registry before the switch-bearing plan cards.

In the expanded sidebar put Plans in the scrolling middle above Models.
Each card names one plan, shows its ordered stages (for example,
“Microphone → Recognition → Translation → Captions”), and pairs an
“Enable [plan name]” switch with a written runtime state. Wrap the stages
at arrows and stack the switch below them when necessary. Use Standard
spacing. Distinguish the current plan with a check and fill. Opening a
card reveals its graph. Only the dedicated switch changes enablement.
Keep current-plan selection independent of enablement. Stopping a plan
leaves its configured model references available for repair. Bypassing
an individual node still changes path membership on commit.

When collapsed, show a Plans icon with a tooltip and accessible
name. One activation opens the same cards in the temporary drawer.
Never put a live switch on the icon. Tab reaches each named switch and
Space activates it. Escape closes the drawer and returns to Plans.
Closing or resizing does not cancel a request. Restore its current
state from the host on reopen. With no plans show “No plans available”. While
loading or on load failure show the reason and disable changes until a
fresh read, with Retry on failure. Keep the status band and Stop all
visible and operable throughout, including during consent and errors.
The headset keeps the same route facts and emergency action.

#### One writer and one read model

ASTAROT registers one plan enablement command with a stable ID, localized
action name, binding, availability reason and host handler. Segal resolves
the descriptor and returns the ID. The host binds the target plan ID,
expected revision and explicit desired value before dispatch. A checked
switch means enabled. Checked plan-level Bypass means its inverse. The
keyboard uses the focused plan and the same revision. Disable ambiguous
targets with a reason. No entry point flips a local bit or writes storage.

The session owner in section 1 publishes plan records alongside routes.
Each record carries the last committed enablement, observed runtime state,
pending request ID and failure reason. The switch and graph read the
same record per revision. Derive both check states from the committed
value and both running indicators from observations. Never infer active
output from a saved preference.

| Transition | Host rule and visible result |
| --- | --- |
| Request | Recheck target, revision, prerequisites and audience consent. Cancel before commit leaves the record unchanged. Serialize by plan ID. Show “Saving” on both surfaces and reject repeat activations while pending. |
| Save rejected | Keep both check states at the prior revision. Do not start or stop from the rejected change. Show “Not saved”, the reason and Retry on both surfaces. |
| Save committed | Publish the new revision once. Apply the desired state through the host executor and show “Starting” or “Stopping” until confirmed. Ignore replies for superseded requests. |
| Runtime failed or uncertain | Show both facts together, such as “Saved off · still running” or “Saved on · start failed”. Keep the warning and recovery action on both surfaces. Retry rechecks the current revision. Never claim silence until confirmed. |
| Stop all during a change | Skip the plan guard for emergency stop. Revoke the delivery epoch, invalidate pending starts and require fresh authorization to restart. A late save or reply cannot resume output. |

Reject stale actions after a plan change and refresh before another
choice. A plan switch affects only its named plan. Stop all remains a
separate project-wide command even when the registry is unavailable.

## 4. Roomier spacing everywhere

Retain 409's scoped `Density::{Standard, Compact}` and compatibility for
existing consumers. Set 413 changes the default assignment across the
new design. Use one roomier Standard spacing profile for every migrated
surface, including graph controls, search results, the catalog and
settings. Compact remains available to other consumers. No automatic
switch by role, window size or item count. Preserve legacy geometry
until explicit migration. Compare untouched consumers pixel for pixel.

Only preferred heights, gaps and padding vary with density. Choose the
nominal profile, then apply [UI scaling](../src/tokens.rs) once, clamped
to 40–200%, then grow to fit text and targets. Keep labels at least 12
logical px and desktop targets at least 24 × 24, including secondary
actions. Preserve the higher headset minima. Keep typography roles,
radii, colors and motion independent. Graph zoom never shrinks controls
below these floors.

### What the 194 figure covers

At ASTAROT main `ab3ea6b5cd1f314d23074357b93fbe2511fa2678`, count
[SETTINGS](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/ui/src/settings_frame/search.rs#L231-L1615)
before visibility predicates. Within the array count each `entry(` once,
including struct updates using `..entry(`. Group the first three arguments
by unique ID, PageId and section constant. Check against the
[16-page menu](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/ui/src/settings_frame/pages.rs).
There are **195 distinct targets in 66 indexed sections**, including
`about.astarot`, a navigation result. Excluding only that result gives
194. Budget for all 195. This counts neither individual controls nor
persisted keys. A single result can lead to several controls. Talk AI
and Saved Phrases have pages but no direct entries. Feature switches
and hotkeys count where registered.

| PageId | Targets | Section IDs and counts |
| --- | ---: | --- |
| Translation | 29 | translation_local 2, translation 3, translation_api 14, translation_servers 9, translation_llm 1 |
| Transcription | 30 | voice_route 4, transcription_engine 1, transcription_local 4, transcription_api 9, transcription_filter 4, transcription_mic 5, transcription_speaker 3 |
| Vrchat | 8 | vrchat_chatbox 2, vrchat_more 4, vrchat_formats 2 |
| Vr | 16 | vr_captions 2, vr_steamvr 1, vr_panel 2, vr_look 3, vr_desktop 1, vr_desktop_look 4, vr_common 2, vr_font 1 |
| TalkAi | 0 | No direct entries |
| SavedPhrases | 0 | No direct entries |
| Tts | 17 | virtual_mic 1, tts_main 3, tts_engine 5, tts_local 2, tts_monitor 3, tts_mic 3 |
| Rvc | 9 | rvc 6, rvc_worker 3 |
| Ocr | 10 | ocr_status 2, ocr_models 1, ocr_detection 3, ocr_capture 1, ocr_performance 3 |
| Device | 10 | device_mic 1, device_speaker 1, device_mic_sensitivity 3, device_speaker_sensitivity 3, device_route 2 |
| Appearance | 12 | appearance_look 4, display 5, appearance_more 3 |
| Hotkeys | 13 | hotkeys_stop 2, hotkeys_quick_chat 1, hotkeys_talk 3, hotkeys_proxy 1, hotkeys_toggles 6 |
| Updater | 4 | updater_check 1, updater 1, updater_settings 2 |
| AdvancedSettings | 32 | advanced_logs 2, telemetry 1, advanced_config_file 1, advanced_gpu_check 1, advanced_osc 3, advanced_websocket 8, advanced_obs 10, advanced_rvc 1, advanced_safe_mode 2, model_downloads 1, user_models 1, runtime_setup 1 |
| ExperimentalFeatures | 4 | experimental_features 4 |
| AboutVrct | 1 | about 1 |

### Navigation replaces long scans

Keep the four existing page groups. The usage preset determines the
initial menu. Show the current page and a More pages disclosure for the
rest. Open one task section per page initially, with the active provider
or first missing prerequisite first. Show other active states and unmet
requirements on their closed headings. Never hide a running switch's
off action. A user can reopen and retain multiple sections. Keep the
selected section immediately under the page heading, with a section
chooser in that heading. Opening from search reveals the target and its
ancestors and scrolls the control into view. Restore the previous folds,
query and focus on Back.

Split long sections by meaningful subtask, with a four-target working
group where possible. For example, Translation API has eight providers.
DeepL and Google Cloud each have one indexed field and the other six
have two each. The current provider therefore needs at most two fields.
Keep each provider reachable in the chooser. Use scrolling for groups
that must stay together. In a narrow window replace the page rail with
a labeled menu and stack controls. Never force horizontal scrolling.

The current [settings frame](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/ui/src/settings_frame.rs#L452-L457)
filters out unavailable pages, absent sections and some engine-specific
rows. Separate indexing from availability. Search every registered
target, plus separate page shortcuts for unindexed pages. Keep shortcuts
out of the setting count. Add missing control descriptors before claiming
full coverage of those pages. Preserve localized and English matching,
NFKC normalization, case folding and substring matches. Rank exact
labels and stable IDs first. Keep disabled matches readable with a
reason and a separate link to the prerequisite when one exists. For
example, `tts.japanese_model` stays discoverable on an external server.
Never dispatch a disabled command or reveal a nonexistent control.

Use one 409 floating panel for temporary search. Tab to the labeled
search or invoke its binding. Empty input shows the section chooser.
Up/Down moves the active result, Enter reveals an enabled target, Escape
backs out one stage. A disabled result displays its explanation on focus.
Give Japanese IME composition and its commit event priority over all
panel keys. Never leak keystrokes to the graph. Show count and scope,
Clear search at zero and Back if still empty. During index refresh keep
the query and mark stale rows. On failure offer Retry and page browsing.
Require a new choice if the active ID disappears.

### Capacity check

This is a static comparison of equal row areas, not a capture of running
windows. Use logical px at 100%. Reserve 160 vertically in both fixtures
for navigation/search, section heading and surrounding chrome. For the
narrow layout budget 40 for navigation, 40 for the heading and 80 for
the pinned band. Count a trailing gap on every row. Assume a short label
line takes 20 and a control takes 40. Include no errors or extra help
lines in the ordinary fixture.

The host uses its own workspace copy of Segal. Its
[setting group and row](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/segal-cpui/src/components.rs)
use [4 px xsmall spacing and 40 px controls](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/segal-cpui/src/tokens.rs).
Current pitch is 40 + 2 × 4 padding + 4 gap. Standard here uses
40 + 2 × 8 + 8. Stacking adds a label plus an inner gap of 4 or 8.
Allow two 20 px lines for ordinary sidebar rows inside the same 64 px
pitch. Additional facts grow the row.

| Fixture | Body | Current pitch → design | Complete rows, current → design | Three TTS rows with Refresh, current → design |
| --- | ---: | ---: | ---: | ---: |
| 1280 × 720, side by side | 560 | 52 → 64 | 10 → 8 | 192 → 232 |
| 640 × 560, stacked | 400 | 76 → 92 | 5 → 4 | 264 → 316 |
| Same, two-line Japanese labels | 400 | 96 → 112 | 4 → 3 | 324 → 376 |

Divide body height by pitch and round down. For
[mode, slot and output](https://github.com/kein5/astarot/blob/ab3ea6b5cd1f314d23074357b93fbe2511fa2678/native/ui/src/tts_page.rs#L376-L405)
add the output's 32 px Refresh button and one inner gap to three pitches.
Place the TTS group title in the heading slot. Budget its introductory
sentence as an extra line if visible, with longer help available on
focus. Keep mandatory warnings in view. The tightest fixture leaves 24 px. One more 20 px line fits, two exceed
the budget by 16. Keep an output warning adjacent and scroll it into
view on change. Recheck the budget with actual headings, descriptions,
font metrics and device names before adoption.

In the wide layout a flat run of 14 ordinary API fields would grow
from 728 to 896 px in height, or 1344 to 1568 px in the Japanese fixture. With
the provider chooser, two rows take 128 or 224 px. This is a stress
case, not a claim that today's provider folds all open together.
Across the inventory, summing `ceil(section count / complete rows)`
gives 70, 81 and 91 section-sized batches respectively, assuming
uniform rows and starting each section afresh. Search must bypass that
scan. From Settings, invoke search, enter `display.scaling` and choose
the unique hit. The host reveals the control. Repeat with the unavailable
Japanese model and read the reason without enabling anything.

No density exception is needed for those budgets. At 200% the stacked
92 px example alone becomes 184 px, so three plus Refresh need 632 px.
Allow vertical scrolling and direct reveal. At extreme heights move
search into a full-window panel with a persistent Back action and keep
the stop strip reachable. The smallest windows, actual Japanese wrapping,
large text, VR angular size and variable-height lists still require
prototype measurement. If access fails after reflow, direct reveal and
scrolling, record the viewport, scale, content, attempted layouts and
pixel or action deficit for an owner decision. Do not silently compact.

## Delivery and verification

Follow the [shadcn/ui priority and contrast rules](design.md).
Use its familiar controls and disclosure behavior. Set 413 determines
spacing. The pinned status composition has no prescribed shadcn/ui
equivalent, so use the host trials to settle it. Existing button rules
win over the examples' rounded text actions. Reserve circles for named
icon-only controls. Use regular rounded text buttons, Dark Studio tokens
and at least 4.5:1 text contrast against the actual fill, including reasons.

| Segal draws and navigates | ASTAROT supplies and commits |
| --- | --- |
| `StatusCard<Id>` with title, subtitle, labeled facts, optional diagram or progress, optional leading and trailing numbers, status and action slots | Snapshot, localized audience and consent, emergency action, telemetry and VR placement. Omit unavailable numbers. VR requires reordering, minimum sizes and text alternatives in Segal, with no device APIs. |
| `ItemRow<Id>` and section disclosure with mark, two text levels, trailing slot, focus, scroll and named selection | Voice playback, license review, jobs, destination health, model membership and stable IDs. |
| Generic card layout, ordered labels, controlled switch and accessible pending state | ASTAROT composes the plan card, maps Bypass polarity and owns the versioned plan record and command handler. |
| Scoped spacing, panel navigation and command ID resolution | Usage rules, availability, search descriptors, shortcuts, plan validation, edits, persistence and execution. |

1. Agree on fixtures and events first. Segal can exercise generic items
   in a standalone gallery while ASTAROT tests the snapshot publisher,
   membership and failure injection with fake renderers. Keep CPUI in
   charge of input, focus and accessibility primitives.
2. Keep Add node and Find connection as the first registry and panel
   consumers at the graph milestone. Register Stop all, Play/Stop sample,
   catalog and reveal actions once per host. Resolve the same localized
   descriptor and availability for buttons, shortcuts and panel entries.
   Pass stable item ID and revision alongside the command. The host
   rechecks permission and target and owns the pending guard. Stop all
   always targets current output, even with stale selection. Keep a
   direct emergency path to that same handler if the registry is offline.
   Local disclosure and focus need no product command.
3. Register and test plan enablement with graph Bypass and keyboard.
   Only then connect the plan card to the same descriptor and handler.
   Never ship a temporary card-local switch while waiting for the registry.
4. Prototype privately before exporting types or migrating screens.
   Run the same tasks by pointer, keyboard, screen reader and controller
   where applicable. Give participants only the goals below. Observe
   the expected path without coaching and record actions, scroll distance,
   errors and recovery. Require every safety case and fixed gate to pass
   before production. Repeat failures after revision.

| Unprompted goal | Expected walkthrough and injected fault |
| --- | --- |
| Stop one plan from the collapsed rail | Open Plans, turn it off and repeat from the keyboard during saving. Reject the save. Verify one write, unchanged switch and inverse Bypass, and the same error after reopening. Retry from the graph, fail runtime stop and verify both views still report running. Use Stop all without closing the drawer. |
| Hear a different voice once | Find Play beside the name, cancel during loading, retry and stop. Double-press and leave mid-play. Verify no selection change or external audio. |
| Repair a missing model | Read terms in the row, open review, cancel, then approve. Interrupt transfer, retry and apply to a compatible node. Switch plans during a delayed reply. No stale insertion. |
| Find a disabled setting | Search in Japanese with IME, inspect the reason, clear a zero-result query and return to the same node. Check all 195 IDs for a target or explanation. |
| Stop a public route in VR | Hide desktop, unplug one device with two paths active, read the audience, stop during a failed save and retry after timeout. Compare both revisions and verify one dispatch per pending epoch. |

Repeat at 40%, 100% and 200%, with empty and 100-item lists, long
Japanese names sharing a prefix, reduced motion and increased contrast.
Anchor panels to their invoker and restore focus on dismissal. Allow
immediate reversal during transitions and static changes with reduced
motion. A paper walkthrough traced Play → Cancel → Play → Stop,
Review → Back, search → unavailable result and Stop all → timeout →
Retry. Each has an exit or retry. The plan switch test awaits a prototype.
This checks the specified paths only. Whether people can find them
without help remains untested, as do rendering and device behavior.
