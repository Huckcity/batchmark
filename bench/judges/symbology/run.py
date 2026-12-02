#!/usr/bin/env python3
"""J1 — symbology: in-spec decode must be 100%; degraded decode must match zint parity.

The case matrix is derived from the engine's `SUPPORTED` list (parsed from
`crates/symbology/src/lib.rs`), so adding or removing a judged symbology changes the judge with
no edit here. Payloads are fixed per symbology; a symbology present in `SUPPORTED` without
payloads fails the judge loudly instead of being skipped.

For every case:
  * our render must decode with ZXing-C++ (and zbar too for linear symbologies);
  * our render and a zint render of the same data must be degraded identically (blur, low
    contrast, rotation) and their decode rates compared per symbology (±2 pp).
"""

import argparse
import re
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

ROOT = Path(__file__).resolve().parents[3]
ENGINE = ROOT / "crates" / "symbology" / "src" / "lib.rs"

# Frozen contract variant -> Symbology::name(). Only used to read `SUPPORTED`; the matrix itself
# is whatever the engine currently lists there.
VARIANT_NAMES = {
    "Code128": "code128",
    "Gs1_128": "gs1-128",
    "Code39": "code39",
    "Code39Ext": "code39-ext",
    "Code93": "code93",
    "Itf": "itf",
    "Itf14": "itf-14",
    "Ean13": "ean-13",
    "Ean8": "ean-8",
    "UpcA": "upc-a",
    "UpcE": "upc-e",
    "Codabar": "codabar",
    "Msi": "msi",
    "Plessey": "plessey",
    "Telepen": "telepen",
    "Qr": "qr",
    "MicroQr": "micro-qr",
    "DataMatrix": "data-matrix",
    "Pdf417": "pdf417",
    "Aztec": "aztec",
    "MaxiCode": "maxicode",
    "DotCode": "dotcode",
    "HanXin": "han-xin",
    "DataBarOmni": "gs1-databar-omni",
    "DataBarTruncated": "gs1-databar-truncated",
    "DataBarStacked": "gs1-databar-stacked",
    "DataBarLimited": "gs1-databar-limited",
    "DataBarExpanded": "gs1-databar-expanded",
    "DataBarExpandedStacked": "gs1-databar-expanded-stacked",
}

# Five valid payloads per symbology; --sample uses the first two.
PAYLOADS = {
    "code128": [
        "LOT123",
        "ABC-12345",
        "0012345678901234",
        "Shipment-2026-12-02",
        "A1B2C3D4",
    ],
    "gs1-128": [
        "[01]12345678901231",
        "[01]01234567890128",
        "[01]12345678901231[10]ABC123",
        "[01]12345678901231[21]SERIAL9",
        "[01]12345678901231[17]261231",
    ],
    "code39": [
        "LOT123",
        "ABC-12345",
        "CODE39",
        "1234567890",
        "A-1.2/3+4",
    ],
    "code93": [
        "LOT123",
        "ABC-12345",
        "CODE93",
        "1234567890",
        "A1B2C3",
    ],
    "itf": [
        "12345678",
        "123456789012",
        "00000000",
        "9876543210",
        "1234567890",
    ],
    "itf-14": [
        "12345678901231",
        "00012345678905",
        "50123456789000",
        "40063813339314",
        "87654321098766",
    ],
    "ean-13": [
        "9781861972712",
        "4006381333931",
        "5901234123457",
        "1234567890128",
        "0001234567895",
    ],
    "ean-8": [
        "96385074",
        "73513537",
        "40063812",
        "12345670",
        "59012344",
    ],
    "upc-a": [
        "012345678905",
        "036000291452",
        "042100005264",
        "725272730706",
        "769123456780",
    ],
    "upc-e": [
        "01234565",
        "04252614",
        "01234505",
        "06543217",
        "01324358",
    ],
    "codabar": [
        "A123456A",
        "A40156B",
        "B12345C",
        "C987654D",
        "D001122A",
    ],
    "qr": [
        "hello",
        "https://example.com/batchmark/label/42?batch=2026-12-02",
        "Batchmark QR version selection test 0123456789",
        "x" * 120,
        "y" * 260,
    ],
    "data-matrix": [
        "hello",
        "lot123",
        "batch",
        "0123456789012345",
        "2026-12-02",
    ],
}

# zint barcode ids and the reference payload for "the same data".
ZINT_CODE = {
    "code128": "20",
    "gs1-128": "16",
    "code39": "8",
    "code93": "25",
    "itf": "3",
    "itf-14": "89",
    "ean-13": "13",
    "ean-8": "13",
    "upc-a": "34",
    "upc-e": "37",
    "codabar": "18",
    "msi": "47",
    "qr": "58",
    "data-matrix": "71",
}

