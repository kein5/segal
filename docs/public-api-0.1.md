# Segal 0.1.0 public API review

## CPUI compatibility

Segal 0.7.1 defaults to CPUI 0.5.0. For CPUI 0.4.1 through 0.4.3, disable
default features and enable `cpui-04`. See the [dependency examples](../README.md#getting-started).

### Checks on the 0.5.1 checkout

| Segal checkout | CPUI | Windows x86-64 (GNU) |
| --- | --- | --- |
| 0.5.1 | 0.4.1 | Workspace build, tests and native showcase build passed |
| 0.5.1 | 0.4.2 | Workspace build, tests and native showcase build passed |

Use the same CPUI version on both sides of the API boundary.
The [published 0.5.1 crate](https://crates.io/crates/segal-cpui/0.5.1) requires CPUI 0.4.2.
See the [test setup](../README.md#cpui-compatibility) for the renderer and icon versions.

## Scope of the 0.1.0 inventory

The 0.1.0 target is dark mode only with CPUI 0.4.2. This inventory covers
[the CPUI upgrade in #211](https://github.com/kein5/segal/commit/ce983c8696684ac0087815c4ec2626f6a0d7bb95).
The manifest at that revision still declares version 0.0.0.

## Public paths

| Defining module | Definitions | What callers use |
| --- | ---: | --- |
| `components` | 13 | Settings rows, groups, and status messages |
| `conversation` | 7 | Search, history scrolling, and message bubbles |
| `fonts` | 11 | Font discovery, selection, and fallback |
| `motion` | 5 | Presets, curves, and playback |
| `themes` | 5 | Preset identifiers and custom colors |
| `title_bar` | 11 | Window frame, metrics, and button actions |
| `tokens` | 13 | Palette, typography, spacing, scaling, and motion |
| `widgets` | 51 | Controls, dialogs, navigation, and feedback |

The eight modules define 116 public items. The [crate root](../src/lib.rs)
re-exports 115. Count `ReadoutTone` once under `tokens` even though
`components` also re-exports it.

**Decided in judgment set 395.** `fonts::BUNDLED_FONT_CANDIDATES` is part
of the public contract, and it lives only under `fonts::`. It stays the
only definition without a crate-root re-export: the root does not gain one,
and it does not become private before 0.1.0. Callers import the ordered
filename list through `segal_cpui::fonts` and can depend on the same search
order as `FontStrategy::discover_bundled_in`.

## Compatibility with applications

- Public signatures expose CPUI types. For example, `SegalPalette` fields use
  `cpui::Color` and `SegalTheme::to_cpui_theme` returns `cpui::Theme`.
  A consumer that passes these values to CPUI needs a matching CPUI version.
- No public identifier contains `ASTAROT`. The crate introduction in #211
  mentioned ASTAROT. [The 0.1.0 candidate in #217](https://github.com/kein5/segal/commit/4e5e22a313f5fe66f1d079b495e19cbf96704f80)
  removed that reference. The `components` and `tokens` module docs,
  both `dark_studio` constructors,
  and `FontConfig::from_user_family` still describe ASTAROT ownership or settings.
  The reference in `widgets::destructive_confirm_theme` is private.
- Applications can depend on product conventions without importing an
  ASTAROT name. Examples include `SegalPalette::speaker_a` through
  `speaker_d`, the `local` and `translations` arguments of `message_bubble`,
  and the saved preset strings accepted by `ThemeColors::for_setting`.
  Changing those fields or the meaning of saved values affects existing callers.

## Saved theme IDs in 0.7.0

Migrate `lilac` to `indigo`, `lagoon` to `burgundy`, `midnight` to `nocturnal` and
`rose` to `amber`. For the four retired IDs, `ThemeColors::for_setting` returns
the default Graphite palette and `ThemePreset::name` returns the ID verbatim.
The `dark_plum` alias and the Lilac constructors still work.

## Reproduce the inventory

In a clean checkout of `ce983c8696684ac0087815c4ec2626f6a0d7bb95`, run
`cargo doc --locked --no-deps --lib`. Open `target/doc/segal_cpui/index.html`.
Compare its re-exports with the items defined on each module page. Count
functions, constants, structs, enums, and traits. Exclude module headings,
re-exports, methods, fields, and variants from the definition count.

### Check imports against the 0.1.0 archive

An external Rust 2024 library resolved all 232 paths from #211 against
the archive from #217. These cover 116 defining paths, 115 crate-root
re-exports and `components::ReadoutTone`. The paths also matched the
archive’s generated API documentation. The check does not compare
signatures, exercise runtime behavior or test installation from crates.io.

1. Check out `4e5e22a313f5fe66f1d079b495e19cbf96704f80` and run
   `cargo package --offline --locked --no-verify` with dependencies cached.
2. Extract `target/package/segal-cpui-0.1.0.crate` outside the checkout.
   Create a library beside the extracted directory with
   `cargo new --lib --edition 2024 api-consumer`.
3. Under `[dependencies]` in the library's `Cargo.toml`, add
   `cpui = "=0.4.0"` and
   `segal-cpui = { path = "../segal-cpui-0.1.0", version = "=0.1.0" }`.
4. In `src/lib.rs`, import each path from the inventory individually, as in
   `use segal_cpui::components::ReadoutTone as _;`. Run `cargo check --offline`
   in the library directory.
