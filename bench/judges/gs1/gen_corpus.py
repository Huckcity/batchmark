#!/usr/bin/env python3
"""J2 corpus generator — synthesise GS1 element strings and confirm each with `gs1check`.

Values are synthesised component by component from `aitable.json` (generated from the official
GS1 Barcode Syntax Dictionary): digits for N, uppercase letters for X/Y/Z, valid dates, `0/1`
yes/no, `00..59` times, non-zero and no-leading-zero values where the linters require them, and a
GS1 mod-10 check digit for `csum`.  Optional components are omitted.

The official reference CLI is the oracle:

* a string the reference accepts becomes a **valid** case;
* a mutation of a valid case that the reference rejects becomes an **invalid** case.

The reference also enforces AI associations (`req=`), which this layer does not model.  When it
replies `Required AIs for AI (..) are not satisfied: a,b+c`, the missing AIs are synthesised and
prepended, then the message is retried; that keeps single-AI coverage for AIs that may not stand
alone without hard-coding the association table.  AIs whose every synthesised string the
reference rejects are reported as skipped and left out of the scored set.

Usage: gen_corpus.py [--regen] [--out PATH]
"""

import argparse
import datetime
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

HERE = Path(__file__).resolve().parent
TABLE = HERE / "aitable.json"
CORPUS = lib.ROOT / "corpus" / "gs1" / "cases.json"

# Linters crates/gs1 implements. gcppos1/gcppos2 are advisory GCP-position checks that do not
# change which strings are structurally valid; the reference still vets every value we keep.
IMPLEMENTED = {
    "csum",
    "yymmdd",
    "yymmd0",
    "yyyymmdd",
    "yyyymmd0",
    "yesno",
    "hh",
    "mi",
    "ss",
    "hhmi",
    "nonzero",
    "nozeroprefix",
    "zero",
    "hyphen",
}
ADVISORY = {"gcppos1", "gcppos2"}

DIGITS = "950110153000"
REQUIRED = re.compile(
    r"Required AIs for AI \((\w+)\) are not satisfied: ([\d,+]+)"
)


def mod10(body):
    total = 0
    for index, char in enumerate(reversed(body)):
        total += int(char) * (3 if index % 2 == 0 else 1)
    return (10 - total % 10) % 10


def load_table():
    rows = json.loads(TABLE.read_text())
    rows.sort(key=lambda row: row["ai"])
    return rows


def linters(row):
    return {name for component in row["components"] for name in component["linters"]}


def scored(row):
    return linters(row) <= IMPLEMENTED | ADVISORY


def component_length(component, variant):
    if component["min"] == component["max"]:
        return component["min"]
    floor = max(component["min"], 1)
    # gcppos linters demand at least a four-digit GS1 Company Prefix.
    if set(component["linters"]) & {"gcppos1", "gcppos2"}:
        floor = max(floor, 4)
    return min(component["max"], floor if variant else min(8, component["max"]))


