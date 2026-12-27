#!/usr/bin/env python3
"""J9 — a whole spreadsheet in the browser, from the workbook to labels that scan.

Loads `products.xlsx` into the designer in headless Chrome the way a customer would, without a key
and then with one, downloads the PDF and ZPL files, and judges the files with tools Batchmark does
not ship: poppler measures and draws the PDF, `lib.zpl_labels` (written from Zebra's guide) draws
the ZPL, and ZXing-C++ reads every barcode. Each row must come out as many times as the workbook
asks, in order, with its own barcode number, date and lot.

Keys are signed here with the repository's public test seed. They work only in the build made by
`tools/build-designer.sh --test-key`, and the judge checks that the build that ships refuses them.

`--sample` prints with a key and checks the PDF. `--full` adds the ZPL file, the free download, every
state of the key box, all 13 barcode formats, a 5,000-row list and the phone layout. `--labelary`
also sends three finished labels to labelary.com and reads the barcodes in its pictures. `--base URL`
runs the checks that need no key against a live site.
"""

import argparse
import base64
import collections
import functools
import http.server
import json
import re
import subprocess
import sys
import tempfile
import threading
import time
import traceback
from pathlib import Path

from PIL import Image
import zxingcpp

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

import products

ROOT = Path(lib.__file__).resolve().parents[1]
WEB = ROOT / "apps" / "designer" / "web"
SHOTS = ROOT / "apps" / "designer" / "screenshots"
TEST_BUILD = ROOT / "target" / "designer-test" / "pkg"
CHROME = "/usr/bin/google-chrome"

# Published in the repository on purpose: seed bytes 0x07 repeated, and its public half.
TEST_SEED = bytes([7] * 32)
TEST_PUBLIC_KEY = b"6kpsY-KcUgq-9VB7Ey7F-ZVHdq6-vnuSQh7qaRRG0iw"
DAY = 86_400

# One value each format can hold, and what a reader should return for it.
FORMAT_ROWS = {
    "gs1-128": ("09501101531017", "09501101531017"),
    "code128": ("JAM-340/6 a", "JAM-340/6 a"),
    "qr": ("09501101531017", "09501101531017"),
    "data-matrix": ("09501101531017", "09501101531017"),
    "itf-14": ("09501101531017", "09501101531017"),
    "ean-13": ("9501101531017", "9501101531017"),
    "ean-8": ("95050003", "95050003"),
    "upc-a": ("614141000036", "0614141000036"),
    "upc-e": ("04252614", "0042100005264"),
    "code39": ("JAM-340", "JAM-340"),
    "code93": ("JAM-340", "JAM-340"),
    "itf": ("123456", "123456"),
    "codabar": ("31117013206375", "31117013206375"),
}
PRO_FORMATS = 9


# --------------------------------------------------------------------- set-up


class Handler(http.server.SimpleHTTPRequestHandler):
    """The designer's folder, with the wasm build under test in place of `pkg/`."""

    package = WEB / "pkg"
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
    }

    def log_message(self, format, *args):  # noqa: A002 - stdlib signature
        pass

    def translate_path(self, path):
        path = path.split("?")[0].split("#")[0]
        if path.startswith("/pkg/"):
            return str(self.package / Path(path).name)
        return super().translate_path(path)


def serve(package):
    handler = type("PackageHandler", (Handler,), {"package": package})
    server = http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), functools.partial(handler, directory=str(WEB))
    )
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_port}/"


def test_build():
    """Build the package that accepts test keys, unless a current one is there."""
    wasm = TEST_BUILD / "batchmark_designer_wasm_bg.wasm"
    sources = [
        path
        for folder in ("crates", "apps/designer/wasm/src", "apps/designer/sheet/src")
        for path in (ROOT / folder).rglob("*.rs")
    ]
    if not wasm.exists() or wasm.stat().st_mtime < max(path.stat().st_mtime for path in sources):
        subprocess.run(
            [str(ROOT / "tools" / "build-designer.sh"), "--test-key"], check=True, capture_output=True
        )
    return TEST_BUILD


