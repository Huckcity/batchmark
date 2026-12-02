# Batchmark

**GS1 barcode label software for browsers, CSV batches, and Linux/macOS/Windows command-line printing with direct ZPL II output.**

Batchmark designs, validates, renders and prints product labels. It runs in the browser (WebAssembly),
on Linux/macOS/Windows as a CLI, and emits ZPL II for Zebra-compatible thermal printers. Every engine
is tested against independent open-source decoders and reference tools.

**Live:** [batchmark.dev](https://batchmark.dev) · [designer](https://batchmark.dev/designer/) ·
[Pro £229/yr](https://buy.stripe.com/28E7sMdW46Jrdkd5PT9fW0X) ·
[v0.1.0 releases](https://github.com/Huckcity/batchmark/releases/tag/v0.1.0) ·
[terms](https://batchmark.dev/terms.html) · [privacy](https://batchmark.dev/privacy.html) ·
[refunds](https://batchmark.dev/refunds.html)

## What it does

- **Barcodes:** Code 128, GS1-128, Code 39, Code 93, ITF, ITF-14, EAN-13, EAN-8, UPC-A, UPC-E,
  Codabar, QR, Data Matrix (13 of 29 planned; the rest return a clear "unsupported").
- **GS1:** application identifiers from the official GS1 Syntax Dictionary, with check digits,
  calendar-accurate dates, time/yes-no/non-zero/hyphen rules. 469 AIs scored.
- **Labels:** label document model with text, barcodes, shapes, tables, repeats, images and rotation;
  PNG/PDF-ready raster and SVG.
- **Printing:** ZPL II emit and interpret, including `^BQ` QR and `^GF` graphics; a published
  command-compatibility table.
- **Traceability:** SSCC/SGTIN allocation and EPCIS 2.0 object, aggregation, transaction,
  transformation and association events.

## Install

Download the binary for your platform from the releases page:

```bash
batchmark version
batchmark render --doc label.json --out label.png
batchmark zpl-emit --doc label.json --out label.zpl
batchmark gs1-check --data '(01)09501101530003(10)LOT123'
batchmark trace --batch batch.json --out epcis.json --count 10
```

Free tier: single-label render/encode, GS1 check, ZPL emit, browser designer.
Pro (£229/yr): batch printing from CSV with a signed offline licence key
(`batchmark batch --doc label.json --csv rows.csv --outdir out/ --licence key.txt`).

## Judged numbers

From `bench/scoreboard --full` on the release commit (all rows except the explicitly unjudged one):

| Judge | Result | Status |
|---|---|---|
| J1 symbology | in-spec 65/65; degraded decode 100% ours vs 100% zint; worst parity 0.0pp | PASS |
| J2 GS1 | 469/469 AIs; 493/493 valid accepted; 1,719/1,719 invalid rejected; 0 false accepts | PASS |
| J3 label document | demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 | PASS |
| J4 ZPL | 500/500 decode agreement; 98.2% mean pixel vs Labelary | PASS |
| J5 print verification | **unjudged — advisory output only, never a certification** | UNJUDGED |
| J6 EPCIS | 47/47 official examples; 5/5 generated event kinds | PASS |
| J7 end to end | render → ZPL → GS1 → EPCIS → advisory verify | PASS |
| J8 browser designer | 56/56 checks incl. GS1-128 default, live buy link, copy-lint, samples, 380px, decode, CSV, downloads | PASS |

Reproduce:

```bash
./bench/setup.sh          # builds the CLI + every judge tool, no root; fetches the corpus
./bench/scoreboard --full # writes docs/SCOREBOARD.md with the history
```

## Limitations (honest)

- 13 of 29 symbologies are implemented; the rest fail with `Unsupported`.
- Print verification is **advisory**: there is no independent reference or certification; do not use it
  as a compliance grade.
- ZPL support covers a verified subset of ZPL II commands. See `crates/zpl/COMPATIBILITY.md`.
- No GxP, 21 CFR Part 11, UDI or EU-FMD compliance claims, and no such packs are sold.
- Team £1,490/yr and Site £2,900/yr are not on sale yet; the hosted tiers and the migration tool are not in this release.

## Licence

Engine: FSL-1.1-MIT (converts to MIT after two years). See `LICENSE` and `NOTICE.md` for the
third-party tables and test tools.

Batchmark is built by ALGD LTD, company number NI744090, Omagh, Northern Ireland.
