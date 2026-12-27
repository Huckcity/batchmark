#!/usr/bin/env python3
"""J8 — M1 designer: local wasm label proof in a real browser.

Serves `apps/designer/web` with `python3 -m http.server` semantics, drives the page in headless
Chrome through Playwright, decodes the live proof image with ZXing-C++, exercises the GS1 panel,
downloads files, and checks both 1280px and 380px layouts for console errors and overflow.
Default symbology, GS1 FNC1 identifiers, helper-text spacing, sticky alignment, input heights and
card widths are asserted so the reviewed defects cannot regress.

`--sample` runs the core path (boot, default GS1-128 proof, Code 128 warning, GS1 valid/invalid,
PNG download, both screenshots). `--full` adds the remaining symbologies, CSV import, SVG/ZPL
downloads, orientation and the error state. J9 judges the spreadsheet view. One JSON line on stdout, same shape as the
other judges.
"""

import argparse
import base64
import re
import functools
import http.server
import json
import subprocess
import sys
import tempfile
import threading
import traceback
from pathlib import Path

from PIL import Image
import zxingcpp

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

ROOT = Path(lib.__file__).resolve().parents[1]
WEB = ROOT / "apps" / "designer" / "web"
SHOTS = ROOT / "apps" / "designer" / "screenshots"
CHROME = "/usr/bin/google-chrome"
GTIN = "09501101530003"
LOT = "LOT-77A"
EXPIRY = "2027-01-31"
GS1_EXPIRY = "270131"
PRODUCT = "Cold Brew Concentrate"
GS1_RAW = f"01{GTIN}17{GS1_EXPIRY}10{LOT}"
# The same fields typed lot first, which needs a separator after the lot.
GS1_TYPED = f"01{GTIN}10{LOT}\x1d17{GS1_EXPIRY}"
GS1_TEXT = "".join(
    character for character in f"01{GTIN}17{GS1_EXPIRY}10{LOT}" if character.isalnum()
)
BANNED_UI = ["m1 free tier", "m1 designer", "contract schema", "compiled to wasm", "labeldoc"]
COPY_LINT = Path.home() / ".agents" / "skills" / "tools" / "copy-lint.sh"


def run_copy_lint_html(pages_html):
    """Run estate copy-lint.sh --file on each rendered HTML document."""
    if not COPY_LINT.exists():
        return False, f"copy-lint.sh not found at {COPY_LINT}"
    failures = []
    with tempfile.TemporaryDirectory() as tmpdir:
        for name, html in pages_html:
            target = Path(tmpdir) / name
            target.write_text(html, encoding="utf-8")
            result = subprocess.run(
                ["bash", str(COPY_LINT), "--file", str(target)],
                capture_output=True,
                text=True,
            )
            if result.returncode != 0:
                summary = " | ".join(
                    line.strip()
                    for line in (result.stdout + "\n" + result.stderr).splitlines()
                    if line.strip()
                )
                failures.append(f"{name}: {summary}")
    if failures:
        return False, "; ".join(failures)
    return True, f"clean ({len(pages_html)} pages)"


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    """Static server without request logging; correct types for wasm and JS modules."""

    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".mjs": "text/javascript",
        ".svg": "image/svg+xml",
    }

    def log_message(self, format, *args):  # noqa: A002 - stdlib signature
        pass


def serve(directory):
    handler = functools.partial(QuietHandler, directory=str(directory))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, f"http://127.0.0.1:{server.server_port}/"


def normalized(text):
    return "".join(character for character in str(text or "") if character.isalnum())


def decode_file(path):
    return lib.zxing(str(path))


def capture_preview(page, path):
    data_url = page.evaluate(
        """() => {
            const image = document.querySelector('#preview');
            if (!image || !image.naturalWidth) return null;
            const canvas = document.createElement('canvas');
            canvas.width = image.naturalWidth;
            canvas.height = image.naturalHeight;
            canvas.getContext('2d').drawImage(image, 0, 0);
            return canvas.toDataURL('image/png');
        }"""
    )
    if not data_url:
        return None
    path.write_bytes(base64.b64decode(data_url.split(",", 1)[1]))
    return path


def preview_src(page):
    return page.evaluate("document.querySelector('#preview').getAttribute('src') || ''")


