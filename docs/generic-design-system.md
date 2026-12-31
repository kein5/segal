# SEGAL for CPUI applications

Proposal, 17 December 2026. Keep one Rust crate, `segal-cpui`. A developer
should be able to build a settings window with a named theme, keyboard
navigation and reduced motion without knowing how ASTAROT stores preferences.
Use that window as the independent test consumer. Use ASTAROT to test upgrades
of a real application.

The six presets and two modes below describe the original proposal.
The [current catalog](../src/themes.rs) has twelve presets, six dark and
six light. Each preset has one mode.

## Where the boundary belongs

[CPUI](https://github.com/DEEIX-AI/cpui/tree/6987c46fff839ce23111bcb3754d167e0b4d6978#widgets)
already supplies controls, input, focus and accessibility. The
[component catalog](https://cpui.io/components/) covers even complex controls
such as tables and dialogs. A search of public Rust repositories for CPUI
components and design systems found [icons](https://github.com/ohos-rs/cpui-icon)
and [animation](https://github.com/ohos-rs/cpui-motion).
[Sync Labs UI](https://github.com/sync-labs-team/sync_labs_ui) cites CPUI as a
reference and uses Rune. This search found no equivalent CPUI kit combining
semantic colors, responsive layout and tested interaction patterns. It cannot
establish how many projects use SEGAL.

| Choice | What a caller gets | Estimated work beyond the shared theme and component changes |
| --- | --- | --- |
| One crate | A preset resolves to `SegalTheme`. Widgets and `to_cpui_theme()` use the same values. | 1 to 2 developer days to isolate preference parsing and check one downstream build. |
| Independent tokens and a CPUI adapter | A second renderer can consume plain RGBA values, sizes and curves without linking CPUI. | 5 to 8 developer days. Allow 2 to 3 to separate color, alpha, typography and motion types, 2 to 3 for conversions and parity tests, and 1 to 2 for a second package and release checks. |

These are planning estimates for one maintainer. They exclude a second renderer.
Today [palette fields](../src/tokens.rs) expose `cpui::Color`, and a second
package would still leave focus, text metrics and input specific to CPUI.
WASM uses the same CPUI controls. Revisit the split when a second renderer
can run the same sample and compare its output. If a site only needs swatches,
generate them from the tested Rust values.

## What belongs in the crate

Keep the [name and component direction](design.md). Choose shadcn/ui when its
interaction or composition differs from VRCS. Use VRCS for visual ideas within
those constraints. Start with a task any application can reproduce. Add a
wrapper only when it shares layout, behavior, motion or a color rule.
Keep a text button rectangular with rounded corners. Reserve a circle
for an icon with an accessible name.

| Area | Change | Compatibility |
| --- | --- | --- |
| Identity | Describe SEGAL as a design system for CPUI in the README, crate docs, package metadata and repository description after approval. Remove product ownership claims and product instructions. | Keep the crate name, Rust import, license, attribution and historical test provenance. |
| Colors | Use roles such as `canvas`, `surface` and `focus`. Confine `--vox_*`, `--dark_*` and old CSS spellings to a private fixture map. | Keep [the original values](../tests/data/theme_tokens.txt) and compare through the map. The Rust fields already use role names. |
| Labels | Expose four categorical label colors by index. ASTAROT assigns speakers and supplies visible names. | Initially read the existing `speaker_a` through `speaker_d` fields through an accessor. Retire fields only at a breaking release. Never keep two mutable copies. |
| Conversation | Keep search, empty results, shortcut hints, action rows and follow-on-append behavior. Give the bubble an author, timestamp, body, optional detail lines and alignment. | Forward the old [bubble arguments](../src/conversation.rs) through a deprecated wrapper. ASTAROT orders translations, decides who is local and owns history and playback. |
| Application policy | Keep font selection, fallback, status display and desktop frame drawing. Move settings keys, restart decisions, packaged directory conventions and product copy to the host. | Keep current entry points until callers migrate. Let the host supply font sources, translated strings and window actions. |

Graphite is the default since the decision of 23 December 2026. The former
default, Dark Studio, used the Lilac palette. Saved settings with `dark_plum`
now select Indigo. The `lilac()` constructors keep the original purple palette. A host can choose another preset on first
launch. To compare screens before and after the dependency migration, name the
same preset in both builds.

## Two modes for each preset

Offer `SegalTheme::new(preset, mode)` with a closed choice of the six preset
IDs and `Mode::Dark` or `Mode::Light`. Persist the ID separately from the mode.
Missing mode means dark. Unknown IDs display `graphite` without overwriting
the saved ID. The host resolves a system preference and changes both the
SEGAL theme and CPUI projection together. Preserve scale, reduced motion and
widget state. Keep `default()` identical to Graphite in dark mode.

Only presets belong in the chooser. [The current API](../src/themes.rs)
accepts arbitrary RGB pairs. Its `for_setting` validates both custom strings
even for a named preset. Parse named IDs first in the new path. Leave the old
parser intact during migration. In ASTAROT, preserve existing custom values
on disk, display Graphite with a notice for a legacy custom selection and
save a replacement only on explicit preset selection. Remove free color entry. Keep raw palette mutation outside the supported
customization API and make fields read-only at a breaking release.
Deprecate raw constructors and custom settings helpers together. Move the
legacy color sweep behind the private fixture tests before removing the API.

### Why light needs its own values

The current generator preserves dark lightness values when it changes hue.
`ThemeTokens::of` also bypasses adjustment for the default pair. On a candidate
canvas of `#fafafc`, the current warning and failure text reach only 2.22:1 and
2.27:1. Brand 500 reaches 3.02:1 as text, while Brand 800 reaches 6.73:1.
These are opaque sRGB calculations. They rule out reusing the dark assignments.

1. Keep scale order from lightest 50 to darkest 900. Select a mode before
   applying the default shortcut. Start light with a pale canvas, white raised
   fields, a slightly darker rail, dark ink and a dark accent for links.
   Distinguish fields with borders. Choose status ink, danger fills, focus and
   shadows per mode. Retain recognizable hues and labels.
2. Reuse OKLCH hue conversion and contrast measurement. Choose the adjustment
   direction per role. Solve backgrounds before foregrounds. Test a shared
   foreground against every fill it touches. If the bounded search in
   `reach` cannot satisfy them all, change the fill or split the role.
   Fail validation on any remaining miss.
3. Check all twelve combinations after conversion to CPUI and alpha blending.
   Require 4.5:1 for text on its actual fill, including pressed buttons,
   selections, alerts and bubbles. Keep 3.5:1 for field edges on fields and
   at least 3:1 for focus and essential control boundaries against adjacent
   colors. Inspect disabled states and distinguish status without color.
4. Scope [dark elevation and state ordering tests](../src/rules.rs) to dark.
   Add light ordering and `Theme::is_dark()` checks. Keep dark snapshots
   unchanged. Review narrow and wide captures at 100% and 200% with long
   Japanese labels, focus, motion on and reduced motion.

## Replace the ASTAROT copy

[ASTAROT's workspace](https://github.com/kein5/astarot/blob/1dcbadef7969ff214e7814f199a884fd5777b2e3/Cargo.toml)
uses a path dependency at 0.0.0. Its app, UI and VR UI inherit it.
The [copied source](https://github.com/kein5/astarot/tree/1dcbadef7969ff214e7814f199a884fd5777b2e3/native/segal-cpui)
matches the [original export](https://github.com/kein5/segal/tree/0ad916d69937f0c2c7a8d56dc9629dc8cf12629f)
apart from packaging and tests. The theme fixture matches byte for byte.
Current SEGAL adds conversation, motion, status and form helpers. Switch the
source first. Adopt those controls in separate screen changes.

1. Preserve the copy's dialog test in SEGAL. Compare the dialog's vertical
   position before and after opening. A moving progress bar can change a
   whole frame even if the dialog never moves. Keep the isolated font directory
   test. SEGAL already creates a fresh directory and tests fallback order.
   Capture current settings, keyboard focus, font discovery and VR output.
2. Prefer an exact crates.io release after the publication checks below.
   For earlier integration, pin a full Git revision and allow only the SEGAL
   URL in [the source policy](https://github.com/kein5/astarot/blob/1dcbadef7969ff214e7814f199a884fd5777b2e3/deny.toml).
   This adds Git fetch and cache requirements. Remove the exception on moving
   to the registry. Never track a branch.
3. In one ASTAROT change, remove the workspace member, replace the root
   dependency, regenerate the lockfile and delete the copy. Retain the three
   inherited dependencies. Check for one CPUI version and one SEGAL source.
   Remove the direct manifest test in `voice-tests.yml` and the crate entry in
   `tools/dev.py`. Update the component map, generated dependency pages,
   coverage lists, text gate paths and fixtures. Run library tests in SEGAL.
4. Replace the vendored exception in `tools/rust_licenses.py` and its test.
   Check MIT text and source information in packaged notices. Fetch with the
   lockfile into a clean cache, then run offline checks, source policy,
   app, UI and VR tests. Build Windows and Linux packages. Launch each,
   verify bundled Japanese glyphs, saved themes and the baseline screens.
   Revert the whole source change if those checks fail.

## Release and first use

Repeat these checks on the final merged revision before publishing 0.1.0.

1. Confirm the crate name and who can publish it. Compare `cargo package --list`
   with the [manifest](../Cargo.toml). Check the MIT license and test data.
   Keep examples and the catalog's OFL font outside the crate.
2. Run `cargo test --locked`, build rustdoc and run `cargo package --locked`.
   Test the unpacked archive and run `cargo publish --dry-run --locked`.
3. Create the [README app](../README.md#getting-started) outside the checkout
   with an empty Cargo home and a new target directory. Set `SEGAL` to the
   absolute path of the unpacked crate. From the app directory, run:

   ```sh
   cp "$SEGAL/Cargo.lock" Cargo.lock
   cargo tree --config "patch.crates-io.segal-cpui.path='$SEGAL'"
   ```

   Compare the registry versions and checksums with the packaged lockfile.
   Check that `cpui`, `cpui-icons` and `cpui-render` all resolve to 0.4.2.
   The CPUI requirement alone allows newer icons and renderer patches.
   Run `cargo run --locked --config "patch.crates-io.segal-cpui.path='$SEGAL'"`.
   Only Segal comes from disk. Record a fresh resolution without a lockfile
   separately. It cannot establish what the pinned renderer displays.
4. On X11, check that **Show notifications** appears checked before resizing
   or pressing a key. Focus it with Tab and press Space twice to clear and
   restore it. Record the display server and renderer with the result.

Publication requires separate approval and a designated publisher.
Immediately after publication, repeat the clean build from crates.io without
overrides or a copied lockfile, and check the result through to display.
Keichan decided that on 21 December 2026 at 20:35 JST (judgment set 434,
question 2). The 14-day rule below keeps us from jumping on a new release
from somewhere else. Checking that something we published ourselves isn't
broken is a different question, so the rule does not apply to Segal itself.
ASTAROT must still wait 14 days before adopting a new Segal release.

Wait 14 days from publication before adopting tools or pinning dependencies.
Check every addition and upgrade in Cargo.lock, including transitive crates.
Only the owner can approve exceptions. [#238](https://github.com/kein5/segal/pull/238)
records the 21 December approval for `cpui`, `cpui-icons` and `cpui-render` at 0.4.2.
[Decision 399, question 5](https://github.com/kein5/segal/pull/230#issuecomment-7835169655)
waives the wait only for dependencies resolved by a fresh user install.

Segal 0.6 defaults to CPUI 0.5.0. The optional `cpui-04` feature supports
0.4.1 through 0.4.3 with default features off. The lockfile selects 0.4.2 for that feature.
CPUI types cross public signatures.
Document each SEGAL and CPUI pair. Test the next pair in a downstream app
before changing the range. Treat a change that excludes current callers as
breaking. Use patch releases for compatible fixes, a new minor for breaking
changes before 1.0 and a new major afterward. Deprecate for at least one
release and provide a migration example. Check every reachable public item,
including reexports, struct literals and exhaustive matches. Keep experimental
code in examples or private modules. Promise preset IDs, role meanings,
documented interactions and reduced motion. Pixel positions, internal fixture
keys and animation samples can change within those guarantees.

Use the [interactive catalog](../showcase/index.html) for discovery and
visual comparison. Its generated samples and image fallback cannot prove a
downstream application builds.

## What we can claim today

### Segal 0.1.0 with CPUI 0.4.2, 21 December 2026

See the [platform table](../README.md#platform-coverage) for current coverage.
The [independent reader](stage1-compatibility.md) verified keyboard navigation,
preference retention and theme selection with the Git dependency from #238.
[#237](https://github.com/kein5/segal/pull/237) brought in the upstream X11
fix. The README app showed the checked box without input on Xvfb with
software rendering. This check does not establish physical desktop support.

### Historical checks with CPUI 0.4.0, 18 December 2026

These checks ran on CachyOS Linux x86_64 with rustc 1.100.1 against
[the source at 4e5e22a](https://github.com/kein5/segal/tree/4e5e22a313f5fe66f1d079b495e19cbf96704f80)
from [#217](https://github.com/kein5/segal/pull/217). They establish no
minimum OS version and do not validate a published crate.

| Target | Command | Result and limit |
| --- | --- | --- |
| Linux x86_64 | `cargo test --locked` | 157 library tests, 3 gallery tests and 4 doctests passed. |
| Windows x86_64 | `cargo check --locked --target x86_64-pc-windows-msvc --lib --example gallery` | Type check passed. No linking or Windows run. |
| Web via WASM | `cargo build --locked --release --target wasm32-unknown-unknown --example showcase` | Showcase built. No browser run. |
| macOS, iOS, Android | None | Unconfirmed for this revision. |

Separate Xwayland gallery runs used [#211 at ce983c8](https://github.com/kein5/segal/pull/211).
They covered [resizing and 125% UI scale](https://github.com/kein5/segal/pull/219),
[Japanese input with Mozc](https://github.com/kein5/segal/pull/220) and
[font fallback](https://github.com/kein5/segal/pull/221).

### Historical CPUI 0.3.0 proposal, 17 December 2026

The upstream column follows [CPUI 0.3.0's platform table](https://github.com/DEEIX-AI/cpui/tree/6987c46fff839ce23111bcb3754d167e0b4d6978#platforms).
Its minimum versions describe CPUI. SEGAL has no independent minimum OS
guarantee. The last column limits each claim to the evidence available on
17 December 2026.

| Target | CPUI | SEGAL | Evidence and limit |
| --- | --- | --- | --- |
| Windows | Verified, Windows 10 | Demonstrated | [Passing CI](https://github.com/kein5/segal/actions/runs/49948024392) on `windows-latest` covers builds and tests. No Windows 10 desktop session recorded. |
| macOS | Verified, macOS 13 | Unconfirmed | [CI](../.github/workflows/test.yml) lacks a macOS runner. A [font list test](../src/fonts.rs) can run on another OS. |
| Linux | Verified, glibc 2.28 | Demonstrated | [Passing CI](https://github.com/kein5/segal/actions/runs/49948024392) on `ubuntu-latest` covers builds and tests. No glibc floor or display server guarantee. |
| iOS | Experimental, iOS 16 simulator | Unconfirmed | No SEGAL iOS build or interaction run in [CI](../.github/workflows/test.yml). |
| Android | Experimental, Android 8 / API 26 emulator | Unconfirmed | No SEGAL Android build or interaction run in [CI](../.github/workflows/test.yml). |
| Web via WASM | Unlisted, [browser backend present](https://github.com/DEEIX-AI/cpui/blob/6987c46fff839ce23111bcb3754d167e0b4d6978/crates/cpui/src/platform/web.rs) | Demonstrated | [Pages build and deployment](https://github.com/kein5/segal/actions/runs/49948809713) and [published catalog](https://kein5.github.io/segal/) establish a deployed WASM example. No browser compatibility matrix. |

Use **Unconfirmed** when SEGAL lacks target evidence. **Demonstrated** names
a specific passing job or deployed example. **Experimental** requires an
end-to-end SEGAL smoke test on a named target with documented gaps. Reserve
**Verified** for a CPUI verified target with required SEGAL CI, a passing
release smoke test and recorded OS versions. Claim only the configurations
tested. Keep mobile and Web at most Experimental while upstream lacks
Verified status. Link each claim to its last passing revision, runner or
device, and limitations. Downgrade it if coverage lapses.

### Tests that change those claims

- **Desktop.** Add macOS to [the test matrix](../.github/workflows/test.yml)
  and extend the dependency audit targets. Run the independent app on all
  three systems. Test Tab, Space, Escape, focus restoration, Japanese input,
  font fallback, resizing, scale changes and reduced motion. Record the
  window system on Linux. Exercise the optional custom frame separately
  for drag, maximize, restore and close. Use system decorations by default.
  Repeat on each advertised minimum before publishing a minimum.
- **Web.** Keep [the Pages build](../.github/workflows/pages.yml) for
  `wasm32-unknown-unknown` and match the binding CLI to the lockfile.
  On relevant PRs load the built site in Chromium, Firefox and WebKit.
  Assert [the live frame](../showcase/live.html) remains after first paint,
  operate a control, switch presets without losing state, then leave by
  keyboard. Block WASM separately and expect the image fallback. Test
  resize, focus, composition and assistive technology before claiming parity.
  Disclose the canvas and one event loop per detail page. Ship licensed
  [font bytes](../examples/showcase.rs) for each required script. CPUI can load
  [only embedded font data on Web](https://github.com/DEEIX-AI/cpui/blob/6987c46fff839ce23111bcb3754d167e0b4d6978/crates/cpui-render/src/text/font_path.rs).
  Check glyph coverage beyond the demo subset. CPUI paste reads
  only text copied within that instance. Browser writes can fail even in a
  secure context. Explain this beside the sample and test an external paste.
- **Mobile.** Add host projects for an iOS simulator on macOS and an Android
  emulator on Linux. Compile, link, install and launch each on relevant PRs.
  Open settings, scroll, tap the smallest action, edit Japanese text and
  dismiss a dialog. Archive the device image, screenshots and results.
  Require a real phone and tablet run per advertised platform before a
  release claim covering both sizes.

  Have the host supply safe insets, scale and keyboard bounds. Apply them
  once at the root. Omit `title_bar` and desktop window actions. Stack rows
  by available width after insets, including split view and rotation. Use
  minimum touch targets of 44 by 44 pt on iOS and 48 by 48 dp on Android.
  Allow 8 dp between Android targets. Test larger system text. Enlarge hit areas without overlap even at the lowest UI scale.
  Leave essential help visible or tap-accessible. Test drag cancellation,
  hardware keyboard focus and platform Back or dismissal. Scroll the
  focused field above the software keyboard. Verify composition, candidate
  selection, commit and cancel without triggering a shortcut or double
  submission. Check VoiceOver and TalkBack names and focus order.

## Delivery order

Each row can ship independently once its prerequisites pass. Stop at the
last passing claim if a target fails.

| Stage | Exit check | New claim |
| --- | --- | --- |
| 1. Capture compatibility | Compare the original fixture, isolate dialog motion, compile the independent settings app against a pinned revision and record the current target jobs. | A second project can use the crate at that revision. |
| 2. Separate application policy | Add the preset API and compatibility wrappers, test a temporary ASTAROT dependency override and compare existing dark output. Update public descriptions in a separate PR after approval. | A CPUI kit usable without ASTAROT configuration. |
| 3. Release and migrate | Check the package, publish after approval, then repeat the consumer build. Observe the age rule before ASTAROT adopts Segal and run its package checks. | An installable release with one confirmed downstream application. |
| 4. Add light mode | Pass the twelve theme combinations and mode switches in the app and catalog. | Six presets with light and dark modes. |
| 5. Verify desktop | Require each OS job and record the release checks above. Promote targets individually. | Verified desktop configurations by OS and version. |
| 6. Exercise WASM | Require live and fallback checks for each named browser and publish the limitations. | Experimental Web support for the passing browser matrix. |
| 7. Exercise mobile | Pass each host build and input scenario independently. Publish device records and open gaps. | Experimental iOS or Android support only where tested. |

Let ongoing component work continue against existing entry points. Give the
migration a single owner for exports, token mappings and fixtures. Land
additive helpers before changing callers. Keep generated catalog files with
the component change that produced them. Separate CI changes by target.
Before each handoff, compare the current main branch with the pinned consumer,
rerun the affected checks and regenerate samples if inputs changed. Schedule
removals after both consumers have migrated. A failed platform job blocks
that claim without holding up unrelated component work.
