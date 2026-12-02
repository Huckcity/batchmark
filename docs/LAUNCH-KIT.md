# Batchmark — Launch & Distribution Kit (Drafts)

**Status:** Approved by Adam on 2026-12-02. Completed: GitHub topics/description and GSC sitemap resubmission (`8` URLs downloaded, `0` errors). Blocked items below need either a 24h cooldown (HN) or direct posting by Adam.  
**Live links:** `https://batchmark.dev` · `https://batchmark.dev/designer/` · `https://github.com/Huckcity/batchmark`

---

## 1. Show HN

**Title:**
`Show HN: Batchmark – GS1 barcode label designer and ZPL II engine in Rust/WASM`

**Body:**
```text
Hi HN,

I built Batchmark (https://batchmark.dev), a GS1 barcode label designer and ZPL II thermal printing engine written in Rust, compiled to WebAssembly for the browser and shipped as Linux/macOS/Windows CLI binaries (FSL-1.1-MIT).

Most thermal label software (BarTender, NiceLabel, CODESOFT) assumes a Windows print workstation. If you run a small food producer, manufacturer, or 3PL warehouse and need GS1-128, GS1 QR, or GS1 Data Matrix labels with valid GTIN-14 check digits, lot codes, and best-before dates, you usually end up fighting Windows printer drivers or paying for enterprise seats.

What works today:
- Free browser designer (https://batchmark.dev/designer/): runs locally in WebAssembly with no account or upload. Supports GS1-128, Code 128, GS1 QR, and GS1 Data Matrix, previews CSV rows in memory, and exports PNG, SVG, and ZPL II. Includes one-click sample labels and a sample CSV batch.
- GS1 validation across all 469 official application identifiers (2,212/2,212 cases matching the GS1 Barcode Syntax Engine, 0 false accepts on 1,719 invalid strings).
- 13 barcode formats tested for encode/decode parity against ZXing-C++, zbar, libdmtx, and zint (65/65 standard symbols decoded, 100% degraded decode parity).
- Direct ZPL II output tested on 500 label templates (500/500 decoded, 98.2% mean pixel match, including ^BQ QR and ^GF graphics).
- EPCIS 2.0 event generation validated against all 47 official example documents across all 5 event kinds.

Limits we state upfront:
- Symbol quality verification is advisory only (no calibrated hardware test card reference, not a certification).
- Out of scope for regulated pharma/medical environments (no GxP, 21 CFR Part 11, UDI, or EU-FMD validation).
- Single-label CLI and the browser designer are free; Pro (£229/yr) unlocks command-line CSV batch printing with an offline Ed25519 licence key for up to 5 printers.

Source and reproducible benchmark suite: https://github.com/Huckcity/batchmark

Happy to answer questions on the GS1 parser, FNC1 handling, or ZPL II rendering.
```

---

## 2. Trade & Operations Communities (r/supplychain, r/manufacturing, r/smallbusiness)

**Angle:** Helpful tool share focused on stopping retail goods-in chargebacks from malformed GS1-128 barcodes and Windows-only ZPL tooling.

**Title:**
`Built a free browser GS1-128 / ZPL II label designer that checks all 469 GS1 AIs locally`

**Body:**
```text
Sharing a tool I built for small food producers, manufacturers, and warehouses printing GS1 case and product labels on Zebra / ZPL II thermal printers: https://batchmark.dev/designer/

Why I made it: a lot of retail chargebacks come from plain Code 128 barcodes missing the GS1 FNC1 separator, mistyped GTIN-14 check digits from spreadsheets, or ZPL files that only work on one Windows machine.

The browser designer is free, needs no signup, and keeps your GTINs and CSV files inside your browser tab:
- Validates (01) GTIN-14, (10) lot/batch, (17) expiry date, and all other official GS1 application identifiers before export
- Warns if you switch to plain Code 128 while GS1 fields are present
- Previews CSV rows and exports PNG, SVG, or ready-to-print ZPL II at 203 dpi or 300 dpi

If you print large CSV batches from the command line, there is a paid Pro licence (£229/yr, offline key), and the free browser designer + single-label CLI are open to use without an account.

Note on scope: it is for commercial retail/food/logistics labels (not certified for pharma/medical UDI or GxP). Feedback from anyone running Zebra printers on Linux/Mac/Windows is welcome.
```

---

## 3. Search & Directory Status

1. **Google Search Console (`sc-domain:batchmark.dev`):** Done — `https://batchmark.dev/sitemap.xml` submitted and downloaded on `2026-12-02T22:35:44Z` (`8` web URLs, `0` errors, `0` warnings).
2. **GitHub repo (`Huckcity/batchmark`):** Done — description updated and topics added (`gs1`, `barcode`, `zpl`, `zebra`, `epcis`, `rust`, `webassembly`, `label-printing`).
3. **Show HN (`huckcity`):** Rate-limited (`"You're posting too fast. Please slow down. Thanks."`) ~11 hours after the Fieldbench Show HN. Retry ~24 hours after Fieldbench with the 78-character title above.
4. **Reddit (`r/supplychain` / `r/manufacturing` / `r/smallbusiness`):** Chrome extension blocks `reddit.com` under safety restrictions; post directly or allow Reddit in the extension.
5. **AlternativeTo / SaaSHub:** AlternativeTo timed out during automated submission (anti-bot protected); SaaSHub is signed out. Submit directly when convenient pointing to `https://batchmark.dev/vs-bartender`.