def wait_for_new_render(page, previous_src, timeout=20000):
    page.wait_for_function(
        """(old) => {
            const image = document.querySelector('#preview');
            return document.body.dataset.render === 'done' &&
                image && !image.hidden && image.complete && image.naturalWidth > 0 &&
                image.getAttribute('src') && image.getAttribute('src') !== old;
        }""",
        arg=previous_src,
        timeout=timeout,
    )


def select_symbology(page, value):
    page.locator(f'label.sym-card:has(input[value="{value}"])').click()
    assert page.is_checked(f'input[name="symbology"][value="{value}"]'), f"{value} not selected"


def set_viewport(page, width, height):
    page.set_viewport_size({"width": width, "height": height})
    page.wait_for_timeout(120)


def overflow_px(page):
    return page.evaluate(
        "Math.max(0, document.documentElement.scrollWidth - window.innerWidth)"
    )


def decode_details(path):
    image = Image.open(path).convert("L")
    return [
        {
            "format": str(result.format).replace("BarcodeFormat.", ""),
            "text": result.text or "",
            "bytes": bytes(result.bytes or b"").decode("latin-1"),
            "symbology": result.symbology_identifier or "",
        }
        for result in zxingcpp.read_barcodes(image)
    ]


def element_rect(page, selector):
    return page.evaluate(
        """(selector) => {
            const element = document.querySelector(selector);
            if (!element) return null;
            const box = element.getBoundingClientRect();
            return {
                left: box.left, top: box.top, right: box.right, bottom: box.bottom,
                width: box.width, height: box.height,
            };
        }""",
        selector,
    )


def rects_intersect(first, second):
    return (
        first["left"] < second["right"]
        and first["right"] > second["left"]
        and first["top"] < second["bottom"]
        and first["bottom"] > second["top"]
    )


def screenshot_top(page, path):
    page.evaluate("window.scrollTo(0, 0)")
    page.wait_for_timeout(120)
    page.screenshot(path=str(path), full_page=True)


def body_text(page):
    return page.inner_text("body").lower()