def component_chunk(component, variant):
    """One component's value: the linter decides the shape, the kind decides the alphabet."""
    length = component_length(component, variant)
    names = set(component["linters"])
    width = length
    if "zero" in names:
        return "0" * width
    if "csum" in names:
        body = (DIGITS * (width // len(DIGITS) + 1))[: width - 1]
        return body + str(mod10(body))
    if names & {"yymmdd", "yymmd0"}:
        day = "00" if "yymmd0" in names else "30"
        if width == 6:
            return "2611" + day
        if width == 8:
            return "202611" + day
    if names & {"yyyymmdd", "yyyymmd0"}:
        day = "00" if "yyyymmd0" in names else "30"
        return "202611" + day
    if "yesno" in names:
        return "1" if variant == 0 else "0"
    if "hhmi" in names:
        return "1230"
    if "hh" in names:
        return "12"
    if "mi" in names:
        return "30"
    if "ss" in names:
        return "00"
    if "nonzero" in names:
        return "1" * width
    if "nozeroprefix" in names:
        return "9" * width
    if "hyphen" in names:
        return "-" * width
    if names & {"iso3166", "iso3166999"}:
        return "056"
    if "iso3166alpha2" in names:
        return "BE"
    if "iso4217" in names:
        return "978"
    if "iso5218" in names:
        return "0"
    if names & {"gcppos1", "gcppos2"}:
        return (DIGITS * (width // len(DIGITS) + 1))[:width]
    if component["kind"] == 0:
        return "1" * width
    # X/Y/Z: letters normally, digits for the fallback variant (digits are CSET 82 too).
    return "A" * width if variant == 0 else "1" * width


def synth(ai, specs, variant=0):
    """Return (value, chunks) for an AI; chunks keep the component boundaries for mutations."""
    row = specs[ai]
    chunks = []
    for component in row["components"]:
        chunks.append("" if component["optional"] else component_chunk(component, variant))
    return "".join(chunks), chunks


def bracket(elements):
    return "".join(f"({ai}){value}" for ai, value in elements)


def raw(elements, specs):
    parts = []
    for index, (ai, value) in enumerate(elements):
        parts.append(ai + value)
        row = specs.get(ai)
        variable = row and any(
            component["optional"] or component["min"] != component["max"]
            for component in row["components"]
        )
        if variable and index + 1 < len(elements):
            parts.append("\x1d")
    return "".join(parts)


def canonical(elements, specs):
    parts = []
    for ai, value in elements:
        parts.append(ai + value)
        row = specs.get(ai)
        if row and any(
            component["optional"] or component["min"] != component["max"]
            for component in row["components"]
        ):
            parts.append("\x1d")
    return "".join(parts).rstrip("\x1d")


def check_reference(data):
    """Run gs1check on bracketed data; return (accepted, message)."""
    result = lib.run([lib.GS1CHECK, data])
    out = result.stdout.strip()
    if out.startswith("OK\t"):
        return True, ""
    if out.startswith("ERR\t"):
        return False, out[4:].strip()
    return False, result.stderr.strip() or out or f"exit {result.returncode}"


def complete(ai, specs, variant):
    """Build a reference-accepted element list for `ai`, adding required AIs the reference names.

    Returns (elements, variant, error).  The reference names alternatives separated by commas and
    AND groups with `+`; the first alternative is taken and every AI in it is added.
    """
    value, _ = synth(ai, specs, variant)
    if not value:
        return None, variant, f"AI ({ai}) has no synthesised value"
    elements = [(ai, value)]
    error = ""
    for _ in range(8):
        accepted, error = check_reference(bracket(elements))
        if accepted:
            return elements, variant, ""
        match = REQUIRED.search(error)
        if not match:
            break
        alternative = match.group(2).split(",")[0]
        added = False
        for needed in alternative.split("+"):
            if any(existing == needed for existing, _ in elements):
                continue
            if needed not in specs:
                return None, variant, f"reference requires unknown AI ({needed})"
            extra, _ = synth(needed, specs, variant)
            if not extra:
                return None, variant, f"AI ({needed}) has no synthesised value"
            elements.append((needed, extra))
            added = True
        if not added:
            break
    return None, variant, error


def target_index(elements, ai):
    for index, (existing, _) in enumerate(elements):
        if existing == ai:
            return index
    raise ValueError(f"AI ({ai}) missing from {elements}")


def mutate(row, value, chunks):
    """Invalid-value candidates for an AI; each is a (mutation, value) pair."""
    out = [("empty", "")]
    if value:
        out.append(("truncate", value[:-1]))
        middle = len(value) // 2
        out.append(("lowercase", value[:middle] + "a" + value[middle + 1 :]))
        last_component = next(
            (component for component in reversed(row["components"]) if not component["optional"]),
            row["components"][-1],
        )
        out.append(("append", value + ("1" if last_component["kind"] == 0 else "A")))
    spans, at = [], 0
    for chunk in chunks:
        spans.append((at, at + len(chunk)))
        at += len(chunk)
    for component, (start, end) in zip(row["components"], spans):
        if end == start:
            continue
        component_names = set(component["linters"])
        if "csum" in component_names:
            digit = str((int(value[end - 1]) + 1) % 10)
            out.append(("checkdigit", value[: end - 1] + digit + value[end:]))
        if "yymmdd" in component_names or "yymmd0" in component_names:
            month = 2 if end - start == 6 else 4
            out.append(("month13", value[: start + month] + "13" + value[start + month + 2 :]))
            out.append(("day32", value[: end - 2] + "32" + value[end:]))
            out.append(("day30feb", value[: start + month] + "0230" + value[start + month + 4 :]))
            if "yymmdd" in component_names:
                out.append(("day00", value[: end - 2] + "00" + value[end:]))
        if "yyyymmdd" in component_names or "yyyymmd0" in component_names:
            out.append(("month13", value[: start + 4] + "13" + value[start + 6 :]))
            out.append(("day32", value[: end - 2] + "32" + value[end:]))
            out.append(("day30feb", value[: start + 4] + "0230" + value[start + 8 :]))
            if "yyyymmdd" in component_names:
                out.append(("day00", value[: end - 2] + "00" + value[end:]))
    seen, unique = set(), []
    for name, candidate in out:
        if candidate != value and candidate not in seen:
            seen.add(candidate)
            unique.append((name, candidate))
    return unique


# Character probes for text components. The reference decides which are valid for each AI, and only
# the ones it rules on are kept, so a set the engine gets wrong shows up as a miss or false accept.
CHARSET_PROBES = {
    "lower": "a",
    "space": " ",
    "underscore": "_",
    "hash": "#",
    "slash": "/",
    "ampersand": "&",
    "percent": "%",
    "at": "@",
    "dollar": "$",
    "equals": "=",
}


def charset_variants(row, value, chunks):
    """The same value with one character of its first text component swapped for each probe."""
    at = 0
    for component, chunk in zip(row["components"], chunks):
        if chunk and component["kind"] != 0 and not component["linters"]:
            for name, probe in CHARSET_PROBES.items():
                yield name, value[:at] + probe + value[at + 1 :]
            return
        at += len(chunk)


def build(out=CORPUS):
    rows = load_table()
    specs = {row["ai"]: row for row in rows}
    scored_rows = [row for row in rows if scored(row)]
    excluded = [
        {"ai": row["ai"], "linters": sorted(linters(row) - IMPLEMENTED - ADVISORY)}
        for row in rows
        if not scored(row)
    ]

    cases, seen, counter = [], set(), [0]

    def add(case):
        if case["data"] in seen:
            return
        seen.add(case["data"])
        cases.append(case)

    def describe(elements):
        return {
            "elements": [{"ai": ai, "value": value} for ai, value in elements],
            "canonical": canonical(elements, specs),
        }

    def add_checked(elements, kind, ai=None, mutation=None, as_raw=False):
        reference_data = bracket(elements)
        accepted, _ = check_reference(reference_data)
        if accepted != (kind == "valid"):
            return None
        data = raw(elements, specs) if as_raw else reference_data
        counter[0] += 1
        case = {
            "id": f"{'v' if kind == 'valid' else 'i'}-{ai or 'multi'}-{counter[0]}",
            "kind": kind,
            "ai": ai,
            **describe(elements),
            "data": data,
            "reference_data": reference_data,
            "expect": kind == "valid",
            "reference": accepted,
        }
        if as_raw:
            case["raw"] = True
        if mutation:
            case["mutation"] = mutation
        add(case)
        return case

    covered, skipped = set(), []
    for row in scored_rows:
        ai = row["ai"]
        built, error = None, ""
        for variant in (0, 1):
            elements, used, error = complete(ai, specs, variant)
            if elements is not None:
                built = (elements, used)
                break
        if built is None:
            skipped.append({"ai": ai, "reason": error})
            continue
        elements, used = built
        index = target_index(elements, ai)
        value = elements[index][1]
        _, chunks = synth(ai, specs, used)
        add_checked(elements, "valid", ai=ai)
        covered.add(ai)
        for name, candidate in mutate(row, value, chunks)[:12]:
            mutated = list(elements)
            mutated[index] = (ai, candidate)
            add_checked(mutated, "invalid", ai=ai, mutation=name)

        for name, candidate in charset_variants(row, value, chunks):
            probed = list(elements)
            probed[index] = (ai, candidate)
            accepted, _ = check_reference(bracket(probed))
            kind = "valid" if accepted else "invalid"
            add_checked(probed, kind, ai=ai, mutation=f"charset-{name}")

    crafted_valid = [
        [("00", "106141411234567897")],
        [("01", "09501101530003")],
        [("01", "09501101530003"), ("10", "LOT123")],
        [("01", "09501101530003"), ("17", "261130")],
        [("01", "09501101530003"), ("11", "261130"), ("10", "BATCH7")],
        [("01", "09501101530003"), ("17", "261130"), ("10", "LOT123"), ("21", "SER0001")],
        [("01", "09501101530003"), ("21", "SERIAL-1"), ("10", "LOT-9")],
        [("01", "09501101530003"), ("30", "12")],
        [("01", "09501101530003"), ("3103", "001250")],
        [("01", "09501101530003"), ("400", "ORDER-42")],
        [("01", "09501101530003"), ("8003", "09501101530003")],
        [("01", "09501101530003"), ("22", "AB")],
        [("00", "106141411234567897"), ("10", "SSCCLOT")],
    ]
    for elements in crafted_valid:
        add_checked(elements, "valid")
        add_checked(elements, "valid", as_raw=True)

    crafted_invalid = [
        [("01", "09501101530004")],
        [("01", "0950110153000")],
        [("01", "0950110153000A")],
        [("49", "123")],
        [("00", "106141411234567898")],
        [("01", "09501101530003"), ("17", "261332")],
        [("01", "09501101530003"), ("17", "261232")],
        [("01", "09501101530003"), ("10", "")],
        [("01", "09501101530003"), ("410", "0950110153000")],
    ]
    for elements in crafted_invalid:
        add_checked(elements, "invalid", mutation="crafted")
        add_checked(elements, "invalid", mutation="crafted", as_raw=True)

    skipped_ais = {item["ai"] for item in skipped}
    table_supported = {row["ai"] for row in rows if row["supported"]}
    corpus = {
        "version": 1,
        "generated": datetime.datetime.now(datetime.timezone.utc).strftime(
            "%Y-%m-%dT%H:%M:%SZ"
        ),
        "ais_supported": sorted(row["ai"] for row in scored_rows if row["ai"] not in skipped_ais),
        "advisory_only": sorted({row["ai"] for row in scored_rows} - table_supported),
        "ais_excluded": excluded
        + [{"ai": item["ai"], "linters": [], "reason": item["reason"]} for item in skipped],
        "ais_skipped": skipped,
        "counts": {
            "valid": sum(1 for case in cases if case["kind"] == "valid"),
            "invalid": sum(1 for case in cases if case["kind"] == "invalid"),
            "total": len(cases),
        },
        "cases": cases,
    }
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(corpus, indent=1) + "\n")
    return corpus


def main():
    parser = argparse.ArgumentParser(description="Build the J2 GS1 corpus")
    parser.add_argument("--regen", action="store_true", help="rebuild even if the cache exists")
    parser.add_argument("--out", type=Path, default=CORPUS)
    args = parser.parse_args()
    if args.out.exists() and not args.regen:
        print(f"{args.out} exists; pass --regen to rebuild", file=sys.stderr)
        return
    corpus = build(out=args.out)
    counts = corpus["counts"]
    print(
        f"{args.out}: {counts['total']} cases "
        f"({counts['valid']} valid, {counts['invalid']} invalid); "
        f"AIs {len(corpus['ais_supported'])} covered, "
        f"{len(corpus['ais_excluded'])} excluded",
        file=sys.stderr,
    )
    for item in corpus["ais_excluded"]:
        reason = item.get("reason") or ",".join(item["linters"])
        print(f"  excluded ({item['ai']}): {reason}", file=sys.stderr)


if __name__ == "__main__":
    main()
