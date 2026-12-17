# Show the first frame on X11

CPUI 0.4.0 presents the first frame while the window is still hidden.
X11 can discard those pixels. When the window becomes visible, CPUI sees
no change in the UI and skips presentation. Tab changes the focus ring,
so the next frame reaches the window.

The patch restores the X11 behavior of CPUI 0.3.0. The presenter already
tracks whether the window system keeps untouched pixels. On X11 it must
send the full buffer on redraw even when the UI has no changes.

## Apply the fix in the application

Cargo reads dependency overrides at the workspace root. Installing Segal
alone cannot apply this patch. In a clean directory outside the application,
set `SEGAL` to the absolute path of this Segal checkout and run these commands.

```sh
git clone --depth 1 --branch v0.4.0 https://github.com/DEEIX-AI/cpui.git
git -C cpui apply --directory=crates/cpui-render "$SEGAL/tests/x11/cpui-render-0.4.0.patch"
RENDER="$PWD/cpui/crates/cpui-render"
```

In the [Getting started](../../README.md#getting-started) project, build
with both local paths. For an application that already resolves Segal,
omit the first override.

```sh
cargo build --config "patch.crates-io.segal-cpui.path='$SEGAL'" \
            --config "patch.crates-io.cpui-render.path='$RENDER'"
```

Use the same overrides for subsequent Cargo commands. Once Segal and the
application select a CPUI release that fixes X11 presentation, remove the
renderer override and run the test again with the released dependency.

## Check the window

On a Wayland desktop with Xwayland, xdotool, GNU timeout and ImageMagick 7,
run the following command in the example project. The demo uses the system
fonts selected by Segal's default font configuration.

```sh
"$SEGAL/tests/x11/first-frame.sh" "${CARGO_TARGET_DIR:-target}/debug/segal-demo"
```

The test starts a private Xwayland server without a window manager. It
compares the initial 800×600 window with the same area after a resize to
820×610. Both captures must show content. No keypress precedes the comparison.

For the keyboard check, launch the demo again. Before resizing, verify that
**Show notifications** starts checked, Tab shows the focus ring, Space clears
the check mark and another Space restores it. Resize and verify that the
check mark remains visible.