def run(args):
    checks = []

    def check(name, passed, detail=""):
        checks.append({"name": name, "pass": bool(passed), "detail": str(detail)[:500]})
        return bool(passed)

    mode = "sample" if args.sample else "full"
    screenshots = {}
    barcodes = {}

    missing = [
        str(path.relative_to(ROOT))
        for path in [
            WEB / "index.html",
            WEB / "app.js",
            WEB / "app.css",
            WEB / "pkg" / "batchmark_designer_wasm.js",
            WEB / "pkg" / "batchmark_designer_wasm_bg.wasm",
        ]
        if not path.exists()
    ]
    if missing:
        lib.emit(
            "J8",
            "designer assets missing: " + ", ".join(missing),
            False,
            {"mode": mode, "checks": checks, "missing": missing},
        )
        return

    if not Path(CHROME).exists():
        lib.emit(
            "J8",
            f"headless Chrome not found at {CHROME}",
            False,
            {"mode": mode, "checks": checks},
        )
        return

    try:
        from playwright.sync_api import sync_playwright
    except ImportError as error:
        lib.emit(
            "J8",
            "Playwright missing: python3 -m pip install --user playwright",
            False,
            {"mode": mode, "checks": checks, "error": str(error)},
        )
        return

    SHOTS.mkdir(parents=True, exist_ok=True)
    server = None
    console_errors = []
    try:
        server, base = serve(WEB)
        with sync_playwright() as playwright:
            browser = playwright.chromium.launch(
                executable_path=CHROME,
                headless=True,
                args=["--no-sandbox", "--disable-dev-shm-usage"],
            )
            context = browser.new_context(
                viewport={"width": 1280, "height": 1000},
                device_scale_factor=1,
                accept_downloads=True,
            )
            page = context.new_page()
            page.on(
                "console",
                lambda message: console_errors.append(f"console:{message.text}")
                if message.type == "error"
                else None,
            )
            page.on("pageerror", lambda error: console_errors.append(f"pageerror:{error}"))

            page.goto(base, wait_until="networkidle", timeout=45000)
            page.wait_for_function(
                "document.body.dataset.ready === 'true'", timeout=45000
            )

            # ---------------------------------------------------------------- boot
            check("page-title", "Batchmark Designer" in page.title(), page.title())
            check(
                "heading-renders",
                "Label" in page.inner_text("h1") and page.is_visible("h1"),
                page.inner_text("h1"),
            )
            check("empty-state", page.is_visible("#empty-state"), "Blank stock")
            check(
                "engine-ready",
                page.evaluate("document.body.dataset.engine") == "ready",
                page.evaluate("document.body.dataset.engine"),
            )
            check(
                "no-overflow-desktop-empty",
                overflow_px(page) <= 1,
                f"{overflow_px(page)}px",
            )
            empty_shot = SHOTS / "empty-desktop.png"
            screenshot_top(page, empty_shot)
            screenshots["empty_desktop"] = str(empty_shot.relative_to(ROOT))

            # ------------------------------------------------------------ example
            previous = preview_src(page)
            page.fill("#product-name", PRODUCT)
            page.fill("#gtin", GTIN)
            page.fill("#lot", LOT)
            page.fill("#expiry", EXPIRY)
            wait_for_new_render(page, previous)
            page.wait_for_function(
                "document.querySelector('#preview').naturalWidth > 0", timeout=15000
            )
            check(
                "preview-renders",
                page.is_visible("#preview")
                and page.evaluate("document.querySelector('#preview').naturalWidth") > 0,
                page.inner_text("#preview-meta"),
            )
            check(
                "preview-meta",
                "300 dpi" in page.inner_text("#preview-meta")
                and "70 × 45 mm" in page.inner_text("#preview-meta"),
                page.inner_text("#preview-meta"),
            )
            active_orientation = page.get_attribute(".seg-btn.is-active", "data-orientation")
            meta_match = re.search(
                r"(\d+(?:\.\d+)?) × (\d+(?:\.\d+)?) mm", page.inner_text("#preview-meta")
            )
            orientation_default_ok = (
                active_orientation == "Landscape"
                and meta_match is not None
                and float(meta_match.group(1)) > float(meta_match.group(2))
            )
            check(
                "orientation-default-matches-stock",
                orientation_default_ok,
                f"{active_orientation} · {page.inner_text('#preview-meta')}",
            )
            check(
                "no-overflow-desktop-filled",
                overflow_px(page) <= 1,
                f"{overflow_px(page)}px",
            )

            # ------------------------------------------------------ default proof
            selected = page.evaluate(
                "document.querySelector('input[name=\"symbology\"]:checked')?.value"
            )
            check(
                "default-symbology-gs1-128",
                selected == "gs1-128",
                selected,
            )
            check(
                "default-warning-hidden",
                page.is_hidden("#sym-warning"),
                "GS1-128 is GS1 by definition",
            )
            default_path = SHOTS / "preview-default.png"
            capture_preview(page, default_path)
            default_results = decode_details(default_path)
            barcodes["default"] = default_results
            screenshots["default_preview"] = str(default_path.relative_to(ROOT))
            default_gs1 = next(
                (result for result in default_results if result["symbology"] == "]C1"),
                None,
            )
            check(
                "default-gs1-payload",
                default_gs1 is not None
                and default_gs1["format"].lower() == "code 128"
                and default_gs1["bytes"] == GS1_RAW
                and GS1_TEXT in normalized(default_gs1["text"]),
                default_results,
            )

            # ------------------------------------------------------------ layout
            page.evaluate("window.scrollTo(0, 0)")
            page.wait_for_timeout(120)
            layout = page.evaluate(
                """() => {
                    const stage = document.querySelector('.stage');
                    const controls = document.querySelector('.controls');
                    const style = getComputedStyle(stage);
                    const stageBox = stage.getBoundingClientRect();
                    const controlsBox = controls.getBoundingClientRect();
                    const box = (selector) => {
                        const rect = document.querySelector(selector).getBoundingClientRect();
                        return {top: rect.top, height: rect.height, button: rect.bottom};
                    };
                    return {
                        scrollY: window.scrollY,
                        position: style.position,
                        stageTop: stageBox.top,
                        controlsTop: controlsBox.top,
                        width: box('#label-width'),
                        height: box('#label-height'),
                        expiry: box('#expiry'),
                        copies: box('#copies'),
                    };
                }"""
            )
            check(
                "preview-sticky-top-aligned",
                layout["position"] == "sticky"
                and layout["scrollY"] == 0
                and abs(layout["stageTop"] - layout["controlsTop"]) <= 8,
                {
                    "position": layout["position"],
                    "stageTop": layout["stageTop"],
                    "controlsTop": layout["controlsTop"],
                    "scrollY": layout["scrollY"],
                },
            )
            heights = [
                layout[name]["height"]
                for name in ("width", "height", "expiry", "copies")
            ]
            check(
                "input-heights-equal",
                max(heights) - min(heights) <= 1,
                dict(zip(("width", "height", "expiry", "copies"), heights)),
            )
            check(
                "input-baselines-aligned",
                abs(layout["width"]["top"] - layout["height"]["top"]) <= 1
                and abs(layout["expiry"]["top"] - layout["copies"]["top"]) <= 1,
                {
                    "widthHeight": layout["width"]["top"] - layout["height"]["top"],
                    "expiryCopies": layout["expiry"]["top"] - layout["copies"]["top"],
                },
            )
            page.click('.mode[data-view="batch"]')
            page.wait_for_selector(".dropzone", timeout=5000)
            drop = element_rect(page, ".dropzone")
            batch_hint = element_rect(page, "#batch-hint")
            check(
                "batch-dropzone-no-overlap",
                not rects_intersect(drop, batch_hint)
                and batch_hint["top"] >= drop["bottom"],
                {"gap": round(batch_hint["top"] - drop["bottom"], 2)},
            )
            page.click('.mode[data-view="single"]')
            page.wait_for_function("document.body.dataset.render === 'done'", timeout=10000)
            check(
                "one-label-kept-between-views",
                page.input_value("#gtin") == GTIN
                and "70 × 45 mm" in page.inner_text("#preview-meta"),
                page.inner_text("#preview-meta"),
            )

            # ------------------------------------------------------ Code 128 proof
            previous = preview_src(page)
            select_symbology(page, "code128")
            wait_for_new_render(page, previous)
            warning = page.inner_text("#sym-warning")
            check(
                "code128-warning-visible",
                page.is_visible("#sym-warning")
                and "gs1" in warning.lower()
                and "code 128" in warning.lower(),
                warning.replace("\n", " / "),
            )
            code_path = SHOTS / "preview-code128.png"
            capture_preview(page, code_path)
            code_results = decode_details(code_path)
            barcodes["code128"] = code_results
            check(
                "code128-decode",
                any(
                    GTIN in result["text"]
                    and result["format"].lower() == "code 128"
                    and result["symbology"] != "]C1"
                    for result in code_results
                ),
                code_results,
            )

            previous = preview_src(page)
            select_symbology(page, "gs1-128")
            wait_for_new_render(page, previous)
            check(
                "code128-warning-clears",
                page.is_hidden("#sym-warning"),
                "GS1-128 selected",
            )

            # ----------------------------------------------------------- GS1 panel
            previous = preview_src(page)
            page.fill("#gs1-input", f"(01){GTIN}(10){LOT}(17)270131")
            page.wait_for_selector('#gs1-status[data-state="valid"]', timeout=10000)
            wait_for_new_render(page, previous)
            typed_path = SHOTS / "preview-typed-gs1.png"
            capture_preview(page, typed_path)
            typed_results = decode_details(typed_path)
            check(
                "gs1-typed-separator",
                any(result["bytes"] == GS1_TYPED for result in typed_results),
                typed_results,
            )
            check(
                "gs1-valid",
                "VALID" in page.inner_text("#gs1-status")
                and page.locator(".gs1-element").count() == 3,
                page.inner_text("#gs1-panel")[:240].replace("\n", " / "),
            )

            page.fill("#gs1-input", "(01)09501101530004(10)")
            page.wait_for_selector('#gs1-status[data-state="invalid"]', timeout=10000)
            issue_text = page.inner_text("#gs1-panel")
            check(
                "gs1-invalid",
                page.locator(".gs1-issue").count() >= 1 and "check digit" in issue_text.lower(),
                issue_text[:240].replace("\n", " / "),
            )

            page.click("#gs1-sync")
            page.wait_for_selector('#gs1-status[data-state="valid"]', timeout=10000)
            check(
                "gs1-sync-from-fields",
                f"(01){GTIN}" in page.input_value("#gs1-input"),
                page.input_value("#gs1-input"),
            )

            # ---------------------------------------------------------- screenshots
            set_viewport(page, 1280, 1000)
            desktop_shot = SHOTS / "desktop.png"
            screenshot_top(page, desktop_shot)
            screenshots["desktop"] = str(desktop_shot.relative_to(ROOT))
            desktop_text = body_text(page)
            banned = [phrase for phrase in BANNED_UI if phrase in desktop_text]
            check("copy-no-internal-strings", not banned, banned)
            milestone = re.search(r"\bM[0-9]\b", desktop_text)
            check(
                "copy-no-milestone-names",
                milestone is None,
                milestone.group(0) if milestone else "none",
            )
            site_texts = []
            site_html = []
            site_pages_html = []
            site_overflow_380 = []
            for page_name in (
                "index.html",
                "vs-bartender.html",
                "gs1-barcode-generator.html",
                "zpl-label-printing.html",
                "terms.html",
                "privacy.html",
                "refunds.html",
            ):
                site_page = context.new_page()
                site_page.set_viewport_size({"width": 380, "height": 900})
                site_page.goto(
                    (ROOT / "site" / page_name).as_uri(),
                    wait_until="domcontentloaded",
                    timeout=20000,
                )
                rendered_html = site_page.content()
                site_texts.append(site_page.inner_text("body"))
                site_html.append(rendered_html)
                site_pages_html.append((page_name, rendered_html))
                ov = overflow_px(site_page)
                if ov > 1:
                    site_overflow_380.append(f"{page_name}:{ov}px")
                site_page.close()
            site_joined = "\n".join(site_texts)
            site_joined_html = "\n".join(site_html)
            site_milestone = re.search(r"\bM[0-9]\b", site_joined)
            check(
                "site-no-milestone-names",
                site_milestone is None,
                site_milestone.group(0) if site_milestone else "none",
            )
            check(
                "site-live-buy-link",
                "https://buy.stripe.com/28E7sMdW46Jrdkd5PT9fW0X" in site_joined_html,
                "live Pro payment link present",
            )
            site_sandbox = re.search(r"sandbox|test mode|test link", site_joined, re.I)
            check(
                "site-no-sandbox-wording",
                site_sandbox is None,
                site_sandbox.group(0) if site_sandbox else "none",
            )
            site_unpublished = re.search(
                r"not published|not yet published|preview candidate|local preview",
                site_joined,
                re.I,
            )
            check(
                "site-no-unpublished-wording",
                site_unpublished is None,
                site_unpublished.group(0) if site_unpublished else "none",
            )
            check(
                "site-no-overflow-380",
                not site_overflow_380,
                site_overflow_380 or f"0px across {len(site_pages_html)} pages",
            )
            site_lint_ok, site_lint_detail = run_copy_lint_html(site_pages_html)
            check("site-copy-lint", site_lint_ok, site_lint_detail)
            designer_lint_ok, designer_lint_detail = run_copy_lint_html(
                [("designer.html", page.content())]
            )
            check("designer-copy-lint", designer_lint_ok, designer_lint_detail)

            set_viewport(page, 380, 900)
            page.evaluate("window.scrollTo(0, 0)")
            page.wait_for_timeout(120)
            mobile_overflow = overflow_px(page)
            mobile_cards = page.evaluate(
                """() => [...document.querySelectorAll('.panel:not([hidden])')].map((panel) => {
                    const box = panel.getBoundingClientRect();
                    return {left: box.left, right: box.right, width: box.width};
                })"""
            )
            viewport_width = page.evaluate("window.innerWidth")
            card_failures = []
            for card in mobile_cards:
                left_margin = card["left"]
                right_margin = viewport_width - card["right"]
                if (
                    abs(left_margin - right_margin) > 1
                    or card["width"] < viewport_width * 0.9
                    or abs(card["width"] + left_margin + right_margin - viewport_width) > 1
                ):
                    card_failures.append(
                        {
                            "width": round(card["width"], 1),
                            "left": round(left_margin, 1),
                            "right": round(right_margin, 1),
                        }
                    )
            check(
                "mobile-cards-full-width",
                mobile_cards and not card_failures,
                {
                    "viewport": viewport_width,
                    "cards": len(mobile_cards),
                    "failures": card_failures[:3],
                    "sample": {
                        "width": round(mobile_cards[0]["width"], 1) if mobile_cards else 0,
                        "left": round(mobile_cards[0]["left"], 1) if mobile_cards else 0,
                        "right": round(viewport_width - mobile_cards[0]["right"], 1)
                        if mobile_cards
                        else 0,
                    },
                },
            )
            mobile_shot = SHOTS / "mobile-380.png"
            screenshot_top(page, mobile_shot)
            page.click('.mode[data-view="batch"]')
            page.wait_for_selector(".dropzone", timeout=5000)
            mobile_drop = element_rect(page, ".dropzone")
            mobile_hint = element_rect(page, "#batch-hint")
            check("no-overflow-380-batch", overflow_px(page) <= 1, f"{overflow_px(page)}px at 380px")
            page.click('.mode[data-view="single"]')
            page.wait_for_function("document.body.dataset.render === 'done'", timeout=10000)
            check(
                "mobile-batch-no-overlap",
                not rects_intersect(mobile_drop, mobile_hint)
                and mobile_hint["top"] >= mobile_drop["bottom"],
                {"gap": round(mobile_hint["top"] - mobile_drop["bottom"], 2)},
            )
            screenshots["mobile_380"] = str(mobile_shot.relative_to(ROOT))
            check(
                "no-overflow-380",
                mobile_overflow <= 1,
                f"{mobile_overflow}px at 380px",
            )
            check(
                "mobile-preview-visible",
                page.is_visible("#preview")
                and page.evaluate("document.querySelector('#preview').naturalWidth") > 0,
                page.evaluate("document.querySelector('#preview').naturalWidth"),
            )
            set_viewport(page, 1280, 1000)

            # -------------------------------------------------------- all symbols
            symbol_expectations = [
                ("gs1-128", "gs1_128", GTIN, "Code 128", "]C1"),
                ("qr", "qr", GTIN, "QR", "]Q3"),
                ("data-matrix", "data_matrix", GTIN, "Data Matrix", "]d2"),
            ]
            if mode == "full":
                previous = preview_src(page)
                select_symbology(page, "code128")
                wait_for_new_render(page, previous)
                for value, key, needle, format_name, identifier in symbol_expectations:
                    previous = preview_src(page)
                    select_symbology(page, value)
                    wait_for_new_render(page, previous)
                    path = SHOTS / f"preview-{key}.png"
                    capture_preview(page, path)
                    results = decode_details(path)
                    barcodes[key] = results
                    check(
                        f"{value}-decode",
                        any(
                            needle in normalized(result["text"])
                            and format_name.lower() in result["format"].lower()
                            for result in results
                        ),
                        results,
                    )
                    check(
                        f"{value}-gs1-mode",
                        any(
                            result["symbology"] == identifier
                            and result["bytes"] == GS1_RAW
                            for result in results
                        ),
                        results,
                    )
                check(
                    "qr-carries-lot",
                    any(
                        LOT.replace("-", "") in normalized(result["text"])
                        for result in barcodes.get("qr", [])
                    ),
                    barcodes.get("qr"),
                )
                previous = preview_src(page)
                select_symbology(page, "code128")
                wait_for_new_render(page, previous)

            # --------------------------------------------------------- downloads
            download_png = SHOTS / "download.png"
            try:
                with page.expect_download(timeout=15000) as information:
                    page.click("#download-png")
                download = information.value
                download.save_as(str(download_png))
                size = download_png.stat().st_size
                signature = download_png.read_bytes()[:8]
                decoded = decode_file(download_png)
                check(
                    "download-png",
                    download.suggested_filename.endswith(".png")
                    and signature == b"\x89PNG\r\n\x1a\n"
                    and size > 1000,
                    {
                        "name": download.suggested_filename,
                        "bytes": size,
                    },
                )
                check(
                    "download-png-decodes",
                    any(GTIN in text for _, text in decoded),
                    decoded,
                )
                screenshots["download_png"] = str(download_png.relative_to(ROOT))
            except Exception as error:  # playwright timeouts etc.
                check("download-png", False, repr(error))

            if mode == "full":
                for button, extension, signature_test in [
                    ("#download-svg", ".svg", lambda data: b"<svg" in data[:400]),
                    ("#download-zpl", ".zpl", lambda data: data.lstrip().startswith(b"^XA")),
                ]:
                    try:
                        with page.expect_download(timeout=15000) as information:
                            page.click(button)
                        download = information.value
                        target = SHOTS / f"download{extension}"
                        download.save_as(str(target))
                        data = target.read_bytes()
                        check(
                            f"download-{extension[1:]}",
                            download.suggested_filename.endswith(extension)
                            and signature_test(data)
                            and len(data) > 20,
                            {"name": download.suggested_filename, "bytes": len(data)},
                        )
                        if extension == ".zpl":
                            labels = lib.zpl_labels(data.decode())
                            printed = SHOTS / "download-zpl.png"
                            labels[0][0].save(printed)
                            printed_results = decode_details(printed)
                            check(
                                "download-zpl-decodes",
                                len(labels) == 1
                                and any(GTIN in result["text"] for result in printed_results),
                                printed_results,
                            )
                    except Exception as error:
                        check(f"download-{extension[1:]}", False, repr(error))

            # --------------------------------------------------------------- CSV
            if mode == "full":
                csv_path = Path(tempfile.mkstemp(suffix=".csv")[1])
                csv_path.write_text(
                    "product,gtin,lot,expiry\n"
                    "Espresso Blend,09501101530010,LOT-001,2026-12-31\n"
                    '"Decaf, Whole Bean",09501101530027,LOT-002,2027-01-31\n'
                    "Filter Roast,09501101530034,LOT-003,2027-02-28\n"
                )
                try:
                    page.click('.mode[data-view="batch"]')
                    page.set_input_files("#csv-input", str(csv_path))
                    page.wait_for_selector("#csv-meta:not([hidden])", timeout=10000)
                    page.wait_for_selector("#csv-rows tr", timeout=10000)
                    row_count = page.locator("#csv-rows tr").count()
                    check("csv-import", row_count == 3, f"{row_count} rows")
                    page.wait_for_function("document.body.dataset.render === 'done'", timeout=10000)
                    previous = preview_src(page)
                    page.locator('#csv-rows button[data-row="1"]').click()
                    wait_for_new_render(page, previous)
                    check(
                        "csv-row-preview",
                        page.locator("#csv-rows tr.is-active").count() == 1
                        and "Decaf, Whole Bean" in page.inner_text("#csv-rows tr.is-active"),
                        page.inner_text("#csv-rows tr.is-active"),
                    )
                    row_proof = SHOTS / "preview-csv-row.png"
                    capture_preview(page, row_proof)
                    row_results = decode_file(row_proof)
                    check(
                        "csv-row-barcode",
                        any("09501101530027" in text for _, text in row_results),
                        row_results,
                    )
                    page.click("#row-open")
                    page.wait_for_function(
                        "(gtin) => document.querySelector('#gtin').value === gtin && document.body.dataset.view === 'single'",
                        arg="09501101530027",
                        timeout=10000,
                    )
                    page.wait_for_function("document.body.dataset.render === 'done'", timeout=10000)
                    check(
                        "csv-row-opens-as-one-label",
                        page.input_value("#product-name") == "Decaf, Whole Bean"
                        and page.input_value("#lot") == "LOT-002"
                        and page.input_value("#expiry") == "2027-01-31"
                        and page.is_enabled("#download-png"),
                        {
                            "product": page.input_value("#product-name"),
                            "gtin": page.input_value("#gtin"),
                            "lot": page.input_value("#lot"),
                        },
                    )
                    page.click('.mode[data-view="batch"]')
                    page.click("#load-sample-csv")
                    page.wait_for_function(
                        "() => document.querySelector('#csv-file').textContent.includes('sample-products.csv')",
                        timeout=10000,
                    )
                    page.wait_for_function(
                        "document.querySelectorAll('#csv-rows tr').length === 12", timeout=10000
                    )
                    check(
                        "csv-sample-button",
                        page.inner_text("#tally-ready") == "9"
                        and page.inner_text("#tally-bad") == "2",
                        page.inner_text(".tally").replace("\n", " "),
                    )
                    page.click('.mode[data-view="single"]')
                    page.select_option("#stock-preset", "70x45")
                    page.select_option("#dpi", "300")
                except Exception as error:
                    check("csv-import", False, repr(error))
                finally:
                    csv_path.unlink(missing_ok=True)

            # ----------------------------------------------- orientation and error
            if mode == "full":
                previous = preview_src(page)
                page.fill("#product-name", PRODUCT)
                page.fill("#gtin", GTIN)
                page.fill("#lot", LOT)
                page.fill("#expiry", EXPIRY)
                wait_for_new_render(page, previous)
                page.wait_for_function(
                    "() => !document.querySelector('#toast').classList.contains('is-visible')",
                    timeout=6000,
                )
                previous = preview_src(page)
                page.click("#orient-portrait")
                page.wait_for_function(
                    "() => document.querySelector('#preview-meta').textContent.includes('45 × 70 mm')",
                    timeout=10000,
                )
                wait_for_new_render(page, previous)
                check(
                    "orientation-swap",
                    "45 × 70 mm" in page.inner_text("#preview-meta")
                    and page.get_attribute(".seg-btn.is-active", "data-orientation") == "Portrait",
                    page.inner_text("#preview-meta"),
                )
                previous = preview_src(page)
                page.click("#orient-landscape")
                page.wait_for_function(
                    "() => document.querySelector('#preview-meta').textContent.includes('70 × 45 mm')",
                    timeout=10000,
                )
                wait_for_new_render(page, previous)
                check(
                    "orientation-restores",
                    "70 × 45 mm" in page.inner_text("#preview-meta")
                    and page.get_attribute(".seg-btn.is-active", "data-orientation") == "Landscape",
                    page.inner_text("#preview-meta"),
                )

                page.fill("#gtin", "NOT-A-GTIN-\u2603\u2603\u2603")
                page.wait_for_function(
                    "() => document.body.dataset.render === 'error'",
                    timeout=15000,
                )
                error_shot = SHOTS / "error-state.png"
                screenshot_top(page, error_shot)
                check(
                    "error-state",
                    page.is_visible("#error-state")
                    and page.get_attribute("#diagnostics", "data-state") == "error",
                    page.inner_text("#error-copy")[:200].replace("\n", " / "),
                )
                screenshots["error_state"] = str(error_shot.relative_to(ROOT))

                page.fill("#gtin", GTIN)
                page.wait_for_function(
                    "() => document.body.dataset.render === 'done'",
                    timeout=15000,
                )

                page.focus("#gtin")
                outline = page.evaluate(
                    "() => { const style = getComputedStyle(document.querySelector('#gtin')); return [style.outlineStyle, style.outlineWidth, style.outlineColor]; }"
                )
                check(
                    "focus-ring",
                    outline[0] != "none" and float(outline[1].replace("px", "") or 0) >= 2,
                    outline,
                )

            # ------------------------------------------------------------- finish
            desktop_overflow = overflow_px(page)
            check(
                "no-overflow-final",
                desktop_overflow <= 1,
                f"{desktop_overflow}px at {page.viewport_size['width']}px",
            )
            check(
                "no-console-errors",
                not console_errors,
                console_errors[:8],
            )

            context.close()
            browser.close()
    finally:
        if server is not None:
            server.shutdown()
            server.server_close()

    passed_count = sum(1 for item in checks if item["pass"])
    passed = passed_count == len(checks) and bool(checks)
    headline = f"{passed_count}/{len(checks)} checks"
    if mode == "sample":
        headline += " · sample: Code 128, GS1, PNG, screenshots"
    else:
        headline += " · full: 4 symbologies, CSV, SVG/ZPL, error state"
    if not passed:
        failed = [item["name"] for item in checks if not item["pass"]]
        headline += f" · FAILED {', '.join(failed[:5])}"

    lib.emit(
        "J8",
        headline,
        passed,
        {
            "mode": mode,
            "checks": checks,
            "barcodes": barcodes,
            "screenshots": screenshots,
            "console_errors": console_errors[:10],
        },
    )


def main():
    parser = argparse.ArgumentParser(description="J8 M1 designer browser judge")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--sample", action="store_true", help="core path only")
    mode.add_argument("--full", action="store_true", help="all symbologies, CSV, exports, errors")
    args = parser.parse_args()
    try:
        run(args)
    except Exception as error:  # keep the one-line contract even on a crash
        lib.emit(
            "J8",
            f"judge crashed: {error}",
            False,
            {
                "mode": "sample" if args.sample else "full",
                "traceback": traceback.format_exc()[-6000:],
            },
        )


if __name__ == "__main__":
    main()
