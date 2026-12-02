#!/usr/bin/env python3
"""J3 — label document/layout: geometry within the page, image/table/repeat items, rotations,
SVG well-formedness, and 100% decode of every rendered barcode (ZXing-C++)."""

import argparse
import json
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

FIXTURES = Path(__file__).resolve().parent / "fixtures"
DEMO = lib.ROOT / "examples" / "demo-label.json"
EXPECTED_DEMO = "LOT123"
SVG_BIN = lib.BIN.parent / "batchmark-svg"

# name -> (barcodes that must decode, minimum item expectations)
FIXTURE_SPECS = [
    ("text", [], {"Text": 3}),
    ("barcode", ["ABC-12345", "9781861972712"], {"Symbol": 2}),
    ("table", [], {"Text": 15, "Shape": 6}),
    ("repeat", [], {"Text": 6}),
    ("image", [], {"Image": 3}),
    ("rotation", ["ROT90", "ROT180", "ROT270"], {"Symbol": 3, "Text": 3}),
    ("unsupported", [], {"Text": 1}),
]


def run_cli(arguments):
    result = lib.run([lib.BIN, *arguments], cwd=lib.ROOT)
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip() or result.stdout.strip())
    return result.stdout


def run_layout(document, dpi):
    return json.loads(run_cli(["layout", "--doc", str(document), "--dpi", str(dpi)]))


def run_render(document, dpi, out):
    run_cli(["render", "--doc", str(document), "--out", str(out), "--dpi", str(dpi)])
    return out


def run_svg(document, dpi, out):
    if not SVG_BIN.exists():
        raise RuntimeError(f"missing {SVG_BIN}; build the workspace first")
    result = lib.run(
        [SVG_BIN, "--doc", str(document), "--out", str(out), "--dpi", str(dpi)],
        cwd=lib.ROOT,
    )
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip() or result.stdout.strip())
    return out