def make_key(seed=TEST_SEED, expires=None, **claims):
    """A licence key, signed here from the format in docs rather than by Batchmark's own code."""
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

    def b64(data):
        return base64.urlsafe_b64encode(data).rstrip(b"=").decode()

    payload = {
        "v": 1,
        "tier": "pro",
        "email": "jo@hollinfarm.example",
        "session": "judge",
        "iat": int(time.time()) - 400 * DAY,
        **claims,
    }
    if expires is not None:
        payload["exp"] = expires
    message = f"BMK1.{b64(json.dumps(payload).encode())}"
    return f"{message}.{b64(Ed25519PrivateKey.from_private_bytes(seed).sign(message.encode()))}"


# --------------------------------------------------------------------- reading


def read_label(image):
    """Every barcode on one label: `({ai: value}, [other text], [symbology identifiers])`."""
    fields, plain, kinds = {}, [], []
    for symbol in zxingcpp.read_barcodes(image):
        kinds.append(symbol.symbology_identifier or "")
        text = symbol.text or ""
        found = re.findall(r"\((\d{2})\)([^()]*)", text)
        if found and symbol.symbology_identifier in ("]C1", "]Q3", "]d2"):
            for ai, value in found:
                if fields.get(ai, value) != value:
                    raise ValueError(f"two values for ({ai}) on one label")
                fields[ai] = value
        else:
            plain.append(text)
    return fields, plain, kinds


def pdf_facts(path):
    out = subprocess.run(["pdfinfo", str(path)], capture_output=True, text=True, check=True).stdout
    pages = int(re.search(r"^Pages:\s+(\d+)", out, re.M).group(1))
    sizes = subprocess.run(
        ["pdfinfo", "-f", "1", "-l", str(pages), str(path)], capture_output=True, text=True, check=True
    ).stdout
    points = {
        (float(width), float(height))
        for width, height in re.findall(r"Page\s+\d+ size:\s+([\d.]+) x ([\d.]+) pts", sizes)
    }
    return pages, [(round(w / 72 * 25.4, 2), round(h / 72 * 25.4, 2)) for w, h in points]


def pdf_images(path, folder, dpi):
    subprocess.run(
        ["pdftoppm", "-r", str(dpi), "-gray", str(path), str(folder / "page")], check=True
    )
    return [Image.open(name).convert("L") for name in sorted(folder.glob("page*.pgm"))]


def compare(labels, wanted):
    """The first few differences between the labels read and the labels asked for."""
    wrong = []
    if len(labels) != len(wanted):
        wrong.append(f"{len(labels)} labels, expected {len(wanted)}")
    for index, (got, want) in enumerate(zip(labels, wanted), 1):
        if got != want:
            wrong.append(f"label {index}: read {got}, expected {want}")
    return wrong[:5]


# ------------------------------------------------------------------------ page


class Designer:
    def __init__(self, page, base):
        self.page = page
        self.base = base

    def go(self, address="#spreadsheet"):
        self.page.goto("about:blank")
        self.page.goto(self.base + address, wait_until="networkidle")
        self.page.wait_for_function("document.body.dataset.ready === 'true'")

    def load(self, file):
        self.page.set_input_files("#csv-input", file)
        self.settled()

    def settled(self):
        self.page.wait_for_function(
            """() => !document.querySelector('#run-ready').hidden &&
                !document.querySelector('#batch-note').textContent.startsWith('Checking') &&
                document.querySelectorAll('#csv-rows tr').length > 0"""
        )
        self.page.wait_for_timeout(150)

    def text(self, selector):
        return self.page.inner_text(selector).strip()

    def tally(self):
        return tuple(
            int(self.text(f"#tally-{name}").replace(",", "")) for name in ("ready", "bad", "labels")
        )

    def download(self, kind, folder, timeout=120_000):
        with self.page.expect_download(timeout=timeout) as waiting:
            self.page.click(f"#batch-{kind}")
        target = Path(folder) / waiting.value.suggested_filename
        waiting.value.save_as(target)
        return target

    def add_key(self, key):
        """Type a key into the box. Returns the complaint, or "" when the page took it."""
        self.page.fill("#licence-key", key)
        self.page.click("#licence-add")
        self.page.wait_for_timeout(100)
        return self.text("#licence-error") if self.page.is_visible("#licence-error") else ""

    def pro(self):
        return self.page.evaluate("document.body.dataset.licence") == "pro"

    def choose_format(self, value):
        self.page.locator(f'label:has(input[name="symbology"][value="{value}"])').click()

    def overflow(self):
        return self.page.evaluate(
            "Math.max(0, document.documentElement.scrollWidth - window.innerWidth)"
        )


# ----------------------------------------------------------------------- judge


