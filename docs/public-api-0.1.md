# Segal 0.1.0 public API review

The 0.1.0 target is dark mode only with CPUI 0.4.0. This inventory covers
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
- No public identifier contains `ASTAROT`. The crate introduction, the
  `components` and `tokens` module docs, both `dark_studio` constructors,
  and `FontConfig::from_user_family` still describe ASTAROT ownership or settings.
  The reference in `widgets::destructive_confirm_theme` is private.
- Applications can depend on product conventions without importing an
  ASTAROT name. Examples include `SegalPalette::speaker_a` through
  `speaker_d`, the `local` and `translations` arguments of `message_bubble`,
  and the saved preset strings accepted by `ThemeColors::for_setting`.
  Changing those fields or the meaning of saved values affects existing callers.

## Reproduce the inventory

In a clean checkout of `ce983c8696684ac0087815c4ec2626f6a0d7bb95`, run
`cargo doc --locked --no-deps --lib`. Open `target/doc/segal_cpui/index.html`.
Compare its re-exports with the items defined on each module page. Count
functions, constants, structs, enums, and traits. Exclude module headings,
re-exports, methods, fields, and variants from the definition count.
