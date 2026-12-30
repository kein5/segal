"""Run with --sync to refresh the inline English fallback after editing en.json."""
import json
import sys
from pathlib import Path

site = Path(__file__).resolve().parents[1] / "showcase"
english = (site / "i18n/en.json").read_text().strip()
source = json.loads(english)
index = site / "index.html"
before, rest = index.read_text().split('<script id="english" type="application/json">')
old, after = rest.split('</script>', 1)
embedded = english.replace("<", r"\u003c")
if "--sync" in sys.argv:
    index.write_text(before + '<script id="english" type="application/json">' + embedded + '</script>' + after)
elif old != embedded:
    print("::warning::Run python3 scripts/showcase_i18n.py --sync")
for lang in ("ja", "zh-Hans", "zh-Hant", "ko"):
    entries = json.loads((site / f"i18n/{lang}.json").read_text())
    for key in sorted(source.keys() ^ entries.keys()):
        print(f"::warning::{lang} {'extra' if key in entries else 'missing'} {key}")

if "--base" in sys.argv:
    import subprocess

    base = sys.argv[sys.argv.index("--base") + 1]
    previous = subprocess.run(["git", "show", f"{base}:showcase/i18n/en.json"],
                              capture_output=True, text=True, check=False)
    if previous.returncode == 0:
        old_source = json.loads(previous.stdout)
        for key, value in source.items():
            if key in old_source and old_source[key] != value:
                print(f"::notice::English changed, review translations for {key}")