def free_checks(designer, check, folder):
    """What a visitor without a key gets."""
    page = designer.page
    designer.go()
    designer.load(products.WORKBOOK)
    wanted = products.expected()
    bad = products.bad_rows()
    labels = sum(copies for _, copies, _ in wanted)

    check("workbook-opens-on-the-product-sheet", "Case labels" in page.evaluate(
        "document.querySelector('#sheet-name').selectedOptions[0].textContent"))
    check("title-row-is-skipped", page.evaluate(
        "document.querySelector('#header-row').selectedOptions[0].textContent").startswith("Row 3:"))
    matched = {
        field: page.evaluate(
            "(id) => document.getElementById(id).selectedOptions[0].textContent", f"match-{field}"
        )
        for field in ("product", "code", "lot", "date", "copies")
    }
    check("columns-are-matched", matched == {
        "product": "Product", "code": "Case GTIN", "lot": "Lot no.", "date": "Best before end", "copies": "Cases",
    }, matched)
    check("counts", designer.tally() == (len(wanted), len(bad), labels), designer.tally())

    problems = {
        int(re.match(r"Row (\d+)", item).group(1)): item
        for item in page.eval_on_selector_all("#problems-list li", "items => items.map(i => i.innerText)")
    }
    check("bad-rows-are-named", set(problems) == set(bad), sorted(problems))
    check("bad-rows-say-what-is-wrong", all(words in problems.get(row, "") for row, words in bad.items()), problems)
    jargon = re.compile(r"\b(AI|FNC1|payload|mod-?10|charset|CSET|parse|null|undefined|NaN)\b")
    check("problems-are-in-plain-words", not any(jargon.search(text) for text in problems.values()))
    check("nothing-downloads-until-bad-rows-are-dealt-with",
          page.is_disabled("#batch-pdf") and page.is_disabled("#batch-zpl"), designer.text("#batch-note"))
    page.click("#problems-list li button")
    page.wait_for_function("!document.querySelector('#error-state').hidden")
    check("a-bad-row-shows-no-label", not page.is_visible("#preview"))
    page.check("#skip-bad")
    page.wait_for_timeout(100)

    pdf = designer.download("pdf", folder)
    pages, sizes = pdf_facts(pdf)
    check("free-pdf-has-three-labels", pages == 3, f"{pdf.name}: {pages}")
    check("free-pdf-is-label-size", len(sizes) == 1 and abs(sizes[0][0] - 100) < 0.05 and abs(sizes[0][1] - 150) < 0.05, sizes)
    drawn = Path(tempfile.mkdtemp(dir=folder))
    read = [read_label(image)[0] for image in pdf_images(pdf, drawn, 203)]
    check("free-pdf-reads-back", not compare(read, [fields for _, _, fields in wanted[:3]]),
          compare(read, [fields for _, _, fields in wanted[:3]]))
    zpl = designer.download("zpl", folder)
    read = [(read_label(image)[0], copies) for image, copies in lib.zpl_labels(zpl.read_text())]
    check("free-zpl-reads-back", not compare(read, [(fields, 1) for _, _, fields in wanted[:3]]),
          compare(read, [(fields, 1) for _, _, fields in wanted[:3]]))
    check("offer-gives-price-and-count", "£229 a year" in designer.text("#offer") and f"{labels} labels" in designer.text("#offer"),
          designer.text("#offer"))
    check("offer-links-to-checkout",
          page.locator('#offer a[href="https://buy.stripe.com/28E7sMdW46Jrdkd5PT9fW0X"]').count() == 1)

    designer.choose_format("itf-14")
    designer.settled()
    check("extra-formats-wait-for-a-key", page.is_disabled("#batch-pdf") and "need a Pro" in designer.text("#batch-note"),
          designer.text("#batch-note"))
    designer.choose_format("gs1-128")
    designer.settled()


def refused_key_checks(designer, check, shipped):
    """Keys that must not work. `shipped` is True for the build customers get."""
    designer.go()
    cases = [
        ("not-a-key", "hello", "not a Batchmark licence key"),
        ("damaged-key", make_key()[:-20], "damaged"),
        ("key-from-someone-else", make_key(seed=bytes([9] * 32)), "does not check out"),
        ("altered-key", altered(make_key()), "does not check out"),
    ]
    if shipped:
        cases += [
            ("test-key-in-shipped-build", make_key(), "does not check out"),
            ("test-key-with-expiry-in-shipped-build", make_key(expires=int(time.time()) + DAY), "does not check out"),
        ]
    else:
        cases.append(("expired-key", make_key(expires=int(time.time()) - 2 * DAY), "expired on"))
    for name, key, words in cases:
        said = designer.add_key(key)
        check(f"refuses-{name}", words in said and not designer.pro(), said)


