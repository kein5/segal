# Segal roadmap: 0.1.0 to 1.0.0

Recorded on 19 December 2026, after decision set 406. All nine questions in
that set were answered as recommended, with no free-text additions. This
document turns the answers into release conditions. It does not promise
dates. The original release conditions are recorded below.

The design itself lives elsewhere and is not repeated here. See the
[generic design system plan](generic-design-system.md) for the seven
stages, [design.md](design.md) for the shadcn/ui mapping, and
[public-api-0.1.md](public-api-0.1.md) for the original API inventory from #211.

The six presets and two modes below describe the original proposal.
The [current catalog](../src/themes.rs) has eleven presets, six dark and
five light. Each preset has one mode.

## CPUI 0.4.2 update, 21 December 2026

On 21 December the maintainer included [#238](https://github.com/kein5/segal/pull/238)
in 0.1.0. Applications can opt into compact icon commands with `IconTools`.

The maintainer approved the 14-day exception for the three CPUI 0.4.2
crates on 21 December. We regenerated the gallery. The [settings and dialog checks](stage1-compatibility.md)
passed with this pin. Follow the [release checklist](generic-design-system.md#release-and-first-use)
on the merged revision. Publication requires separate approval. ASTAROT
waits 14 days before adoption. Segal itself gets checked from the registry
immediately after publication, as decided on 21 December at 20:35 JST.

## CPUI 0.4.1 update, 20 December 2026

[CPUI 0.4.1](https://github.com/DEEIX-AI/cpui/releases/tag/v0.4.1)
includes #535. The README example built against the unpacked Segal
package and the crates.io renderer showed the checkbox without input
on five Xvfb launches. The January fallback no longer applies. The
14-day exception for 0.4.0 does not cover the three 0.4.1 crates.

## Where 0.1.0 stood on 19 December

The 0.1.0 candidate is essentially finished. What holds it is upstream.
CPUI 0.4.0 can open a black X11 window on the first frame, and the fix
merged into CPUI's `dev` branch on 18 December 2026 as
[DEEIX-AI/cpui#535](https://github.com/DEEIX-AI/cpui/pull/535). As of
19 December 2026, crates.io still lists 0.4.0 as the newest `cpui`, and
the upstream repository has no tag or release beyond v0.4.0. CPUI has
published every few days so far, so the wait is not expected to be long,
but the roadmap does not depend on that pace continuing.

Segal will not ship a bundled renderer patch, and it will not fall back
to CPUI 0.3.0. The patch in draft #226 stays a diagnostic record and is
not merged. Publication needs three things together: a released CPUI
that carries the fix, a passing display check from a normal installation
with no patch applied, and a new exception approval for pinning that
version, because the approval for 0.4.0 does not transfer to its
successor. The 21 December update above supersedes the earlier
publication approval and adoption schedule.

If upstream stays silent, the clock runs from 18 December 2026, the day
the fix merged. If no fixed release exists by 1 January 2027, the next
step is to ask the CPUI maintainer about the release schedule. If two
more weeks pass and 15 January 2027 arrives without a release, ASTAROT
alone moves ahead on a pinned Git revision of Segal, with a narrow
`deny.toml` exception for Segal's URL that comes out again when ASTAROT
switches to crates.io. Segal's own publication keeps waiting either way.
Branch tracking is not used at any point.

## Decisions from set 406

1. **Upstream silence has two steps.** Ask about the schedule after two
   weeks, let ASTAROT pin a Git revision after two more, and keep Segal's
   publication waiting without a bundled patch. The dates above make the
   clock explicit.
2. **Publication approval changed on 21 December.** Show the verified
   package to the maintainer for approval before publishing.
3. **ASTAROT switches its source first.** After the 14-day wait,
   ASTAROT replaces its copied `native/segal-cpui` with the published
   crate and changes nothing else in that step. Adopting new components
   happens screen by screen afterwards, so a source switch never carries
   a redesign with it.
4. **Node-graph components belong to Segal; their meaning belongs to
   ASTAROT.** Node cards, ports, edges, selection, and zoom presentation
   are design-system components. What a node does, which connections are
   legal, and how a plan executes stay in ASTAROT. The work starts from a
   form that an independent application can compose, which is what keeps
   ASTAROT's assumptions out of the component API.
5. **Light mode covers all six presets.** Twelve combinations ship
   together, rather than a subset that would make preset and mode
   interact in the caller's code.
6. **The old API is deprecated in 0.2 and removed just before 1.0.** That
   gives callers a long, visible migration window while still keeping the
   removal out of the 1.0 compatibility promise.
7. **1.0 requires three verified desktops.** Windows, macOS, and Linux
   must be verified. Web and mobile may enter 1.0 as experimental,
   because Segal should not claim more than upstream CPUI has verified.
8. **CPUI needs to look settled before 1.0.** Two consecutive CPUI minor
   releases that do not break the public API Segal exposes are enough.
   CPUI types appear in Segal's public signatures, so a breaking CPUI
   release breaks Segal too, and cutting 1.0 during a fast-moving period
   would force frequent majors or a stale pin.
9. **Version numbers are a guide, not a contract.** A CPUI pin bump can
   consume a minor on its own when it excludes current users. When that
   happens, the planned content shifts back instead of squeezing into a
   number that no longer fits.

## Release sequence

Each version is tied to something new that can be said truthfully about
it. Component work is not bound to this table; it proceeds in parallel
against the existing entry points and rides whichever release it lands
in. A failing platform job stops that platform's claim only, not
unrelated component work.

| Version | Content | Cut when |
|---|---|---|
| 0.1.0 | Dark mode, six presets and the shared controls from #238 | Merge #238, #149 and #230, verify the final package and obtain publication approval |
| 0.2.0 | Application policy moves out to the host: preset IDs and mode API, categorical labels replacing `speaker_a` to `speaker_d`, a generic conversation bubble, and deprecation of the old API | An independent settings application can be built without knowing how ASTAROT stores preferences, and existing dark rendering does not change |
| 0.3.0 | Node-graph components, plus the shadcn/ui entries that need composition and that ASTAROT actually needs | ASTAROT's node-graph screen composes from Segal components, with zoom, keyboard operation, and reduced motion all passing |
| 0.4.0 | Light mode, six presets by two modes | All twelve combinations pass the contrast criteria, mode switching keeps application and catalog state, and the dark fixtures do not change |
| 0.5.0 | Desktop verification, with macOS added to CI and the independent application run on all three systems | Each system has a recorded version behind a "verified" claim |
| 0.6.0 | Web, checked in Chromium, Firefox, and WebKit with a working fallback | The named browsers pass live rendering and the image fallback, and the limits are published. This stays experimental |
| 0.7.0 | Mobile, with touch sizes and safe areas | Tested devices and the remaining gaps are published. Only environments run on real hardware are called experimental |
| 0.8.0 onward | Pre-1.0 cleanup: deprecated API removal, read-only palette fields, a final public API inventory | Neither ASTAROT nor the independent application still uses the old API |
| 1.0.0 | The compatibility promise begins | All conditions below hold |

## What 1.0.0 requires

1.0.0 is not a pile of features. It is the point where a promise can be
made and kept.

- Windows, macOS, and Linux are verified, with CI jobs that are required
  rather than advisory. Web and mobile may remain experimental.
- ASTAROT ships on the crates.io Segal, and an independent settings
  application builds on the same version. An API with fewer than two
  users cannot show what a breaking change would cost.
- The old API is gone: `speaker_a` to `speaker_d`, raw-color
  constructors, arbitrary-color setting helpers, and translation-shaped
  bubble arguments. Palette fields are read-only. Removing any of this
  after 1.0 would need a major.
- Six presets by two modes pass the contrast criteria, and the showcase
  shows the real components rather than pictures of them.
- Two consecutive CPUI minor releases have passed without breaking the
  public API Segal exposes.

## The compatibility promise

Promised: preset ID strings, the meaning of color roles such as `canvas`,
`surface`, and `focus`, documented operations such as keyboard movement,
Escape, and focus restoration, and respect for reduced-motion settings.
Stored values keep working too. An old save without a mode reads as dark,
an unknown preset ID displays as `graphite` without overwriting the
stored value, and an arbitrary-color value stays on disk until the user
explicitly chooses a preset.

Not promised: pixel-exact positions, internal fixture keys, and
intermediate animation values. Leaving those out is what lets visual
refinement happen without a major release.

The public API counts everything reachable, including re-exports, struct
literals, and exhaustive matches. Experimental work lives in examples or
private modules. Each release documents which CPUI version it pairs with,
and the next pairing is tried in a downstream application before the pin
changes.

## Dependencies between projects

Three things set the pace, and none of them resolves inside Segal alone.

Every future CPUI pin bump
repeats the same shape: wait for a release, get an exception approval if
the version is young, then try it downstream.

ASTAROT 0.10.0 waits on full Segal adoption alongside the node graph and
plugin work. Plan the source switch after the 14-day adoption window.

The node graph needs Segal components. CPUI 0.4.0 brought subtree scaling,
so the foundation is in place; the remaining work is the components
themselves. Building them so an independent application can compose a
graph first is deliberate, even though ASTAROT is the application waiting
for them.

The dependency also runs the other way. If ASTAROT stops being a real
Segal user, verification shrinks to the independent application and the
showcase. An early, boring source switch protects against that.
