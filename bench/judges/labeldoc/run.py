#!/usr/bin/env python3
"""J3 — label document/layout: geometry within the page and 100% decode of rendered symbols."""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

DOC = lib.ROOT / "examples" / "demo-label.json"
EXPECTED = "LOT123"


def check(dpi, tmp):
    layout = lib.cli_json("layout", "--doc", DOC, "--dpi", str(dpi))
    page = layout["pages"][0]
    width = page["width"]
    height = page["height"]
    items = page["items"]
    symbols = [item["Symbol"] for item in items if "Symbol" in item]
    texts = [item["Text"] for item in items if "Text" in item]
    issues = []
    if not symbols:
        issues.append("no barcode in layout")
    for symbol in symbols:
        quiet = symbol["symbol"]["quiet_zone"]["modules"] * symbol["module_size_px"]
        span = symbol["symbol"]["grid"]["width"] * symbol["module_size_px"] + quiet
        if symbol["at"]["x"] + span > width:
            issues.append(f"symbol overflows width: {symbol['at']['x'] + span} > {width}")
        if symbol["at"]["y"] + symbol["height_px"] > height:
            issues.append(f"symbol overflows height: {symbol['at']['y'] + symbol['height_px']} > {height}")
        if symbol["height_px"] <= 0 or symbol["module_size_px"] <= 0:
            issues.append("non-positive symbol geometry")
    png = tmp / f"split-{dpi}.png"
    lib.cli("render", "--doc", DOC, "--out", png, "--dpi", str(dpi))
    decoded = {text for _, text in lib.zxing(png)}
    if EXPECTED not in decoded:
        issues.append(f"render did not decode {EXPECTED!r}: {decoded}")
    return {
        "dpi": dpi,
        "items": len(items),
        "symbols": len(symbols),
        "texts": len(texts),
        "decoded": sorted(decoded),
        "issues": issues,
    }


def main():
    tmp = Path(tempfile.mkdtemp(prefix="j3-"))
    results = [check(203, tmp), check(300, tmp)]
    passed = all(not row["issues"] for row in results)
    lib.emit(
        "J3",
        "; ".join(
            f"{row['dpi']}dpi {'ok' if not row['issues'] else 'FAIL'}" for row in results
        ),
        passed,
        {"results": results},
    )


if __name__ == "__main__":
    main()
