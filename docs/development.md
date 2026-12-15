# Developing SEGAL

Start with the [SEGAL design rules](../README.md) and the decisions in the relevant design document, including §8 where applicable. If the Rust implementation differs, follow the current code and flag the discrepancy in the PR. Keep any proposal to change an existing decision explicit.

## Development tools

[Install mise](https://mise.jdx.dev/getting-started.html) and activate it in your shell.
Review [mise.toml](../mise.toml), then run `mise trust` and `mise install rust cocogitto cargo-deny`
from the repository root to install the tools used by CI.

## Static showcase

Open [the showcase](../showcase/index.html) in a browser from a local checkout.
No server or package install is needed. Choose **Theme** to compare the native previews, token colors and motion
marker across all presets at the default scale. Use the native gallery below for interactive controls.

When adding a component, register one `sample!` in [the generator](../examples/showcase.rs)
with a unique file name, title, purpose and working Rust example. Keep the sample
within 300 × 144 logical pixels. From the repository root run
`cargo run --locked --example showcase` after changing a sample, the theme or motion.
Commit the updated PNGs and [sample data](../showcase/samples.js) alongside the source.
Check the local detail page and compare the inventory in [PR #35](https://github.com/kein5/segal/pull/35).
Host fonts can affect text rendering.

The generator renders each example at 2× through CPUI Offscreen for every preset.
Dark Studio PNGs stay at the site root. Other presets use a subdirectory named
after their Rust preset ID. Commit those directories too. The generator exports both
color scales, sizes at 100% and 41 samples per motion cycle for each motion setting.
The browser interpolates those samples on a marker and plays one cycle per click.
The [Pages workflow](../.github/workflows/pages.yml) publishes the checked-in
showcase at [GitHub Pages](https://kein5.github.io/segal/) when the site, its logo
or the workflow changes on `main`. It copies the shared logo into the artifact and
adjusts its path there. To redeploy, run **Deploy SEGAL showcase** on `main` from Actions.

## Component gallery

Run `cargo run --locked --example gallery` to preview settings, progress bars and
a status message. Choose a preset and a UI scale, then resize the window to see
the rows stack. Turn on **Reduce motion** to stop the moving progress segment.
Choose **Reset theme and scale…** to try the confirmation dialog. Escape keeps your
choices. Confirming restores Dark Studio at 100% and preserves **Reduce motion** and the notification tone.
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

[CI](../.github/workflows/test.yml) runs `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` on Ubuntu and Windows for PRs targeting `main`. On Ubuntu, `cargo deny --locked check` checks advisories, licenses, duplicate versions and sources for both targets against [deny.toml](../deny.toml). For theme calculation changes, run `cargo test --locked theme_reference` against the [original ASTAROT snapshot](../README.md#tests) before reviewing any expected differences.

Use `maintain-verification-skill` when behavior or test names change. Update the expected result, test and reproduction steps together, then rerun the check.

## Skill sources

The shared [skills directory](../skills/) contains a selection from [backnotprop/pstack](https://github.com/backnotprop/pstack/tree/94ebba6275c36a116d99b2057deb94ae8123bcd4/skills) under its [MIT license](pstack-LICENSE). Both `.agents/skills` and `.claude/skills` are relative symlinks to `../skills`. When updating, copy the selected directories from one revision into `skills/` once and update the revision link.

The selection also includes [`poteto-mode`](../skills/poteto-mode/SKILL.md) and its [helper scripts](../skills/poteto-mode/scripts/).
