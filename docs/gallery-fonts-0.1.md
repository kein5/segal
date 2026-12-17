# Japanese font fallback in the Linux gallery

The gallery displayed Japanese with BIZ UDPGothic alone, even when Fontconfig
could find none of the families in [`DEFAULT_LINUX_UI_FONTS`](../src/fonts.rs).
With only DejaVu Sans, Japanese characters appeared as boxes. If users see
boxes, check that the app can find a font with Japanese glyphs.

On 18 December 2026 we tested the [source from #211](https://github.com/kein5/segal/commit/ce983c8696684ac0087815c4ec2626f6a0d7bb95)
on CachyOS Linux (x86_64) under nested Xwayland. This build used CPUI 0.4.0
and Segal 0.0.0 ahead of the dark-only 0.1.0 release.

| Files visible to Fontconfig | Font file mapped by the gallery | Display name field |
| --- | --- | --- |
| `DejaVuSans.ttf` and `NotoSansCJK-Regular.ttc` | `NotoSansCJK-Regular.ttc` | ABC日本語かなカナ |
| `BIZUDPGothic-Regular.ttf` | `BIZUDPGothic-Regular.ttf` | ABC日本語かなカナ |
| `DejaVuSans.ttf` | `DejaVuSans.ttf` | ABC followed by seven missing glyph boxes |

## Repeat the check

1. Build the gallery with `cargo build --locked --example gallery`.
2. For each row, create an empty directory and symlink only the listed
   font files into it. Give each directory a separate Fontconfig file.
   Use absolute paths and omit system includes.

   ```xml
   <fontconfig>
     <dir>/absolute/path/to/fonts</dir>
     <cachedir>/absolute/path/to/cache</cachedir>
   </fontconfig>
   ```

3. Set `config` to the absolute path of that file. Check the available
   families with `FONTCONFIG_FILE="$config" fc-list`. Start a fresh process
   with `FONTCONFIG_FILE="$config" target/debug/examples/gallery`.
4. Scroll to **Input** and click **Display name**. With the field focused,
   send `xdotool type --delay 100 'ABC日本語かなカナ'`. Capture the window
   and check `/proc/<pid>/maps` for font files before closing the gallery.

The captures show which characters rendered. The mappings identify files
in the process without proving which face supplied each glyph. Other
Fontconfig settings and platforms may select different fonts.
