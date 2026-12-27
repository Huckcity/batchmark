"""Shared helpers for Batchmark judges. Local tools only; no network."""

import json
import os
import re
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageEnhance, ImageFilter
import zxingcpp

ROOT = Path(__file__).resolve().parents[1]
BIN = Path(os.environ.get("BATCHMARK_BIN", ROOT / "target/release/batchmark"))
TOOLS = ROOT / "bench" / "tools"
ROOTFS = TOOLS / "root"
ZBARRAW = ROOT / "bench" / "bin" / "zbarraw"
GS1CHECK = TOOLS / "bin" / "gs1check"
GS1LIB = TOOLS / "gs1-syntax-engine" / "src" / "c-lib" / "build"

ENV = dict(os.environ)
ENV["LD_LIBRARY_PATH"] = ":".join(
    [str(ROOTFS / "usr/lib64"), str(ROOTFS / "usr/lib"), str(GS1LIB)]
)


def run(command, **kwargs):
    return subprocess.run(
        [str(part) for part in command],
        capture_output=True,
        text=True,
        env=ENV,
        **kwargs,
    )


def cli(*args):
    result = run([BIN, *args])
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip() or result.stdout.strip())
    return result.stdout


def cli_json(*args):
    return json.loads(cli(*args))


def zxing(path):
    image = Image.open(path).convert("L")
    return [
        (str(result.format).replace("BarcodeFormat.", ""), result.text or "")
        for result in zxingcpp.read_barcodes(image)
    ]


def zbar(path):
    """Decode a PNG with zbar via the raw-PGM bridge (no GraphicsMagick delegates)."""
    with tempfile.NamedTemporaryFile(suffix=".pgm", delete=False) as handle:
        pgm = Path(handle.name)
    Image.open(path).convert("L").save(pgm)
    result = run([ZBARRAW, pgm])
    pgm.unlink(missing_ok=True)
    if result.returncode not in (0, 4):
        return []
    return [line for line in result.stdout.splitlines() if line]


def zint(code, data, out, scale=2):
    result = run(
        [ROOTFS / "usr/bin/zint", "-b", code, "--data", data, "--scale", scale, "-o", out]
    )
    if result.returncode != 0:
        raise RuntimeError(f"zint {code} {data!r}: {result.stderr.strip()}")
    return out


def degrade(source, target, kind):
    image = Image.open(source).convert("L")
    if kind == "blur":
        image = image.filter(ImageFilter.GaussianBlur(0.8))
    elif kind == "contrast":
        image = ImageEnhance.Contrast(image).enhance(0.35)
    elif kind == "rotate":
        image = image.rotate(2.5, expand=True, fillcolor=255)
    image.save(target)
    return target


def zpl_labels(data):
    """Draw the `^GFA` fields of a ZPL file the way Zebra's programming guide describes them.

    Written from the guide, not from Batchmark's own reader, so it can judge what the emitter
    writes. Returns `(image, copies)` for each `^XA`...`^XZ` label.
    """
    labels = []
    for body in data.split("^XA")[1:]:
        body = body.split("^XZ")[0]
        width = int(re.search(r"\^PW(\d+)", body).group(1))
        height = int(re.search(r"\^LL(\d+)", body).group(1))
        copies = re.search(r"\^PQ(\d+)", body)
        image = Image.new("L", (width, height), 255)
        for field in re.finditer(
            r"\^FO(\d+),(\d+)\^GFA,(\d+),(\d+),(\d+),([^^]*)\^FS", body
        ):
            x, y, count, total, per_row = map(int, field.groups()[:5])
            if count != total or not 1 <= total <= 99_999:
                raise ValueError(f"bad ^GF counts {count},{total}")
            rows = _graphic_rows(field.group(6), per_row * 2, total // per_row)
            bits = Image.frombytes(
                "1", (per_row * 8, len(rows)), bytes.fromhex("".join(rows))
            )
            image.paste(0, (x, y), bits.convert("L"))
        labels.append((image, int(copies.group(1)) if copies else 1))
    return labels


def _graphic_rows(text, digits, count):
    rows = []
    row = ""
    repeat = 0
    for character in text:
        if character in "\r\n":
            continue
        if "G" <= character <= "Y":
            repeat += ord(character) - ord("F")
        elif "g" <= character <= "z":
            repeat += (ord(character) - ord("f")) * 20
        elif character in ",!":
            rows.append(row.ljust(digits, "0" if character == "," else "F"))
            row = ""
        elif character == ":":
            rows.append(rows[-1])
        else:
            row += character * (repeat or 1)
            repeat = 0
            if len(row) == digits:
                rows.append(row)
                row = ""
            elif len(row) > digits:
                raise ValueError("a ^GF row is longer than its width")
    if row or repeat or len(rows) != count:
        raise ValueError(f"^GF data has {len(rows)} rows, expected {count}")
    return rows


def pixel_agreement(a, b, size=(256, 128)):
    left = Image.open(a).convert("L").resize(size)
    right = Image.open(b).convert("L").resize(size)
    left_bits = left.point(lambda value: 255 if value > 128 else 0)
    right_bits = right.point(lambda value: 255 if value > 128 else 0)
    same = sum(
        1
        for x, y in zip(left_bits.getdata(), right_bits.getdata())
        if x == y
    )
    return same / (size[0] * size[1])


def emit(judge, headline, passed, details=None):
    print(
        json.dumps(
            {
                "judge": judge,
                "headline": headline,
                "pass": None if passed is None else bool(passed),
                "details": details or {},
            }
        )
    )