def altered(key):
    """The same signature over different claims."""
    prefix, payload, signature = key.split(".")
    claims = json.loads(base64.urlsafe_b64decode(payload + "=" * (-len(payload) % 4)))
    claims["email"] = "someone@else.example"
    payload = base64.urlsafe_b64encode(json.dumps(claims).encode()).rstrip(b"=").decode()
    return f"{prefix}.{payload}.{signature}"


def pro_checks(designer, check, folder, full, labelary):
    """The whole batch with a key, read back label by label."""
    page = designer.page
    wanted = products.expected()
    each = [fields for _, copies, fields in wanted for _ in range(copies)]

    designer.go()
    designer.load(products.WORKBOOK)
    page.check("#skip-bad")
    key = make_key()
    said = designer.add_key(f"  {key[:60]}\n{key[60:]} ")
    check("takes-a-good-key", designer.pro() and not said, said)
    check("names-the-licence-holder", "jo@hollinfarm.example" in designer.text("#licence-active"))
    check("offer-goes-away", not page.is_visible("#offer"))
    check("button-counts-every-label", f"{len(each)} labels" in designer.text("#batch-pdf"), designer.text("#batch-pdf"))

    pdf = designer.download("pdf", folder)
    pages, sizes = pdf_facts(pdf)
    check("pdf-has-a-page-for-every-label", pages == len(each), f"{pages} of {len(each)}")
    check("pdf-pages-are-label-size", len(sizes) == 1 and abs(sizes[0][0] - 100) < 0.05 and abs(sizes[0][1] - 150) < 0.05, sizes)
    drawn = Path(tempfile.mkdtemp(dir=folder))
    images = pdf_images(pdf, drawn, 203)
    read = [read_label(image)[0] for image in images]
    check("every-pdf-label-reads-back", not compare(read, each), compare(read, each) or f"{len(read)} labels")
    check("result-says-what-was-left-out", "5 rows left out" in designer.text("#batch-result"), designer.text("#batch-result"))
    images[0].save(SHOTS / "batch-label.png")
    if not full:
        return {"labels": len(read)}

    # The bars must be as wide on paper as the page promises: measure one drawn at 1,200 dpi.
    fine = Path(tempfile.mkdtemp(dir=folder))
    subprocess.run(["pdftoppm", "-r", "1200", "-gray", "-l", "1", str(pdf), str(fine / "page")], check=True)
    bar = narrowest_bar_mm(Image.open(next(fine.glob("page*.pgm"))), 1200)
    check("bars-are-wide-enough-for-cases", bar >= 0.495, f"{bar:.3f} mm")

    zpl = designer.download("zpl", folder)
    labels = lib.zpl_labels(zpl.read_text())
    read = [(read_label(image)[0], copies) for image, copies in labels]
    asked = [(fields, copies) for _, copies, fields in wanted]
    check("one-zpl-file-holds-every-row", not compare(read, asked), compare(read, asked) or f"{len(read)} rows")
    check("zpl-prints-every-copy", sum(copies for _, copies in labels) == len(each))
    check("zpl-is-label-size", {image.size for image, _ in labels} == {(800, 1199)} or
          all(abs(image.width - 799) <= 1 and abs(image.height - 1199) <= 1 for image, _ in labels),
          collections.Counter(image.size for image, _ in labels))
    if labelary:
        check("labelary-draws-the-same-labels", *labelary_check(zpl.read_text(), asked, folder))

    designer.go()
    check("key-is-remembered", designer.pro())
    page.click("#licence-remove")
    page.wait_for_timeout(100)
    check("key-can-be-removed", not designer.pro() and page.evaluate("localStorage.getItem('batchmark.licence')") is None)
    designer.go()
    check("removed-key-stays-removed", not designer.pro())
    designer.go(f"#key={key}")
    check("claim-page-link-adds-the-key", designer.pro())
    check("key-leaves-the-address-bar", "BMK1" not in page.url, page.url)
    return {"labels": len(each), "zpl_rows": len(labels), "bar_mm": round(bar, 3)}


