#!/usr/bin/env python3
"""J4 — ZPL: decode agreement between our interpreter and cached Labelary renders."""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

ZPL = lib.ROOT / "corpus" / "zpl"
GOLD = lib.ROOT / "corpus" / "labelary"
SAMPLE = 10


def main():
    sample = "--sample" in sys.argv
    templates = sorted(ZPL.glob("*.zpl"))
    if not templates:
        lib.emit("J4", "no corpus; run corpus/fetch.sh", False, {})
        return
    if sample:
        templates = templates[:SAMPLE]
    tmp = Path(tempfile.mkdtemp(prefix="j4-"))
    agree = 0
    processed = 0
    pixels = []
    unsupported = 0
    rows = []
    for template in templates:
        golden = GOLD / (template.stem + ".png")
        if not golden.exists():
            continue
        try:
            index = int(template.stem.split("-")[1])
        except (IndexError, ValueError):
            index = 0
        height_in = "3" if index % 2 else "2"
        ours = tmp / (template.stem + ".png")
        result = lib.run(
            [
                lib.BIN,
                "zpl-render",
                "--zpl",
                template,
                "--out",
                ours,
                "--width-in",
                "4",
                "--height-in",
                height_in,
            ]
        )
        if result.returncode != 0:
            rows.append({"template": template.name, "error": result.stderr.strip()[:120]})
            continue
        processed += 1
        if "^BQ" in template.read_text():
            unsupported += 1
        ours_texts = {text for _, text in lib.zxing(ours)}
        gold_texts = {text for _, text in lib.zxing(golden)}
        match = bool(ours_texts) and ours_texts == gold_texts
        agree += int(match)
        pixels.append(lib.pixel_agreement(ours, golden))
        rows.append(
            {
                "template": template.name,
                "ours": sorted(ours_texts),
                "golden": sorted(gold_texts),
                "match": match,
                "pixel": round(pixels[-1], 4),
            }
        )
    agreement = agree / processed if processed else 0.0
    mean_pixel = sum(pixels) / len(pixels) if pixels else 0.0
    target_met = agreement >= 0.98 and mean_pixel >= 0.98
    lib.emit(
        "J4",
        f"decode agreement {agree}/{processed}; mean pixel {mean_pixel:.1%}; unsupported templates {unsupported} (M2 target {'met' if target_met else 'not met'})",
        target_met,
        {
            "agreement": agree,
            "processed": processed,
            "templates": len(templates),
            "mean_pixel_agreement": round(mean_pixel, 4),
            "target_met_m2": target_met,
            "rows": rows,
        },
    )


if __name__ == "__main__":
    main()
