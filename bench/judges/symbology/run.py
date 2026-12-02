#!/usr/bin/env python3
"""J1 — symbology: in-spec decode must be 100%; degraded decode must match zint parity."""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

CASES = [
    ("code128", "20", "LOT123"),
    ("code128", "20", "ABC-12345"),
    ("code128", "20", "0012345678901234"),
    ("ean-13", "13", "9781861972712"),
    ("ean-13", "13", "4006381333931"),
]
DEGRADATIONS = ["blur", "contrast", "rotate"]


def decodes(path, expected):
    labels = {text for _, text in lib.zxing(path)}
    bars = set(lib.zbar(path))
    return expected in labels or expected in bars


def main():
    tmp = Path(tempfile.mkdtemp(prefix="j1-"))
    cases = []
    in_spec_ours = 0
    ours_degraded = 0
    zint_degraded = 0
    attempts = 0
    for index, (symbology, zcode, data) in enumerate(CASES):
        ours = tmp / f"ours-{index}.png"
        reference = tmp / f"zint-{index}.png"
        lib.cli(
            "encode",
            "--symbology",
            symbology,
            "--data",
            data,
            "--out",
            ours,
            "--module-px",
            "2",
            "--height-px",
            "120",
        )
        lib.zint(zcode, data, reference, scale=2)

        spec_ok = decodes(ours, data)
        in_spec_ours += int(spec_ok)
        ours_hits = 0
        zint_hits = 0
        for kind in DEGRADATIONS:
            ours_bad = lib.degrade(ours, tmp / f"ours-{index}-{kind}.png", kind)
            zint_bad = lib.degrade(reference, tmp / f"zint-{index}-{kind}.png", kind)
            ours_hits += int(decodes(ours_bad, data))
            zint_hits += int(decodes(zint_bad, data))
            attempts += 1
        ours_degraded += ours_hits
        zint_degraded += zint_hits
        cases.append(
            {
                "symbology": symbology,
                "data": data,
                "in_spec": spec_ok,
                "degraded_ours": f"{ours_hits}/{len(DEGRADATIONS)}",
                "degraded_zint": f"{zint_hits}/{len(DEGRADATIONS)}",
            }
        )

    ours_rate = ours_degraded / attempts if attempts else 0.0
    zint_rate = zint_degraded / attempts if attempts else 0.0
    parity = abs(ours_rate - zint_rate) <= 0.02
    passed = in_spec_ours == len(CASES) and parity
    lib.emit(
        "J1",
        f"in-spec {in_spec_ours}/{len(CASES)}; degraded ours {ours_rate:.0%} vs zint {zint_rate:.0%}",
        passed,
        {
            "in_spec_ours": in_spec_ours,
            "in_spec_total": len(CASES),
            "degraded_ours_rate": round(ours_rate, 4),
            "degraded_zint_rate": round(zint_rate, 4),
            "parity_within_2pp": parity,
            "cases": cases,
        },
    )


if __name__ == "__main__":
    main()
