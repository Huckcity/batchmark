#!/usr/bin/env python3
"""Generate the GS1 AI table from the official GS1 Barcode Syntax Dictionary.

Input : bench/tools/gs1-syntax-dictionary/gs1-syntax-dictionary.txt
Output: crates/gs1/src/aitable.rs  (committed, attributed)
        bench/judges/gs1/aitable.json (for corpus generation; gitignored path)

The dictionary is data published by GS1 AISBL; see NOTICE.md. The generated table is a
translation of that data into Rust constants, not copied source code.
"""

import json
import pathlib
import re
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[1]
DICT = ROOT / "bench" / "tools" / "gs1-syntax-dictionary" / "gs1-syntax-dictionary.txt"
RUST = ROOT / "crates" / "gs1" / "src" / "aitable.rs"
JSON = ROOT / "bench" / "judges" / "gs1" / "aitable.json"

LINTER_BITS = {
    "csum": 0,
    "yymmdd": 1,
    "yymmd0": 2,
    "yyyymmdd": 3,
    "yyyymmd0": 4,
    "iso3166": 5,
    "iso3166999": 6,
    "iso3166alpha2": 7,
    "iso4217": 8,
    "iso5218": 9,
    "yesno": 10,
    "hh": 11,
    "mi": 12,
    "ss": 13,
    "hhmi": 14,
    "nonzero": 15,
    "nozeroprefix": 16,
    "zero": 17,
    "hyphen": 18,
    "latitude": 19,
    "longitude": 20,
    "pcenc": 21,
    "mediatype": 22,
    "winding": 23,
}
# Linters the Rust engine implements in this wave; everything else marks the AI uncovered.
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

# N = digits, X = character set 82, Y = character set 39, Z = character set 64 (file-safe base64).
KINDS = {"N": 0, "X": 1, "Y": 2, "Z": 3}


def parse_component(token):
    optional = token.startswith("[")
    if optional:
        close = token.index("]")
        head = token[1:close]
        rest = token[close + 1 :].lstrip(",")
        linters = rest.split(",") if rest else []
    else:
        parts = token.split(",")
        head = parts[0]
        linters = parts[1:]
    kind = KINDS[head[0]]
    if ".." in head:
        low, high = head[1:].split("..")
        # "X..20" means one or more characters; an optional component keeps its own minimum
        # so that a partial component can be rejected when it is present.
        minimum = int(low) if low else 1
        maximum = int(high)
    else:
        minimum = int(head[1:])
        maximum = minimum
    return {
        "kind": kind,
        "min": minimum,
        "max": maximum,
        "optional": optional,
        "linters": linters,
    }


def parse(path):
    rows = []
    for line in path.read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        body = line.split("#")[0].strip()
        tokens = body.split()
        if not tokens:
            continue
        ai = tokens[0]
        index = 1
        flags = ""
        if tokens[index] in {"*", "?", "*?"}:
            flags = tokens[index]
            index += 1
        components = []
        while index < len(tokens) and tokens[index][0] in "NXYZ[":
            components.append(parse_component(tokens[index]))
            index += 1
        attributes = tokens[index:]
        ais = []
        if "-" in ai:
            low, high = ai.split("-")
            if len(low) == len(high):
                ais = [str(value).zfill(len(low)) for value in range(int(low), int(high) + 1)]
        else:
            ais = [ai]
        for single in ais:
            rows.append(
                {
                    "ai": single,
                    "fnc1": "*" in flags,
                    "components": components,
                    "attributes": attributes,
                }
            )
    return rows


def linter_mask(names):
    mask = 0
    unknown = []
    for name in names:
        if name in LINTER_BITS:
            mask |= 1 << LINTER_BITS[name]
        else:
            unknown.append(name)
    return mask, unknown


def main():
    rows = parse(DICT)
    try:
        commit = subprocess.check_output(
            ["git", "-C", str(DICT.parent), "rev-parse", "HEAD"], text=True
        ).strip()
    except Exception:
        commit = "unknown"

    seen = set()
    unique = []
    for row in rows:
        if row["ai"] in seen:
            continue
        seen.add(row["ai"])
        unique.append(row)
    unique.sort(key=lambda row: row["ai"])

    covered = 0
    rust_rows = []
    json_rows = []
    for row in unique:
        linters = []
        for component in row["components"]:
            linters.extend(component["linters"])
        mask, unknown = linter_mask(linters)
        unsupported = sorted({name for name in linters if name not in IMPLEMENTED})
        gap = sorted(set(unsupported) | set(unknown))
        supported = sorted(set(linters) & IMPLEMENTED)
        if not gap:
            covered += 1
        component_rust = ", ".join(
            f"ComponentSpec {{ kind: {component['kind']}, min: {component['min']}, "
            f"max: {component['max']}, optional: {str(component['optional']).lower()}, "
            f"linters: {linter_mask(component['linters'])[0]} }}"
            for component in row["components"]
        )
        rust_rows.append(
            "    AiSpec { ai: \"%s\", fnc1: %s, components: &[%s] },"
            % (row["ai"], "true" if row["fnc1"] else "false", component_rust)
        )
        json_rows.append(
            {
                "ai": row["ai"],
                "fnc1": row["fnc1"],
                "components": row["components"],
                "supported": not gap,
                "unsupported_linters": gap,
                "known_linters": supported,
            }
        )

    RUST.parent.mkdir(parents=True, exist_ok=True)
    RUST.write_text(
        "// @generated by tools/gen_aitable.py from the GS1 Barcode Syntax Dictionary\n"
        f"// source: https://github.com/gs1/gs1-syntax-dictionary @ {commit}\n"
        "// GS1 AISBL licence; see NOTICE.md. Do not edit by hand.\n\n"
        "use super::{ComponentSpec, AiSpec};\n\n"
        "pub static AIS: &[AiSpec] = &[\n"
        + "\n".join(rust_rows)
        + "\n];\n"
    )
    JSON.parent.mkdir(parents=True, exist_ok=True)
    JSON.write_text(json.dumps(json_rows, indent=1))
    print(f"wrote {len(unique)} AIs ({covered} fully covered) to {RUST}")
    print(f"wrote corpus plan to {JSON}")


if __name__ == "__main__":
    main()
