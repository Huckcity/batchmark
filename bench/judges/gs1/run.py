#!/usr/bin/env python3
"""J2 — GS1 data layer against the official reference engine."""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

CASES = [
    {"data": "(01)09501101530003", "ok": True},
    {"data": "(01)09501101530003(10)LOT123", "ok": True},
    {"data": "(01)09501101530003(17)270630", "ok": True},
    {"data": "(01)09501101530003(11)261130(10)BATCH7", "ok": True},
    {"data": "(00)106141411234567897", "ok": True},
    {"data": "(01)09501101530003(30)12", "ok": True},
    {"data": "(01)09501101530003(21)SER123", "ok": True},
    {"data": "(8003)0950110153000312", "ok": True},
    {"data": "(01)09501101530003(400)ORDER-42", "ok": True},
    {"data": "(99)123", "ok": True},
    {"data": "(49)123", "ok": False},
    {"data": "(01)09501101530004", "ok": False},
    {"data": "(01)0950110153000", "ok": False},
    {"data": "(01)0950110153000A", "ok": False},
    {"data": "(01)09501101530003(17)271332", "ok": False},
    {"data": "(10)", "ok": False},
    {"data": "(01)09501101530003(10)ABCDEFGHIJKLMNOPQRSTU", "ok": False},
    {"data": "(00)106141411234567898", "ok": False},
    {"data": "(01)09501101530003(17)261232", "ok": False},
    {"data": "(410)0950110153000", "ok": False},
]


def ours(data):
    try:
        return bool(lib.cli_json("gs1-check", "--data", data).get("ok"))
    except RuntimeError:
        return False


def reference(data):
    result = lib.run([lib.GS1CHECK, data])
    return result.stdout.startswith("OK")


def main():
    expected_hits = 0
    agreement = 0
    false_accepts = 0
    rows = []
    for case in CASES:
        our_ok = ours(case["data"])
        ref_ok = reference(case["data"])
        expected_hits += int(our_ok == case["ok"])
        agreement += int(our_ok == ref_ok)
        if our_ok and not case["ok"]:
            false_accepts += 1
        rows.append(
            {
                "data": case["data"].replace("\x1d", "\\x1d"),
                "expected": case["ok"],
                "ours": our_ok,
                "reference": ref_ok,
            }
        )
    passed = expected_hits == len(CASES) and false_accepts == 0
    lib.emit(
        "J2",
        f"expected {expected_hits}/{len(CASES)}; reference agreement {agreement}/{len(CASES)}; false accepts {false_accepts}",
        passed,
        {
            "expected_hits": expected_hits,
            "total": len(CASES),
            "reference_agreement": agreement,
            "false_accepts": false_accepts,
            "cases": rows,
        },
    )


if __name__ == "__main__":
    main()