def narrowest_bar_mm(image, dpi):
    """Width of the thinnest black run across the first barcode ZXing finds."""
    symbol = zxingcpp.read_barcodes(image.convert("L"))[0].position
    y = (symbol.top_left.y + symbol.bottom_left.y) // 2
    left, right = symbol.top_left.x - 4, symbol.top_right.x + 4
    row = image.convert("L").crop((left, y, right, y + 1)).point(lambda value: 0 if value < 128 else 1)
    runs, last, length = [], None, 0
    for value in row.tobytes():
        if value == last:
            length += 1
        else:
            if last == 0:
                runs.append(length)
            last, length = value, 1
    return min(runs) / dpi * 25.4


def labelary_check(text, asked, folder):
    import requests

    labels = [f"^XA{body.split('^XZ')[0]}^XZ" for body in text.split("^XA")[1:]]
    wrong = []
    for index in (0, len(labels) // 2, len(labels) - 1):
        response = requests.post(
            "https://api.labelary.com/v1/printers/8dpmm/labels/3.94x5.91/0/",
            data=re.sub(r"\^PQ[\d,YN]+", "", labels[index]).encode(),
            headers={"Accept": "image/png"},
            timeout=30,
        )
        response.raise_for_status()
        picture = Path(folder) / f"labelary-{index}.png"
        picture.write_bytes(response.content)
        fields = read_label(Image.open(picture).convert("L"))[0]
        if fields != asked[index][0]:
            wrong.append(f"row {index}: {fields}")
        time.sleep(0.5)
    return not wrong, wrong or "3 labels"


def format_checks(designer, check, folder):
    """All 13 formats print from a spreadsheet and scan."""
    seen = {}
    for symbology, (value, expected) in FORMAT_ROWS.items():
        designer.go()
        sheet = Path(folder) / f"{symbology}.csv"
        sheet.write_text(f"Product,Barcode,Labels\nBramble Jam,{value},2\n")
        designer.choose_format(symbology)
        designer.load(sheet)
        if designer.page.is_disabled("#batch-pdf"):
            seen[symbology] = f"no file: {designer.text('#problems-list')} {designer.text('#batch-note')}"
            continue
        pdf = designer.download("pdf", folder)
        drawn = Path(tempfile.mkdtemp(dir=folder))
        fields, plain, _ = read_label(pdf_images(pdf, drawn, 203)[-1])
        got = fields.get("01") or (plain[0].strip("ABCD") if symbology == "codabar" and plain else plain[0] if plain else None)
        zpl = lib.zpl_labels(designer.download("zpl", folder).read_text())
        zfields, zplain, _ = read_label(zpl[0][0])
        zgot = zfields.get("01") or (zplain[0].strip("ABCD") if symbology == "codabar" and zplain else zplain[0] if zplain else None)
        seen[symbology] = "ok" if got == zgot == expected and zpl[0][1] == 2 else f"PDF {got!r}, ZPL {zgot!r}, expected {expected!r}"
    failed = {name: result for name, result in seen.items() if result != "ok"}
    check("all-13-formats-print-and-scan", not failed and len(seen) == 13, failed or "13 of 13")


def long_list_checks(designer, check, folder):
    """5,000 rows: the page keeps answering, the file is right, and Stop works."""
    page = designer.page
    lines = ["Product,Case GTIN,Lot,Best before,Labels"]
    for index in range(5000):
        lines.append(f"Product {index},{products.gtin(index % 1000)},L{index:05d},31/03/2028,1")
    sheet = Path(folder) / "long.csv"
    sheet.write_text("\n".join(lines))
    designer.go()
    designer.choose_format("gs1-128")
    started = time.time()
    page.set_input_files("#csv-input", sheet)
    page.wait_for_function("document.querySelector('#tally-ready').textContent === '5,000'", timeout=60_000)
    checked = time.time() - started
    started = time.time()
    zpl = designer.download("zpl", folder, timeout=240_000)
    made = time.time() - started
    text = zpl.read_text()
    bodies = text.count("^XA")
    last = lib.zpl_labels(text[text.rindex("^XA"):])[0][0]
    check("5000-rows-in-one-zpl", bodies == 5000 and read_label(last)[0].get("10") == "L04999", bodies)
    started = time.time()
    pdf = designer.download("pdf", folder, timeout=240_000)
    drawn = time.time() - started
    pages, _ = pdf_facts(pdf)
    check("5000-rows-in-one-pdf", pages == 5000, pages)
    page.click("#batch-pdf")
    page.wait_for_selector("#batch-stop", state="visible")
    page.click("#batch-stop")
    page.wait_for_selector("#batch-progress", state="hidden", timeout=5000)
    check("stop-stops", page.is_enabled("#batch-pdf") and not page.is_visible("#batch-result"))
    check("long-list-is-quick", checked < 20 and made < 60 and drawn < 90,
          f"check {checked:.1f} s, ZPL {made:.1f} s, PDF {drawn:.1f} s")
    return {
        "check_s": round(checked, 1), "zpl_s": round(made, 1), "pdf_s": round(drawn, 1),
        "zpl_mb": round(zpl.stat().st_size / 1e6, 1), "pdf_mb": round(pdf.stat().st_size / 1e6, 1),
    }


def layout_checks(designer, check):
    page = designer.page
    for width in (1440, 390):
        page.set_viewport_size({"width": width, "height": 1000})
        designer.go()
        designer.load(products.WORKBOOK)
        page.wait_for_function("document.body.dataset.render === 'done'")
        check(f"fits-{width}px", designer.overflow() == 0, designer.overflow())
        page.evaluate("window.scrollTo(0, 0)")
        page.screenshot(path=str(SHOTS / f"batch-{width}.png"), full_page=True)
    page.set_viewport_size({"width": 1440, "height": 1000})


def judge(args, check):
    from playwright.sync_api import sync_playwright

    facts = {}
    errors = []
    servers = []
    with sync_playwright() as playwright, tempfile.TemporaryDirectory() as folder:
        browser = playwright.chromium.launch(
            executable_path=CHROME, headless=True, args=["--no-sandbox", "--disable-dev-shm-usage"]
        )

        def visit(base):
            context = browser.new_context(viewport={"width": 1440, "height": 1000}, accept_downloads=True)
            page = context.new_page()
            page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
            page.on("pageerror", lambda e: errors.append(str(e)))
            return Designer(page, base)

        try:
            if args.base:
                shipped = visit(args.base)
                free_checks(shipped, check, folder)
                refused_key_checks(shipped, check, shipped=True)
                layout_checks(shipped, check)
            else:
                check("shipped-build-has-no-test-key",
                      TEST_PUBLIC_KEY not in (WEB / "pkg" / "batchmark_designer_wasm_bg.wasm").read_bytes())
                server, base = serve(WEB / "pkg")
                servers.append(server)
                if args.full:
                    shipped = visit(base)
                    free_checks(shipped, check, folder)
                    refused_key_checks(shipped, check, shipped=True)
                    layout_checks(shipped, check)
                server, base = serve(test_build())
                servers.append(server)
                keyed = visit(base)
                if args.full:
                    refused_key_checks(keyed, check, shipped=False)
                facts.update(pro_checks(keyed, check, folder, args.full, args.labelary))
                if args.full:
                    format_checks(keyed, check, folder)
                    facts["long_list"] = long_list_checks(keyed, check, folder)
            check("no-console-errors", not errors, errors[:5])
        finally:
            browser.close()
            for server in servers:
                server.shutdown()
    return facts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--sample", action="store_true")
    mode.add_argument("--full", action="store_true")
    parser.add_argument("--labelary", action="store_true", help="also ask labelary.com to draw three labels")
    parser.add_argument("--base", help="judge the free page at this address, such as https://batchmark.dev/designer/")
    args = parser.parse_args()
    args.full = not args.sample

    checks = []

    def check(name, passed, detail=""):
        checks.append({"name": name, "pass": bool(passed), "detail": str(detail)[:600]})

    details = {"mode": "full" if args.full else "sample", "checks": checks}
    try:
        SHOTS.mkdir(parents=True, exist_ok=True)
        details.update(judge(args, check))
    except Exception:
        check("ran-to-the-end", False, traceback.format_exc()[-600:])
        details["traceback"] = traceback.format_exc()[-4000:]
    passed = sum(entry["pass"] for entry in checks)
    headline = f"{passed}/{len(checks)} checks"
    if "zpl_rows" in details:
        headline += f" · {details['labels']} labels printed from a 26-row workbook, every barcode read back from PDF and ZPL · 13 formats"
    lib.emit("J9", headline, passed == len(checks) and bool(checks), details)


if __name__ == "__main__":
    main()
