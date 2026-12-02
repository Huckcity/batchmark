#!/usr/bin/env python3
"""J4 — ZPL: decode agreement and pixel agreement against cached Labelary renders.

Renders every template with the Batchmark ZPL interpreter, decodes both images with ZXing-C++,
and compares the decoded text sets. Pixel agreement is the shared resize+threshold metric from
`bench/lib.py`; it is not adjusted here.

The unsupported-command histogram comes from `zpl-tool diagnostics` (the interpreter's own
diagnostics, one run over the same templates), not from grepping the source.
"""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

ZPL = lib.ROOT / "corpus" / "zpl"
GOLD = lib.ROOT / "corpus" / "labelary"
SAMPLE = 10
TOOL = lib.BIN.with_name("zpl-tool")


def diagnostics(templates):
    if not TOOL.exists():
        raise RuntimeError(
            f"{TOOL} is missing; build it with `cargo build --release` (the zpl-tool bin)"
        )
    result = lib.run([TOOL, "diagnostics", *templates])
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip() or "zpl-tool diagnostics failed")
    import json

    report = json.loads(result.stdout)
    codes = {}
    for entry in report["files"]:
        codes[Path(entry["path"]).name] = [
            diagnostic["code"] for diagnostic in entry["diagnostics"]
        ]
    return codes


def histogram(codes, prefix):
    counts = {}
    for template_codes in codes.values():
        for code in template_codes:
            if code.startswith(prefix):
                command = code[len(prefix):]
                counts[command] = counts.get(command, 0) + 1
    return dict(sorted(counts.items()))


def main():
    sample = "--sample" in sys.argv
    templates = sorted(ZPL.glob("*.zpl"))
    if not templates:
        lib.emit("J4", "no corpus; run corpus/fetch.sh", False, {})
        return
    if sample:
        templates = templates[:SAMPLE]
    codes = diagnostics([str(template) for template in templates])
    unsupported = histogram(codes, "zpl.unsupported.")
    partial = histogram(codes, "zpl.partial.")
    tmp = Path(tempfile.mkdtemp(prefix="j4-"))
    agree = 0
    processed = 0
    pixels = []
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
            rows.append(
                {
                    "template": template.name,
                    "error": result.stderr.strip()[:120],
                    "diagnostics": codes.get(template.name, []),
                }
            )
            continue
        processed += 1
        ours_texts = {text for _, text in lib.zxing(ours)}
        gold_texts = {text for _, text in lib.zxing(golden)}
        match = bool(ours_texts) and ours_texts == gold_texts
        agree += int(match)
        pixels.append(lib.pixel_agreement(ours, golden))
        rows.append(
            {
                "template": template.name,
                "decode": match,
                "ours": sorted(ours_texts),
                "golden": sorted(gold_texts),
                "pixel": round(pixels[-1], 4),
                "diagnostics": codes.get(template.name, []),
            }
        )
    agreement = agree / processed if processed else 0.0
    mean_pixel = sum(pixels) / len(pixels) if pixels else 0.0
    target_met = agreement >= 0.98 and mean_pixel >= 0.98
    unsupported_note = (
        ", ".join(f"{command}:{count}" for command, count in unsupported.items())
        if unsupported
        else "none"
    )
    lib.emit(
        "J4",
        f"decode agreement {agree}/{processed}; mean pixel {mean_pixel:.1%}; "
        f"unsupported commands {unsupported_note} "
        f"(M2 target {'met' if target_met else 'not met'})",
        target_met,
        {
            "agreement": agree,
            "processed": processed,
            "templates": len(templates),
            "mean_pixel_agreement": round(mean_pixel, 4),
            "target_met_m2": target_met,
            "unsupported_commands": unsupported,
            "partial_commands": partial,
            "diagnostics_total": sum(len(value) for value in codes.values()),
            "rows": rows,
        },
    )


if __name__ == "__main__":
    main()
