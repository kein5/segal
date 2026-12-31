"""Rebuild the HTML showcase fonts from a pinned Google Fonts snapshot."""
import json
from io import BytesIO
from pathlib import Path
from urllib.request import urlopen

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

site = Path(__file__).resolve().parents[1] / "showcase"
output = site / "fonts"
revision = "2e9ef02b918457d908dda513de90b1f4e8f16936"
source = f"https://raw.githubusercontent.com/google/fonts/{revision}/ofl"


def make_font(family, text):
    axes = "opsz,wght" if family == "Inter" else "wght"
    url = f"{source}/{family.lower()}"
    with urlopen(f"{url}/{family}%5B{axes}%5D.ttf", timeout=120) as response:
        font = TTFont(BytesIO(response.read()), recalcTimestamp=False)
    with urlopen(f"{url}/OFL.txt", timeout=30) as response:
        license_text = b"\n".join(line.rstrip() for line in response.read().splitlines()) + b"\n"

    # Subset before instancing so we only interpolate glyphs that ship.
    options = subset.Options()
    options.name_IDs += [13, 14]
    glyphs = subset.Subsetter(options)
    glyphs.populate(text=text)
    glyphs.subset(font)
    limits = {"wght": (400, 700)}
    if family == "Inter":
        limits["opsz"] = 14
    instantiateVariableFont(font, limits, inplace=True)
    font.flavor = "woff2"
    font.save(output / f"{family}.woff2")
    return set(font.getBestCmap()), license_text


output.mkdir(exist_ok=True)
shared = "".join(path.read_text(encoding="utf8") for pattern in ("*.html", "*.js", "*.css")
                 for path in site.glob(pattern))
catalogs = {path.stem: "".join(json.loads(path.read_text(encoding="utf8")).values())
            for path in (site / "i18n").glob("*.json")}
latin = "".join(chr(i) for i in range(32, 256))
inter, license_text = make_font("Inter", latin + shared + "".join(catalogs.values()))
(output / "Inter-OFL.txt").write_bytes(license_text)

noto_license = None
for locale, region in [("ja", "JP"), ("zh-Hans", "SC"), ("zh-Hant", "TC"), ("ko", "KR")]:
    chars = {c for c in shared + catalogs[locale] if ord(c) not in inter and c.isprintable()}
    covered, license_text = make_font("NotoSans" + region, "".join(sorted(chars)))
    missing = {c for c in catalogs[locale] if c.isprintable() and ord(c) not in (inter | covered)}
    if missing:
        raise ValueError(f"{locale} missing {sorted(missing)}")
    if noto_license is not None and license_text != noto_license:
        raise ValueError("Noto Sans license differs by region")
    noto_license = license_text
(output / "NotoSans-OFL.txt").write_bytes(noto_license)
