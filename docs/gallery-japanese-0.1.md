# Japanese input in the Segal gallery

On 18 December 2026, the gallery accepted Japanese text through Mozc and
kept it when focus moved to another field. This check used
[the source from #211](https://github.com/kein5/segal/commit/ce983c8696684ac0087815c4ec2626f6a0d7bb95)
with CPUI 0.4.0 and Segal 0.0.0 ahead of the dark-only 0.1.0 release.

The gallery ran on CachyOS Linux (x86_64) under X11 on a nested Xwayland
server. A private Fcitx 5.1.25 session used `fcitx5-mozc-ut` 3.34.6345,
`XMODIFIERS=@im=fcitx` and `LC_ALL=en_US.UTF-8`. The check used `xdotool`
to send keys and captured the screen to verify the results.

## Repeat the check

1. Run `cargo run --locked --example gallery` with the default settings.
   Scroll to **Input** and click **Display name**.
2. Press Ctrl+Space to switch from the US keyboard layout to Mozc.
   Type `nihongo` and press Space. Check that the conversion popup shows
   **日本語**.
3. Press Enter. Check that **日本語** appears in **Display name** and
   stays there after you click **Notes** in **Textarea**.
4. Press Ctrl+Space to switch back. Run `xdotool type '東京かなカナ'`
   with **Notes** focused. Check that the field displays **東京かなカナ**.
   This step sends Unicode text directly.

An earlier run with `fcitx5-remote -o` left the literal text `nihongo`
in the field even though Fcitx reported Mozc. Verify the conversion popup
and the committed text.

This check did not identify which font supplied the glyphs. It did not
cover a physical keyboard, native Wayland, Windows or the packaged crate.