def item_bounds(item):
    """Return (x, y, width, height) in device pixels for a serialized layout item."""
    if "Text" in item:
        run = item["Text"]
        scale = max(1, run["size_px"] // 7)
        lines = run["text"].split("\n")
        text_width = max([len(line) * 6 - 1 for line in lines] + [0]) * scale
        width = max(0, text_width)
        height = len(lines) * 8 * scale
        if run.get("rotation") in ("R90", "R270"):
            width, height = height, width
        return run["at"]["x"], run["at"]["y"], width, height
    if "Symbol" in item:
        placement = item["Symbol"]
        module = max(1, placement["module_size_px"])
        quiet = placement["symbol"]["quiet_zone"]["modules"] * module
        grid_width = placement["symbol"]["grid"]["width"] * module
        grid_height = placement["symbol"]["grid"]["height"] * module
        bar_height = max(1, placement["height_px"])
        if grid_height == 1:
            width, height = grid_width + 2 * quiet, bar_height + 2 * quiet
        elif grid_width == 1:
            width, height = bar_height + 2 * quiet, grid_height + 2 * quiet
        else:
            width, height = grid_width + 2 * quiet, grid_height + 2 * quiet
        return placement["at"]["x"], placement["at"]["y"], width, height
    if "Shape" in item:
        placement = item["Shape"]
        rect = placement["rect"]
        return placement["origin"]["x"], placement["origin"]["y"], rect["width"], rect["height"]
    if "Image" in item:
        rect = item["Image"]["rect"]
        return rect["x"], rect["y"], rect["width"], rect["height"]
    raise ValueError(f"unknown layout item {item}")


def geometry_issues(layout):
    page = layout["pages"][0]
    width = page["width"]
    height = page["height"]
    issues = []
    if not page["items"]:
        issues.append("layout produced no items")
    for index, item in enumerate(page["items"]):
        x, y, item_width, item_height = item_bounds(item)
        label = next(iter(item))
        if item_width <= 0 or item_height <= 0:
            issues.append(f"{label}[{index}] has non-positive size {item_width}x{item_height}")
        if x < 0 or y < 0 or x + item_width > width or y + item_height > height:
            issues.append(
                f"{label}[{index}] overflows page: "
                f"({x},{y}) {item_width}x{item_height} vs {width}x{height}"
            )
        if "Symbol" in item:
            symbol = item["Symbol"]
            if symbol["module_size_px"] <= 0 or symbol["height_px"] <= 0:
                issues.append(f"Symbol[{index}] has non-positive device size")
            if symbol["symbol"]["grid"]["width"] <= 0 or symbol["symbol"]["grid"]["height"] <= 0:
                issues.append(f"Symbol[{index}] has an empty module grid")
    return issues


def decoded_texts(png):
    return {text for _, text in lib.zxing(png)}


def svg_issues(document, dpi, out):
    path = run_svg(document, dpi, out)
    try:
        root = ET.parse(path).getroot()
    except ET.ParseError as error:
        return [f"SVG is not well-formed XML: {error}"]
    if not root.tag.endswith("svg"):
        return [f"SVG root element is {root.tag!r}"]
    return []


def counts(items):
    totals = {}
    for item in items:
        key = next(iter(item))
        totals[key] = totals.get(key, 0) + 1
    return totals


def demo_check(tmp, dpi):
    layout = run_layout(DEMO, dpi)
    issues = geometry_issues(layout)
    png = run_render(DEMO, dpi, tmp / f"demo-{dpi}.png")
    decoded = decoded_texts(png)
    if EXPECTED_DEMO not in decoded:
        issues.append(f"demo did not decode {EXPECTED_DEMO!r}: {sorted(decoded)}")
    svg_problems = svg_issues(DEMO, dpi, tmp / f"demo-{dpi}.svg")
    issues.extend(svg_problems)
    return {
        "dpi": dpi,
        "items": len(layout["pages"][0]["items"]),
        "decoded": sorted(decoded),
        "svg_ok": not svg_problems,
        "issues": issues,
    }


def fixture_check(tmp, name, expected, minimums, dpi):
    document = FIXTURES / f"{name}.json"
    layout = run_layout(document, dpi)
    issues = geometry_issues(layout)
    page_items = layout["pages"][0]["items"]
    item_counts = counts(page_items)
    for kind, minimum in minimums.items():
        if item_counts.get(kind, 0) < minimum:
            issues.append(f"expected at least {minimum} {kind} items, got {item_counts}")

    diagnostics = layout["diagnostics"]
    if name == "unsupported":
        codes = {diagnostic["code"] for diagnostic in diagnostics}
        if "labeldoc.image.url" not in codes:
            issues.append(f"URL image source produced no diagnostic: {sorted(codes)}")
        if "labeldoc.repeat.count" not in codes:
            issues.append(f"bad repeat count produced no diagnostic: {sorted(codes)}")
    elif any(diagnostic["severity"] == "Error" for diagnostic in diagnostics):
        issues.append(f"unexpected error diagnostics: {diagnostics}")

    if name == "rotation":
        rotations = {
            item["Text"]["rotation"]
            for item in page_items
            if "Text" in item
        }
        if rotations != {"R90", "R180", "R270"}:
            issues.append(f"text rotations not honoured: {sorted(rotations)}")
        vertical = sum(
            1
            for item in page_items
            if "Symbol" in item and item["Symbol"]["symbol"]["grid"]["width"] == 1
        )
        horizontal = sum(
            1
            for item in page_items
            if "Symbol" in item and item["Symbol"]["symbol"]["grid"]["height"] == 1
        )
        if vertical != 2 or horizontal != 1:
            issues.append(f"barcode grids not rotated: vertical={vertical} horizontal={horizontal}")

    png = run_render(document, dpi, tmp / f"{name}-{dpi}.png")
    decoded = decoded_texts(png)
    for expected_text in expected:
        if expected_text not in decoded:
            issues.append(f"did not decode {expected_text!r}: {sorted(decoded)}")

    if name == "image":
        from PIL import Image

        image = Image.open(png).convert("L")
        for index, item in enumerate(page_items):
            if "Image" not in item:
                continue
            rect = item["Image"]["rect"]
            crop = image.crop(
                (
                    rect["x"],
                    rect["y"],
                    rect["x"] + rect["width"],
                    rect["y"] + rect["height"],
                )
            )
            histogram = crop.histogram()
            total = sum(histogram)
            dark = sum(histogram[:128]) / total
            if not 0.2 <= dark <= 0.8:
                issues.append(f"Image[{index}] did not threshold to a usable bitmap: {dark:.0%} dark")

    svg_problems = svg_issues(document, dpi, tmp / f"{name}-{dpi}.svg")
    issues.extend(svg_problems)
    return {
        "fixture": name,
        "dpi": dpi,
        "items": len(page_items),
        "counts": item_counts,
        "diagnostics": [diagnostic["code"] for diagnostic in diagnostics],
        "decoded": sorted(decoded),
        "svg_ok": not svg_problems,
        "issues": issues,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--sample", action="store_true", help="demo only (fast)")
    mode.add_argument("--full", action="store_true", help="demo plus every fixture (default)")
    args = parser.parse_args()
    sample = args.sample

    tmp = Path(tempfile.mkdtemp(prefix="j3-"))
    demo = [demo_check(tmp, dpi) for dpi in (203, 300)]
    fixture_rows = []
    if not sample:
        fixture_rows = [
            fixture_check(tmp, name, expected, minimums, dpi)
            for name, expected, minimums in FIXTURE_SPECS
            for dpi in (203, 300)
        ]

    issues = [issue for row in demo + fixture_rows for issue in row["issues"]]
    expected_by_fixture = {name: expected for name, expected, _ in FIXTURE_SPECS}
    total_expected = len(demo)  # the demo barcode at each dpi
    total_decoded = sum(1 for row in demo if EXPECTED_DEMO in row["decoded"])
    for row in fixture_rows:
        for expected_text in expected_by_fixture.get(row["fixture"], []):
            total_expected += 1
            if expected_text in row["decoded"]:
                total_decoded += 1
    svg_expected = len(demo) + len(fixture_rows)
    svg_passed = sum(1 for row in demo + fixture_rows if row["svg_ok"])
    passed = not issues
    headline = (
        f"demo {sum(1 for row in demo if not row['issues'])}/{len(demo)}"
        f"; barcodes {total_decoded}/{total_expected}"
        f"; SVG {svg_passed}/{svg_expected}"
    )
    if not sample:
        passed_fixtures = sum(
            1
            for name, _, _ in FIXTURE_SPECS
            if all(
                not row["issues"]
                for row in fixture_rows
                if row["fixture"] == name
            )
        )
        headline = f"{headline}; fixtures {passed_fixtures}/{len(FIXTURE_SPECS)}"
    else:
        headline = f"{headline}; sample (demo only)"
    if issues:
        headline = f"{headline}; {len(issues)} issue(s)"

    lib.emit(
        "J3",
        headline,
        passed,
        {
            "mode": "sample" if sample else "full",
            "demo": demo,
            "fixtures": fixture_rows,
            "barcodes": {"decoded": total_decoded, "expected": total_expected},
            "issues": issues,
        },
    )


if __name__ == "__main__":
    main()
