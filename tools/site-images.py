#!/usr/bin/env python3
"""Make the pictures the site uses from the designer itself, so they show what a buyer will see.

Writes `site/label-case.png` (row 2 of the sample list as the PDF prints it), `site/designer-batch.png`
(the designer with the sample list loaded) and `site/og.png` (the card shown when the site is shared).
Needs Google Chrome, Playwright for Python and poppler. Run it after the designer or homepage changes.
"""

import functools
import http.server
import subprocess
import tempfile
import threading
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"

CARD = """<!doctype html><html lang="en-GB"><meta charset="utf-8"><base href="{base}">
<link rel="stylesheet" href="styles.css"><style>
body {{ width: 1200px; height: 630px; overflow: hidden; border-top: 8px solid var(--accent); }}
.card {{ display: grid; grid-template-columns: 560px 1fr; gap: 48px; padding: 56px 60px 0; }}
.brand {{ gap: 14px; margin-bottom: 40px; }} .brand-mark {{ width: 44px; height: 26px; }} .brand-word {{ font-size: 28px; }}
h1 {{ margin: 0; font-size: 56px; line-height: 1.06; letter-spacing: -0.03em; }}
.card > div:first-child {{ padding-top: 40px; }}
.pitch {{ margin: 26px 0 0; font-size: 23px; line-height: 1.45; color: var(--ink-muted); }}
.proof-stage {{ zoom: 0.92; }} .mini-sheet td:nth-child(4), .mini-sheet th:nth-child(4) {{ display: none; }}
</style><div class="card"><div><div class="brand">{mark}<span class="brand-word">Batchmark</span></div>
<h1>Print a barcode label for every row of your spreadsheet</h1>
<p class="pitch">Wrong barcode numbers, lots and dates are found before you print. Free to try, £229 a year to print whole batches.</p></div>
{stage}</div></html>"""


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
    }

    def log_message(self, format, *args):  # noqa: A002 - stdlib signature
        pass


def serve(folder):
    server = http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), functools.partial(Handler, directory=str(folder))
    )
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{server.server_port}/"


def save(image, path, colors):
    image.convert("RGB").quantize(colors).save(path, optimize=True)
    print(f"{path.relative_to(ROOT)}: {image.width} x {image.height}, {path.stat().st_size // 1024} KB")


def main():
    with sync_playwright() as playwright, tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        browser = playwright.chromium.launch(executable_path="/usr/bin/google-chrome")
        page = browser.new_page(viewport={"width": 1440, "height": 1000}, device_scale_factor=2)
        page.goto(serve(ROOT / "apps/designer/web") + "#spreadsheet")
        page.wait_for_function("document.body.dataset.ready === 'true'")
        page.click("#load-sample-csv")
        page.wait_for_function("document.body.dataset.render === 'done'")
        page.wait_for_timeout(300)

        # The designer's right-hand panel, down to the download buttons.
        top = page.locator(".stage").bounding_box()
        offer = page.locator("#offer").bounding_box()
        shot = folder / "stage.png"
        page.screenshot(
            path=shot,
            full_page=True,
            clip={"x": top["x"], "y": top["y"], "width": top["width"], "height": offer["y"] - 2 - top["y"]},
        )
        save(Image.open(shot), SITE / "designer-batch.png", 128)

        page.check("#skip-bad")
        with page.expect_download() as waiting:
            page.click("#batch-pdf")
        waiting.value.save_as(folder / "labels.pdf")
        subprocess.run(
            ["pdftoppm", "-r", "203", "-l", "1", "-gray", folder / "labels.pdf", folder / "label"], check=True
        )
        save(Image.open(next(folder.glob("label*.pgm"))), SITE / "label-case.png", 16)

        base = serve(SITE)
        page = browser.new_page(viewport={"width": 1440, "height": 1000})
        page.goto(base)
        parts = {
            name: page.locator(selector).first.evaluate("node => node.outerHTML")
            for name, selector in (("mark", ".brand-mark"), ("stage", ".proof-stage"))
        }
        page = browser.new_page(viewport={"width": 1200, "height": 630})
        page.goto(base)
        page.set_content(CARD.format(base=base, **parts), wait_until="networkidle")
        page.screenshot(path=folder / "og.png")
        save(Image.open(folder / "og.png"), SITE / "og.png", 128)
        browser.close()


if __name__ == "__main__":
    main()