# zint expects the data without a pre-computed check digit for these symbologies.
ZINT_TRIM = {
    "ean-8": 7,
    "itf-14": 13,
}

# Reference options: QR uses the engine's default ECC (Low); Data Matrix is square-only here.
ZINT_EXTRA = {
    "qr": ["--secure", "1"],
    "data-matrix": ["--square"],
}

TWO_DIMENSIONAL = {"qr", "data-matrix"}
DEGRADATIONS = ["blur", "contrast", "rotate"]
PARITY_TOLERANCE = 0.02


def engine_supported():
    text = ENGINE.read_text()
    match = re.search(
        r"pub const SUPPORTED:\s*&\[Symbology\]\s*=\s*&\[(.*?)\];", text, re.S
    )
    if not match:
        raise SystemExit(f"J1: no SUPPORTED list found in {ENGINE}")
    names = []
    for variant in re.findall(r"Symbology::(\w+)", match.group(1)):
        if variant not in VARIANT_NAMES:
            raise SystemExit(f"J1: unknown symbology variant {variant!r} in SUPPORTED")
        names.append(VARIANT_NAMES[variant])
    if len(set(names)) != len(names):
        raise SystemExit(f"J1: duplicate symbology in SUPPORTED: {names}")
    return names


def is_linear(name):
    return name not in TWO_DIMENSIONAL


def normalize(text):
    return text.replace("\x1d", "").replace("\u001d", "")


def upc_e_to_upc_a(payload):
    """Expand an 8-digit UPC-E payload (number system, 6 digits, check) to 12-digit UPC-A."""
    number_system = int(payload[0])
    d = [int(ch) for ch in payload[1:7]]
    check = payload[7]
    if d[5] <= 2:
        digits = [number_system, d[0], d[1], d[5], 0, 0, 0, 0, d[2], d[3], d[4]]
    elif d[5] == 3:
        digits = [number_system, d[0], d[1], d[2], 0, 0, 0, 0, 0, d[3], d[4]]
    elif d[5] == 4:
        digits = [number_system, d[0], d[1], d[2], d[3], 0, 0, 0, 0, 0, d[4]]
    else:
        digits = [number_system, d[0], d[1], d[2], d[3], d[4], 0, 0, 0, 0, d[5]]
    return "".join(str(digit) for digit in digits) + check


def accepted_forms(name, expected):
    forms = {normalize(expected)}
    if name == "gs1-128":
        forms = {re.sub(r"[\[\]()]", "", normalize(expected))}
    elif name == "upc-a":
        forms.add("0" + normalize(expected))
    elif name == "upc-e":
        upc_a = upc_e_to_upc_a(expected)
        forms.add(upc_a)
        forms.add("0" + upc_a)
    elif name == "ean-13" and expected.startswith("0"):
        # zbar reports a UPC-A (12 digits) for EAN-13 payloads with a leading zero.
        forms.add(normalize(expected)[1:])
    return forms


def match_texts(name, texts, expected):
    forms = accepted_forms(name, expected)
    if name == "gs1-128":
        # zbar splits FNC1-separated GS1 fields into separate results.
        joined = re.sub(r"[\[\]()]", "", normalize("".join(texts)))
        if joined in forms:
            return True
    for text in texts:
        cleaned = (
            re.sub(r"[\[\]()]", "", normalize(text))
            if name == "gs1-128"
            else normalize(text)
        )
        if cleaned in forms:
            return True
    return False


def decode_ok(name, path, expected):
    labels = [text for _, text in lib.zxing(path)]
    if not match_texts(name, labels, expected):
        return False
    if is_linear(name):
        return match_texts(name, lib.zbar(path), expected)
    return True


def render_reference(name, data, path):
    code = ZINT_CODE[name]
    reference = data[: ZINT_TRIM[name]] if name in ZINT_TRIM else data
    command = [
        lib.ROOTFS / "usr/bin/zint",
        "-b",
        code,
        "--data",
        reference,
        "--scale",
        "2",
        "-o",
        path,
    ]
    command += ZINT_EXTRA.get(name, [])
    result = lib.run(command)
    if result.returncode != 0:
        raise RuntimeError(f"zint {code} {reference!r}: {result.stderr.strip()}")


