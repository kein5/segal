# Compatibility checks for the settings app

On 21 December 2026 the independent reader built on x86-64 Linux with
Rust 1.100.1 against [#238 at 0f4e1d8](https://github.com/kein5/segal/commit/0f4e1d8700b01af35bd70c56ff58f8d228239bac).
Cargo resolved one workspace member, one Git copy of segal-cpui 0.1.0
and one crates.io CPUI 0.4.2. All 317 registry entries matched the seed
lockfile. None were yanked. Only `cpui`, `cpui-render` and `cpui-icons`
0.4.2 needed the approved 14-day exception.

The reader's offscreen keyboard test passed. All 198 root tests passed
(171 library, 2 integration, 3 gallery, 16 items and 6 doctests). Formatting
and Clippy passed in both workspaces.

Four seconds after launch, before any input, the 760×360 reader showed
both unchecked boxes and the `dark_plum` theme on an isolated Xvfb
21.1.16 display with software rendering. Tab focused **Show page numbers**.
Two Space presses checked it and restored the original state.
This check does not establish
physical desktop behavior or installation of Segal from crates.io.

## Reproduce the dependency check

Run these commands at the SEGAL repository root. Seed Cargo with the
revision's lockfile so that it can reuse the same registry versions.
The app has its own workspace and depends on SEGAL by Git revision.

```sh
app=$(mktemp -d)
cp -R tests/settings/. "$app/"
cp rustfmt.toml "$app/"
git show 0f4e1d8700b01af35bd70c56ff58f8d228239bac:Cargo.lock > "$app/original.lock"
cp "$app/original.lock" "$app/Cargo.lock"
cargo metadata --manifest-path "$app/Cargo.toml" --format-version 1 > "$app/metadata.json"
diff -u "$app/original.lock" "$app/Cargo.lock"
```

At the pinned revision the only changes were the new app entry, SEGAL's
Git source and the removal of SEGAL's direct development dependency on
wasm-bindgen. Check the versions in both lockfiles before running these
commands. Review publication dates before building.

```sh
cargo test --locked
cargo build --locked --manifest-path "$app/Cargo.toml"
cargo test --locked --manifest-path "$app/Cargo.toml"
cargo fmt --manifest-path "$app/Cargo.toml" --check
cargo clippy --locked --manifest-path "$app/Cargo.toml" --all-targets -- -D warnings
```

The [reader](../tests/settings/src/main.rs) keeps preferences in memory.
Tab and Space turn on page numbers and reduced motion. Tab moves to the
theme chooser. Down, Down and Enter select another preset. The test checks
that the background changes, page numbers stay on and CPUI motion stays at zero.

## Regression checks

The [fixture test](../tests/theme_fixture.rs) fingerprints the original
[TypeScript output](https://github.com/kein5/segal/blob/0ad916d69937f0c2c7a8d56dc9629dc8cf12629f/tests/data/theme_tokens.txt).
The existing theme tests compare presets, derived tokens and the custom
color sweep with that file.

The [dialog check](../src/widgets.rs) follows
[ASTAROT's test](https://github.com/kein5/astarot/blob/b4f5ec527849504e82aab5cb9546b9f91f247e22/native/segal-cpui/src/widgets.rs).
It reads the panel's top edge on opening and 12 frames later. The panel
must rise with motion enabled and stay level with reduced motion.
A progress bar behind the panel can change the frame on its own.

## Recorded jobs

These jobs passed on earlier revisions. None ran the independent reader.

| Target | Revision | Passing jobs | Limit |
| --- | --- | --- | --- |
| Linux | `1d4f805` | [ubuntu-latest](https://github.com/kein5/segal/actions/runs/49957912771/job/153985638807) ran fmt, Clippy and tests. [cargo deny](https://github.com/kein5/segal/actions/runs/49957912771/job/153985638827) checked dependencies. | No display server or minimum glibc check. |
| Windows | `1d4f805` | [windows-latest](https://github.com/kein5/segal/actions/runs/49957912771/job/153985638289) ran fmt, Clippy and tests. | No desktop session or minimum OS check. |
| Web | `17995a5` | [ubuntu-latest](https://github.com/kein5/segal/actions/runs/49889923334/job/153759594407) built the catalog for `wasm32-unknown-unknown`. [Pages](https://github.com/kein5/segal/actions/runs/49889923334/job/153817051581) deployed it. | No browser interaction check. |

macOS, iOS and Android remain unconfirmed. The current workflows have no
SEGAL job for those platforms.
