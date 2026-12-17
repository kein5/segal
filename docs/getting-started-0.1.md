# Verify the Segal 0.1.0 README example

On 18 December 2026, the example built and ran on CachyOS Linux x86_64
with rustc 1.100.1. The keyboard test used nested Xwayland without a window manager.
It covered local Segal source only. Installation from crates.io and other
platforms remain unverified.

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

The Space key worked as documented. The cause of the black initial capture is unknown.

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