def run_case(name, data, index, tmp):
    ours = tmp / f"{name}-{index}-ours.png"
    reference = tmp / f"{name}-{index}-zint.png"
    lib.cli(
        "encode",
        "--symbology",
        name,
        "--data",
        data,
        "--out",
        ours,
        "--module-px",
        "2",
        "--height-px",
        "120",
    )
    render_reference(name, data, reference)

    row = {
        "symbology": name,
        "data": data if len(data) <= 40 else data[:37] + "...",
        "in_spec": decode_ok(name, ours, data),
        "degraded_ours": 0,
        "degraded_zint": 0,
        "degraded_total": 0,
    }
    for kind in DEGRADATIONS:
        ours_bad = lib.degrade(ours, tmp / f"{name}-{index}-ours-{kind}.png", kind)
        zint_bad = lib.degrade(
            reference, tmp / f"{name}-{index}-zint-{kind}.png", kind
        )
        row["degraded_ours"] += int(decode_ok(name, ours_bad, data))
        row["degraded_zint"] += int(decode_ok(name, zint_bad, data))
        row["degraded_total"] += 1
    return row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sample", action="store_true", help="two payloads per symbology")
    parser.add_argument("--full", action="store_true", help="five payloads per symbology")
    args = parser.parse_args()
    per_symbology = 2 if args.sample else 5

    supported = engine_supported()
    missing = [name for name in supported if name not in PAYLOADS]
    extra = [name for name in PAYLOADS if name not in supported]
    if missing or extra:
        lib.emit(
            "J1",
            f"case matrix out of sync: missing payloads {missing}, unlisted {extra}",
            False,
            {"supported": supported, "missing_payloads": missing, "extra_payloads": extra},
        )
        return

    tmp = Path(tempfile.mkdtemp(prefix="j1-"))
    rows = []
    cases = []
    errors = []
    for name in supported:
        ours_ok = 0
        ours_degraded = 0
        zint_degraded = 0
        attempts = 0
        total = 0
        for index, data in enumerate(PAYLOADS[name][:per_symbology]):
            try:
                case = run_case(name, data, index, tmp)
            except Exception as error:  # noqa: BLE001 - reported in the JSON, not swallowed
                errors.append({"symbology": name, "data": data, "error": str(error)})
                total += 1
                attempts += len(DEGRADATIONS)
                continue
            cases.append(case)
            total += 1
            ours_ok += int(case["in_spec"])
            ours_degraded += case["degraded_ours"]
            zint_degraded += case["degraded_zint"]
            attempts += case["degraded_total"]

        ours_rate = ours_degraded / attempts if attempts else 0.0
        zint_rate = zint_degraded / attempts if attempts else 0.0
        delta = abs(ours_rate - zint_rate)
        rows.append(
            {
                "symbology": name,
                "in_spec": f"{ours_ok}/{total}",
                "in_spec_rate": ours_ok / total if total else 0.0,
                "degraded_ours": f"{ours_degraded}/{attempts}",
                "degraded_zint": f"{zint_degraded}/{attempts}",
                "degraded_ours_rate": round(ours_rate, 4),
                "degraded_zint_rate": round(zint_rate, 4),
                "parity_delta_pp": round(delta * 100, 2),
                "parity_ok": delta <= PARITY_TOLERANCE + 1e-9,
            }
        )

    in_spec_ok = sum(int(row["in_spec"].split("/")[0]) for row in rows)
    in_spec_total = sum(int(row["in_spec"].split("/")[1]) for row in rows)
    total_attempts = sum(int(row["degraded_ours"].split("/")[1]) for row in rows)
    total_ours = sum(int(row["degraded_ours"].split("/")[0]) for row in rows)
    total_zint = sum(int(row["degraded_zint"].split("/")[0]) for row in rows)
    ours_rate = total_ours / total_attempts if total_attempts else 0.0
    zint_rate = total_zint / total_attempts if total_attempts else 0.0
    parity = all(row["parity_ok"] for row in rows)
    passed = (
        in_spec_ok == in_spec_total
        and in_spec_total > 0
        and parity
        and not errors
    )
    if errors:
        headline = f"in-spec {in_spec_ok}/{in_spec_total}; {len(errors)} case error(s)"
    else:
        worst = max((row["parity_delta_pp"] for row in rows), default=0.0)
        headline = (
            f"in-spec {in_spec_ok}/{in_spec_total}; degraded ours {ours_rate:.0%} "
            f"vs zint {zint_rate:.0%}; worst parity delta {worst:.1f}pp"
        )
    lib.emit(
        "J1",
        headline,
        passed,
        {
            "mode": "sample" if args.sample else "full",
            "supported": supported,
            "in_spec_ours": in_spec_ok,
            "in_spec_total": in_spec_total,
            "degraded_ours_rate": round(ours_rate, 4),
            "degraded_zint_rate": round(zint_rate, 4),
            "parity_within_2pp": parity,
            "symbologies": rows,
            "cases": cases,
            "errors": errors,
        },
    )


if __name__ == "__main__":
    main()
