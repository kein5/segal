#!/usr/bin/env bash
# Run the Getting started binary on its own X server without a window manager.
set -euo pipefail
demo=${1:?Pass the path to the README demo binary}
tmp=$(mktemp -d)
cleanup() {
    for pid in "${app:-}" "${server:-}"; do
        [[ -n $pid ]] || continue
        kill "$pid" 2>/dev/null || true
        wait "$pid" || true
    done
    rm -rf "$tmp"
}
trap cleanup EXIT
Xwayland -displayfd 3 -geometry 1100x800 -nolisten tcp -noreset 3>"$tmp/display" &
server=$!
for _ in {1..100}; do
    [[ -s $tmp/display ]] && break
    sleep .05
done
read -r number <"$tmp/display"
export DISPLAY=":$number"
unset WAYLAND_DISPLAY WAYLAND_SOCKET
"$demo" &
app=$!
window=$(timeout 10 xdotool search --all --sync --onlyvisible --pid "$app" --name '^Settings$')
xdotool windowfocus "$window" mousemove --window "$window" 350 300
sleep 4
import -silent -window "$window" "$tmp/initial.png"
xdotool windowsize --sync "$window" 820 610
sleep 1
import -silent -window "$window" "$tmp/resized.png"

# The checkbox stays at the top left. Use this run's resized pixels as the
# reference so the test needs neither a bundled font nor a golden image.
[[ $(magick identify -format '%wx%h' "$tmp/initial.png") == 800x600 ]]
[[ $(magick identify -format '%wx%h' "$tmp/resized.png") == 820x610 ]]
magick "$tmp/resized.png" -crop 800x600+0+0 +repage "$tmp/reference.png"
if [[ $(magick identify -format '%k' "$tmp/reference.png") -le 1 ]]; then
    echo 'The resized window is blank.' >&2
    exit 1
fi
if ! magick compare -metric AE "$tmp/initial.png" "$tmp/reference.png" null: 2>"$tmp/diff"; then
    echo "The first frame differs from the resized window. ImageMagick reported $(cat "$tmp/diff")." >&2
    exit 1
fi
echo 'The initial frame matches the visible content after resize.'
