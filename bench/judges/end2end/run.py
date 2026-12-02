#!/usr/bin/env python3
"""J7 — end-to-end walking skeleton: render, ZPL round trip, GS1, EPCIS, advisory verify."""

import json
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

DOC = lib.ROOT / "examples" / "demo-label.json"
BATCH = lib.ROOT / "examples" / "demo-batch.json"
EXPECTED = "LOT123"


def main():
    tmp = Path(tempfile.mkdtemp(prefix="j7-"))
    steps = {}

    png = tmp / "label.png"
    lib.cli("render", "--doc", DOC, "--out", png)
    steps["render_decode"] = EXPECTED in {text for _, text in lib.zxing(png)}

    zpl = tmp / "label.zpl"
    lib.cli("zpl-emit", "--doc", DOC, "--out", zpl)
    round_png = tmp / "round.png"
    lib.cli(
        "zpl-render",
        "--zpl",
        zpl,
        "--out",
        round_png,
        "--width-in",
        "4",
        "--height-in",
        "2",
    )
    steps["zpl_roundtrip_decode"] = EXPECTED in {text for _, text in lib.zxing(round_png)}

    gs1 = lib.cli_json("gs1-check", "--data", "(01)09501101530003(10)LOT123")
    steps["gs1_valid"] = bool(gs1.get("ok"))

    epcis_path = tmp / "epcis.json"
    lib.cli("trace", "--batch", BATCH, "--out", epcis_path, "--count", "3")
    epcis = json.loads(epcis_path.read_text())
    steps["epcis_events"] = len(epcis.get("epcisBody", {}).get("eventList", [])) == 1

    report = lib.cli_json("verify", "--png", png, "--symbology", "code128")
    steps["verify_advisory"] = report.get("advisory") is True

    passed = all(steps.values())
    lib.emit(
        "J7",
        ", ".join(f"{name}={'ok' if ok else 'FAIL'}" for name, ok in steps.items()),
        passed,
        {"steps": steps},
    )


if __name__ == "__main__":
    main()
