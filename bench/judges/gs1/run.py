#!/usr/bin/env python3
"""J2 — GS1 data layer against the official reference engine.

Loads `corpus/gs1/cases.json` (built by `gen_corpus.py`; rebuilt automatically when missing).
Every case is checked twice: our CLI (`batchmark gs1-check`) and the official `gs1check`.  Pass
requires every reference-valid case to be accepted, zero false accepts on reference-invalid
cases, and a valid case for every scored AI.
"""

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_corpus

SAMPLE = 300


def load():
    if gen_corpus.CORPUS.exists():
        return json.loads(gen_corpus.CORPUS.read_text())
    return gen_corpus.build()


def ours(data):
    try:
        payload = lib.cli_json("gs1-check", "--data", data)
    except RuntimeError as error:
        return False, {"error": str(error)}
    return bool(payload.get("ok")), payload


def digital_link(elements):
    if not elements or elements[0]["ai"] != "01":
        return None
    return {
        "domain": "https://id.gs1.org",
        "path": ["01", elements[0]["value"]],
        "query": [[element["ai"], element["value"]] for element in elements[1:]],
    }


def main():
    parser = argparse.ArgumentParser(description="J2 GS1 judge")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--sample", action="store_true", help="first 300 cases")
    mode.add_argument("--full", action="store_true", help="whole corpus")
    args = parser.parse_args()

    corpus = load()
    full = args.full or not args.sample
    cases = corpus["cases"] if full else corpus["cases"][:SAMPLE]

    valid_total = valid_accepted = 0
    invalid_total = invalid_rejected = false_accepts = 0
    agreement = stale = 0
    link_checked = link_mismatches = 0
    canonical_mismatches = 0
    covered = set()
    misses, false_samples, link_samples = [], [], []

    for case in cases:
        ok, payload = ours(case["data"])
        reference_ok, _ = gen_corpus.check_reference(case["reference_data"])
        agreement += int(ok == reference_ok)
        stale += int(reference_ok != case["expect"])
        if case["expect"]:
            valid_total += 1
            covered.update(element["ai"] for element in case["elements"])
            if ok:
                valid_accepted += 1
            else:
                misses.append(case["data"])
            if payload.get("canonical") != case["canonical"]:
                canonical_mismatches += 1
            expected = digital_link(case["elements"])
            if expected is not None:
                link_checked += 1
                if payload.get("digital_link") != expected:
                    link_mismatches += 1
                    if len(link_samples) < 5:
                        link_samples.append(
                            {"data": case["data"], "expected": expected,
                             "got": payload.get("digital_link")}
                        )
        else:
            invalid_total += 1
            if ok:
                false_accepts += 1
                if len(false_samples) < 20:
                    false_samples.append(case["data"])
            else:
                invalid_rejected += 1

    supported = set(corpus["ais_supported"])
    uncovered = sorted(supported - covered)
    excluded = corpus.get("ais_excluded", [])
    passed = (
        valid_accepted == valid_total
        and false_accepts == 0
        and stale == 0
        and (not full or not uncovered)
    )
    headline = (
        f"AIs {len(supported & covered)}/{len(supported)}; "
        f"valid {valid_accepted}/{valid_total}; "
        f"invalid {invalid_rejected}/{invalid_total}; "
        f"false accepts {false_accepts}; "
        f"reference agreement {agreement}/{len(cases)}"
    )
    lib.emit(
        "J2",
        headline,
        passed,
        {
            "mode": "full" if full else "sample",
            "corpus": {
                "path": str(gen_corpus.CORPUS.relative_to(lib.ROOT)),
                "generated": corpus.get("generated"),
                "cases": len(corpus["cases"]),
            },
            "ais_covered": len(supported & covered),
            "ais_supported": len(supported),
            "uncovered": uncovered,
            "advisory_only": corpus.get("advisory_only", []),
            "excluded_count": len(excluded),
            "excluded": sorted(item["ai"] for item in excluded),
            "skipped": corpus.get("ais_skipped", []),
            "valid_accepted": valid_accepted,
            "valid_total": valid_total,
            "invalid_rejected": invalid_rejected,
            "invalid_total": invalid_total,
            "false_accepts": false_accepts,
            "false_accept_samples": false_samples,
            "misses": misses[:20],
            "miss_count": len(misses),
            "reference_agreement": agreement,
            "reference_total": len(cases),
            "stale_reference": stale,
            "digital_link_checked": link_checked,
            "digital_link_mismatches": link_mismatches,
            "digital_link_samples": link_samples,
            "canonical_mismatches": canonical_mismatches,
        },
    )


if __name__ == "__main__":
    main()
