# Developing SEGAL

Start with the [SEGAL design rules](../README.md) and the decisions in the relevant design document, including §8 where applicable. If the Rust implementation differs, follow the current code and flag the discrepancy in the PR. Keep any proposal to change an existing decision explicit.

## Development tools

[Install mise](https://mise.jdx.dev/getting-started.html) and activate it in your shell.
Review [mise.toml](../mise.toml), then run `mise trust` and `mise install rust cocogitto cargo-deny`
from the repository root to install the tools used by CI.

## Component showcase

Open a component on [GitHub Pages](https://kein5.github.io/segal/) to run its Rust
sample in CPUI on a canvas. Each detail page owns one WebAssembly event loop.
Changing **Theme** keeps input and selection. Leaving the page resets them.
Press Esc to move from the canvas to **Copy code**.

The catalog, [local file view](../showcase/index.html) and failed WebAssembly loads
use native PNGs. No server or package install is needed for those images.

When adding a component, register one `sample!` in [the generator](../examples/showcase.rs)
with a unique file name, title, purpose and working Rust example. Keep the sample
within 300 × 144 logical pixels. A part of a graph screen that is taller by nature
gets the height it needs in `height`. Every sample is drawn in one 268 px column, 16 px
inside the image, so a part that fills its container shows the same margin as the
next one. A sample that needs another width says why in `column`. From the repository
root run `cargo run --locked --example showcase` after changing a part, a sample, the
theme or motion. Commit the updated PNGs and [sample data](../showcase/samples.js)
alongside the source. Check the local detail page and compare the inventory in
[PR #35](https://github.com/kein5/segal/pull/35).

The generator renders each example at 2× through CPUI Offscreen for every preset.
Lilac PNGs stay at the site root, where they were first published, so shared links
keep their picture. Other presets, the default Graphite too, use a subdirectory named
after their Rust preset ID. Commit those directories too. The generator exports both
color scales, sizes at 100% and 41 samples per motion cycle for each motion setting.
The browser interpolates those samples on a marker and plays one cycle per click.

### Committed images stay current

The `renders` job in [CI](../.github/workflows/test.yml) draws the showcase, the
[item-list fixtures](item-list/README.md) and the [node-graph fixtures](node-graph/README.md)
again and fails when a committed file differs by one byte or a new file is missing. A part cannot change while its picture stays
behind. The comparison is exact because nothing a machine owns reaches the pixels:

| Fixed | Why |
| --- | --- |
| Font: the embedded [Noto Sans CJK JP subset](../assets/showcase-jp.otf) for interface and monospaced text | A system font differs between machines, and its line height moves text by a pixel or more. The web build draws with the same file. |
| Size and scale: 300 logical pixels wide at 2× and 144 high unless `height` says otherwise, fixtures at 1× | The catalog shows the images at 300 px on standard and high-density displays. |
| Renderer: CPUI's software renderer through `Offscreen`, one thread, hinting on | No GPU, driver, compositor or core count takes part. Hinting is set because its default differs on macOS. |
| Time: the tooltip and command list samples advance a clock they own, the spinner, skeleton, bottom bar, state mark and working field are drawn with reduced motion, and every other sample is at rest | No frame is caught in the middle of an animation, and no wait or retry is needed. |

Ubuntu on x86-64 is the reference. Regenerate there or on another Linux x86-64
machine. If your machine draws different bytes, download the `renders` artifact of the
failed job and commit its files. Do not relax the comparison. These images show what
the software renderer draws. They do not show a window on a real compositor or GPU.

[Alignment tests](../tests/alignment.rs) measure pixels of the same renders: an icon
is centered on its fill, text on the shape beside it, the resize grip on the strip
that takes the drag, and parts of one height share one corner radius. Their tolerance
is one device pixel.

### Run the WebAssembly build locally

From the repository root with mise active, install the target and CLI once.
Match the CLI to the wasm-bindgen version in Cargo.lock.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version 0.2.130
```

Build and serve the site. To rebuild, stop the server with Ctrl+C and repeat
this block starting at `cargo build`. If you rename or remove assets, use a
fresh output directory to avoid serving old files.

```sh
cargo build --locked --release --target wasm32-unknown-unknown --example showcase
mkdir -p target/site
cp -R showcase/. target/site/
cp docs/brand/icon.svg docs/brand/logo-horizontal-dark.svg docs/brand/logo-horizontal-light.svg target/site/
sed 's|"\.\./docs/brand/|"|' showcase/index.html > target/site/index.html
wasm-bindgen --target web --no-typescript --out-dir target/site/wasm --out-name showcase \
  target/wasm32-unknown-unknown/release/examples/showcase.wasm
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/site
```

Open [Slider](http://127.0.0.1:8000/#components/slider), drag the thumb and
switch to Lilac. Check that the value stays put. Open Input and type a name.
Block the WASM request and reload to check the theme-specific image fallback.

The [Pages workflow](../.github/workflows/pages.yml) compiles the example on
relevant PRs. Only main packages and deploys it. To redeploy, run **Deploy SEGAL
showcase** on main from Actions.

The web build embeds a [Noto Sans CJK JP subset](../assets/showcase-jp.otf)
under the [SIL Open Font License](../showcase/OFL.txt). CPUI cannot use system
fonts on the web. To reproduce the subset with FontTools 4.69.1, use face 0 of
NotoSansCJK-Regular.ttc 2.004 (SHA-256
`b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a`).

```sh
jis=$(python3 -c '
raw = bytes(b for row in range(161, 245) for col in range(161, 255) for b in (row, col))
print(",".join("%04X" % ord(c) for c in raw.decode("euc_jp", "ignore")))
')
pyftsubset NotoSansCJK-Regular.ttc --font-number=0 \
  --unicodes="U+0020-00FF,U+2000-206F,U+3000-30FF,U+FF00-FFEF,$jis" \
  --output-file=assets/showcase-jp.otf
```

## Component gallery

See the [item list and pinned status example](item-list/README.md) for a 100-item list, confirmation, reordering and a compact rail.
The [node graph example](node-graph/README.md) puts a canvas, cards, tools and a details panel on one screen.

Run `cargo run --locked --example gallery` to preview settings, progress bars and
a status message. Choose a preset and a UI scale, then resize the window to see
the rows stack. Turn on **Reduce motion** to stop the moving progress segment.
Choose **Reset theme and scale…** to try the confirmation dialog. Escape keeps your
choices. Confirming restores Graphite at 100% and preserves **Reduce motion** and the notification tone.
In **Notifications**, choose a tone and press **Show notification** to preview it.
The gallery keeps its settings in memory and performs no downloads.

## 1. Confirm the requirement

Use `interrogate` to surface assumptions about callers, states and edge cases. Use `in-your-own-words` to restate the expected behavior and what stays unchanged. For example, when a dialog opens with reduced motion enabled, should it still fade in? Does the change affect existing CPUI widgets too?

## 2. Choose a design

Use `architect` to decide where the behavior belongs. For a large or disputed decision, use `arena` to compare independent proposals against the same constraints. Use `sharpen` to make a vague premise testable and `reframe` to revisit the problem if the premise fails.

For motion, [the preset](../src/motion.rs) defines one cycle. The screen owns time and redraws. A change to the fade duration belongs in the preset or its tokens. A change to when the screen stops requesting frames belongs in the caller.

## 3. Check the impact before editing

Use `how` to trace current behavior and `why` to recover earlier decisions. Use `blast-radius` to list affected callers, shared defaults and failure cases. Pair each risk with a check. For example, changing the fast token affects several fades. Check all presets with both default and custom timings.

## 4. Build small PRs

Start independent work from `main`. When changes depend on one another, put the shared foundation first and base each dependent PR on its prerequisite. Link the prerequisite and describe only the new change in each PR.

Record the decision, the reason, alternatives considered, affected behavior and verification results in the PR body. Use `unslop` to remove vague claims and point reviewers to the code or test that supports each conclusion.

### Commit subjects

Use Conventional Commits for every non-merge commit. Write `type(scope): description`
with a nonempty description after the space. Choose `feat`, `fix`, `docs`, `test`,
`refactor`, `perf`, `build`, `ci`, `chore`, `style` or `revert`. The scope is optional.
Keep it to one nonempty token, such as `fonts`. Place `!` immediately before the
colon for a breaking change.

- `docs: clarify the settings layout`
- `fix(fonts): preserve the family name`
- `feat(motion)!: change the sampling API`

From the repository root, run the
same check as the [commit-conventions job](../.github/workflows/commit-conventions.yml)
before pushing. Substitute the PR base branch for `main` on a stacked PR.

```sh
cog --version
git fetch origin main
cog check origin/main..HEAD
```

CI uses the PR base and head SHAs. [cog.toml](../cog.toml) keeps the eleven default
types and skips merge commits. To reject invalid messages at commit time too, run
`cog install-hook commit-msg` once in your clone. This optional hook runs
`cog verify --file "$1"`. If you already have a commit-msg hook, add that command
to it and propagate failures.

## 5. Verify and maintain the checks

Use the `create-verification-skill` approach to write each acceptance criterion as a starting state, an action and an observable result. Include a repeatable way to check it.

For example, enable reduced motion on the default theme and resolve `OpenDialog`. Expect one 120 ms fade from opacity 0 to 1, with scale fixed at 1 and no horizontal movement. Run the existing check with `cargo test --locked one_switch_removes_all_travel_and_repetition` and confirm the test actually ran.

[CI](../.github/workflows/test.yml) runs `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` on Ubuntu and Windows for PRs targeting `main`. On Ubuntu, the `renders` job redraws the [committed images](#committed-images-stay-current) and `cargo deny --locked check` checks advisories, licenses, duplicate versions and sources for both targets against [deny.toml](../deny.toml). For theme calculation changes, run `cargo test --locked theme_reference` against the [original ASTAROT snapshot](../README.md#tests) before reviewing any expected differences.

Use `maintain-verification-skill` when behavior or test names change. Update the expected result, test and reproduction steps together, then rerun the check.

## Skill sources

For any pstack skill, including poteto-mode, fetch the [pinned revision](agent-tools.md) at the start of the task.
