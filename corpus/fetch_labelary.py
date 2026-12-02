#!/usr/bin/env python3
"""Fetch Labelary golden renders for the generated ZPL corpus.

Terms: https://labelary.com/service.html — the API is "free for any use, personal or commercial"
with a 3 requests/second and 5,000 requests/day free limit. Renders are cached (gitignored) and
used only as benchmarks; the product does not call Labelary at runtime.
"""

import pathlib
import re
import sys
import time

import requests

ROOT = pathlib.Path(__file__).resolve().parents[1]
ZPL = ROOT / "corpus" / "zpl"
OUT = ROOT / "corpus" / "labelary"
API = "https://api.labelary.com/v1/printers/8dpmm/labels/{w}x{h}/0/"


def dimensions(text: str) -> tuple[float, float]:
    pw = re.search(r"\^PW(\d+)", text)
    ll = re.search(r"\^LL(\d+)", text)
    width = int(pw.group(1)) / 203 if pw else 4.0
    height = int(ll.group(1)) / 203 if ll else 6.0
    return round(width, 2), round(height, 2)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    files = sorted(ZPL.glob("*.zpl"))
    if not files:
        sys.exit("no ZPL corpus; run corpus/gen_zpl.py first")
    fetched = 0
    for path in files:
        target = OUT / (path.stem + ".png")
        if target.exists():
            continue
        text = path.read_text()
        width, height = dimensions(text)
        response = requests.post(
            API.format(w=width, h=height),
            data=text.encode(),
            headers={"Accept": "image/png"},
            timeout=30,
        )
        if response.status_code != 200:
            print(f"{path.name}: HTTP {response.status_code}: {response.text[:120]}")
            continue
        target.write_bytes(response.content)
        fetched += 1
        time.sleep(0.4)
    print(f"fetched {fetched} new renders into {OUT} ({len(list(OUT.glob('*.png')))} total)")


if __name__ == "__main__":
    main()
