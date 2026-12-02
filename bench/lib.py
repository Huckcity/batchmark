"""Shared helpers for Batchmark judges. Local tools only; no network."""

import json
import os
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
