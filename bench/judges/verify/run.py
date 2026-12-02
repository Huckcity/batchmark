#!/usr/bin/env python3
"""J5 — verification: UNJUDGED. Runs the advisory engine and records that it is advisory only."""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

DOC = lib.ROOT / "examples" / "demo-label.json"


def main():
    tmp = Path(tempfile.mkdtemp(prefix="j5-"))
    png = tmp / "label.png"
    lib.cli("render", "--doc", DOC, "--out", png)
    report = lib.cli_json("verify", "--png", png, "--symbology", "code128")
    lib.emit(
        "J5",
        "UNJUDGED — advisory output only; no independent reference; no paid claim",
        None,
        {
            "advisory": report.get("advisory"),
            "overall_tenths": report.get("overall"),
            "metrics": report.get("metrics"),
            "note": "excluded from gates and public claims until a named independent reference exists",
        },
    )


if __name__ == "__main__":
    main()
