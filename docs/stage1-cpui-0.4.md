# Stage 1 compatibility for Segal 0.1.0

This record covers the original CPUI 0.4.0 target. The 0.4.2 pin needs
a separate downstream check. The Stage 1 decision covered the independent settings app in
[draft #149](https://github.com/kein5/segal/pull/149). That was decided on
18 December 2026 at 02:46 JST. Running the old 0.3.0 check after
26 December was not chosen, and neither was recording both versions.
#211 has since landed CPUI 0.4.0 on main.

| Check | Status and evidence |
| --- | --- |
| The [original 0.3.0 check](https://github.com/kein5/segal/blob/bd3fd4cfe16050f2800ea127241aebf071906ea8/docs/stage1-compatibility.md) | Not chosen. A run against Segal `2af9315` would cover CPUI 0.3.0 only. The draft records dependency resolution there. Its build and keyboard test did not run on that version, and they will not. |
| The 0.4.0 check against [#211 at ce983c8](https://github.com/kein5/segal/blob/ce983c8696684ac0087815c4ec2626f6a0d7bb95/Cargo.toml) | Chosen. A passing run would show that a separate Git consumer can build and use the settings controls with CPUI 0.4.0. The published crate would still need its own check. |

There is no need to wait for the 0.3.0 age check the draft scheduled for
26 December 2026 at 07:21 UTC. Rebase the #149 branch onto main, move its
pins to CPUI 0.4.0, and push a new commit without `[skip ci]` so CI runs.
#149 stays a draft until that work happens, and Stage 1 closes only when
the app builds and the tests pass. The approved 14-day exception covers
CPUI 0.4.0 only. Other dependencies and tools still need an age check, so
do not raise them along the way.

## What the 0.4.0 run requires

Copy the [reader workspace](https://github.com/kein5/segal/tree/bd3fd4cfe16050f2800ea127241aebf071906ea8/tests/settings)
outside the Segal checkout. In that copy, change both the direct `cpui`
pin to `=0.4.0` and the `segal-cpui` Git revision to
`ce983c8696684ac0087815c4ec2626f6a0d7bb95`. The reader passes CPUI values
such as `Ui` across the crate boundary. Two CPUI versions give those types
different identities.

Seed the copy with that revision's [Cargo.lock](https://github.com/kein5/segal/blob/ce983c8696684ac0087815c4ec2626f6a0d7bb95/Cargo.lock).
In the copy, run `cargo metadata --format-version 1`. Check the Git revision,
a single resolved `cpui` package at 0.4.0 and the lockfile diff before
running `cargo build --locked` and `cargo test --locked`.
The [Linux and Windows jobs](https://github.com/kein5/segal/blob/ce983c8696684ac0087815c4ec2626f6a0d7bb95/.github/workflows/test.yml)
run tests at the repository root. They skip the reader's separate workspace.

The [offscreen test](https://github.com/kein5/segal/blob/bd3fd4cfe16050f2800ea127241aebf071906ea8/tests/settings/src/main.rs)
sends Tab, Space, Tab, Space, Tab, Down, Down, Enter. Page numbers must
stay enabled, the background must change and CPUI motion must remain zero.
Desktop startup and real keyboard input remain unverified.

## Regression checks in the draft

- The original `0ad916d` and `ce983c8` share the same Git blob for
  `tests/data/theme_tokens.txt` (`23c10f5d48821fd32fc2c6d8bdf795eee181c9ae`).
  Comparing generated theme colors with those bytes still requires the theme tests.
- The draft's `src/widgets.rs` patch passed `git apply --check` against
  `ce983c8`. The patched test has not run on that revision. It tracks the
  dialog's top edge to isolate it from the moving progress bar behind it.
  The panel should rise over 12 frames and stay level with reduced motion.
