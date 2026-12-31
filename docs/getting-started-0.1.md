# Verify the Segal 0.1.0 README example

## CPUI compatibility

Segal 0.6.0 defaults to CPUI 0.5.0. For CPUI 0.4.1 through 0.4.3, disable
default features and enable `cpui-04`. See the [dependency examples](../README.md#getting-started).

### Checks on the 0.5.1 checkout

| Segal checkout | CPUI | Windows x86-64 (GNU) |
| --- | --- | --- |
| 0.5.1 | 0.4.1 | Workspace build, tests and native showcase build passed |
| 0.5.1 | 0.4.2 | Workspace build, tests and native showcase build passed |

The 0.5.1 checkout supported either version as a local path dependency.
The [published 0.5.1 crate](https://crates.io/crates/segal-cpui/0.5.1) requires CPUI 0.4.2.
See the [test setup](../README.md#cpui-compatibility) for the renderer and icon versions.

## Original 0.1.0 run

On 18 December 2026, the example built and ran on CachyOS Linux x86_64
with rustc 1.100.1. The keyboard test used nested Xwayland without a window manager.
The tests used a local checkout and an unpacked Segal archive. Installing
Segal from crates.io and running on other platforms remain unverified.

## Build the example

1. Set `SEGAL` to the absolute path of a checkout of
   [PR #217 at 4e5e22a](https://github.com/kein5/segal/tree/4e5e22a313f5fe66f1d079b495e19cbf96704f80).
2. Outside the checkout, run `cargo new --vcs none segal-demo` and enter `segal-demo`.
3. Copy the dependencies from [Getting started](https://github.com/kein5/segal/blob/4e5e22a313f5fe66f1d079b495e19cbf96704f80/README.md#getting-started)
   into `Cargo.toml`. Keep `cpui = "=0.4.0"` and `segal-cpui = "=0.1.0"`.
4. Replace `src/main.rs` with the Rust example unchanged.
5. Build with the local Segal checkout and launch the binary on the Xwayland display.

   ```sh
   cargo build --config "patch.crates-io.segal-cpui.path='$SEGAL'"
   env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET "${CARGO_TARGET_DIR:-target}/debug/segal-demo"
   ```

## Check the window and keyboard input

| Action | Observed result |
| --- | --- |
| Focus **Settings**, move the pointer inside, and wait four seconds without pressing a key. | The window capture was black. |
| Press Tab. | **Show notifications** appeared checked. |
| Press Space. | The checkbox cleared. |
| Press Space again. | The check mark returned. |

In a separate run, resizing **Settings** from 800×600 to 820×610 before the first keypress also revealed the checked checkbox.

The Space key worked as documented. [PR #226](https://github.com/kein5/segal/pull/226)
traced the black window to CPUI 0.4.0. X11 can discard pixels drawn before
the window appears. CPUI skips sending the frame again if the UI is unchanged.

### Compare startup without input

The test launched the same binary three times per environment and checked
**Settings** about seven seconds after each launch. It sent no input and
made no explicit focus request.

| Environment | Observations |
| --- | --- |
| Nested Xwayland without a window manager | All three 800×600 captures were entirely black. |
| Xwayland under KDE Plasma's KWin | All three windows had `_NET_WM_STATE_HIDDEN`. No capture was available. |

In a separate KWin run, `XGetWindowAttributes` reported `IsUnmapped` before
and after an activation request. The initial appearance on KWin’s Xwayland remains unknown.

### Check the native Wayland frame

With `DISPLAY` unset and `WAYLAND_DEBUG=client`, the same demo attached an
800×600 buffer and committed the surface before any test input. Three seconds
after launch, one of the demo's two `softbuffer` shared memory buffers showed
**Show notifications** checked. This confirms that the app drew the checkbox.
The trace and buffer inspection cannot confirm what appeared on screen.

### Check the X11 workaround with the Segal archive

The demo used the unpacked `segal-cpui-0.1.0.crate` from `4e5e22a` as its
local Segal dependency. On nested Xwayland, the
[first-frame test from #226](https://github.com/kein5/segal/blob/b5f88facfb3ffd8c7e41396c3ff91b09456e5a17/tests/x11/README.md)
ran once per build before any keypress. It compared the initial 800×600
window with the same area after resizing to 820×610.

With `cpui-render` 0.4.0 from crates.io, the captures differed. When the
application overrode that dependency with the patched 0.4.0 renderer, the
captures matched and showed content. The Segal archive alone does not
apply the override.
