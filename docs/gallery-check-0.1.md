# Gallery smoke check for Segal 0.1.0

The [component gallery](development.md#component-gallery) passed the launch,
resize and UI scale checks below on 18 December 2026. The check used the
[source snapshot from #211](https://github.com/kein5/segal/commit/ce983c8696684ac0087815c4ec2626f6a0d7bb95)
with CPUI 0.4.0 and Segal 0.0.0 ahead of the dark-only 0.1.0 release.

The test ran on CachyOS Linux (x86_64) with rustc 1.100.1 and an X11
window on a nested Xwayland server. To repeat it, run these commands
from the source root with Cargo's default target directory.

```sh
cargo build --locked --example gallery
target/debug/examples/gallery
```

The documented `cargo run --locked --example gallery` also passed the same checks.

1. Check that **SEGAL gallery** opens at 900 × 720 with `dark_plum`
   and 100% selected. Each selector sits to the right of its label.
2. Resize the window to 620 × 720. The **Theme** and **UI scale**
   selectors move below their labels.
3. Return to 900 × 720. Both selectors move back beside their labels.
4. Click **UI scale**, press Down, then Enter. The selector shows 125%
   and the text and controls grow.

The run used `xdotool` for resizing and input. Window captures confirmed
the layout changes. The scale change was inside the app. Display DPI,
IME input, native Wayland, Windows, other platforms and the packaged
crate remain unverified by this check.
