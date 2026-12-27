# Batchmark

**Print a checked GS1 barcode label for every row of a product spreadsheet, from a web page or the command line.**

Open the [designer](https://batchmark.dev/designer/#spreadsheet), choose an Excel or CSV product list,
and Batchmark matches the columns, checks every barcode number, lot and date, and says in plain words
which rows are wrong. The rest come out as one PDF with a label on each page, or one ZPL file for a
Zebra printer. Everything runs in the browser and nothing is uploaded.

**Live:** [batchmark.dev](https://batchmark.dev) · [designer](https://batchmark.dev/designer/) ·
[Pro £229/yr](https://buy.stripe.com/28E7sMdW46Jrdkd5PT9fW0X) ·
[v0.1.0 releases](https://github.com/Huckcity/batchmark/releases/tag/v0.1.0) ·
[terms](https://batchmark.dev/terms.html) · [privacy](https://batchmark.dev/privacy.html) ·
[refunds](https://batchmark.dev/refunds.html)

## Free and Pro

| | Free | Pro, £229 a year |
|---|---|---|
| Check a whole spreadsheet in the browser | yes | yes |
| Print it as one PDF or ZPL file | first three labels | every row, with the copies the spreadsheet asks for |
| Barcodes in the browser | GS1-128, Code 128, QR, Data Matrix | all 13 |
| Single labels as PNG, SVG or ZPL | yes | yes |
| `batchmark batch` on the command line | no | yes |

A Pro key is pasted into the designer once and checked there against the public key in
`crates/licence`. The same key works on the command line.

## What it does

- **Barcodes:** Code 128, GS1-128, Code 39, Code 93, ITF, ITF-14, EAN-13, EAN-8, UPC-A, UPC-E,
  Codabar, QR, Data Matrix (13 of 29 planned; the rest return a clear "unsupported").
- **GS1:** application identifiers from the official GS1 Syntax Dictionary, with check digits,
  calendar-accurate dates, time/yes-no/non-zero/hyphen rules. 469 AIs scored.
- **Spreadsheets:** Excel, LibreOffice and CSV files read in the browser, columns matched by name,
  rows with problems named and left out, one PDF or ZPL file for the lot.
- **Labels:** label document model with text, barcodes, shapes, tables, repeats, images and rotation;
  PNG, SVG and PDF at the exact size of the label.
- **Printing:** ZPL II written as the exact dots of the label, and read back, including `^BQ` QR and `^GF` graphics; a published
  command-compatibility table.
- **Traceability:** SSCC/SGTIN allocation and EPCIS 2.0 object, aggregation, transaction,
  transformation and association events.

## Command line

Download the program for your platform from the releases page:

```bash
batchmark version
batchmark render --doc label.json --out label.png
batchmark zpl-emit --doc label.json --out label.zpl
batchmark gs1-check --data '(01)09501101530003(10)LOT123'
batchmark trace --batch batch.json --out epcis.json --count 10
batchmark batch --doc label.json --csv rows.csv --outdir out/ --licence key.txt   # Pro; a PNG for each row
```

## Judged numbers

From `bench/scoreboard --full`; the current run is in [docs/SCOREBOARD.md](docs/SCOREBOARD.md).

| Judge | Result | Status |
|---|---|---|
| J1 symbology | in-spec 65/65; degraded decode 100% ours vs 100% zint; worst parity 0.0pp | PASS |
| J2 GS1 | 469/469 AIs; 861/861 valid accepted; 1,971/1,971 invalid rejected; 0 false accepts | PASS |
| J3 label document | demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 | PASS |
| J4 ZPL reader | 500/500 decode agreement; 98.2% mean pixel vs Labelary | PASS |
| J5 print verification | **unjudged — advisory output only, never a certification** | UNJUDGED |
| J6 EPCIS | 47/47 official examples; 5/5 generated event kinds | PASS |
| J7 end to end | render → ZPL → GS1 → EPCIS → advisory verify | PASS |
| J8 designer, one label | 61/61 checks | PASS |
| J9 designer, a whole spreadsheet | 53/53 checks; 57 labels from a 26-row workbook read back from the PDF and the ZPL file; 13 formats | PASS |

Reproduce:

```bash
./bench/setup.sh          # builds the CLI + every judge tool, no root; fetches the corpus
./bench/scoreboard --full # writes docs/SCOREBOARD.md with the history
```

## Limitations (honest)

- 13 of 29 symbologies are implemented; the rest fail with `Unsupported`.
- Print verification is **advisory**: there is no independent reference or certification; do not use it
  as a compliance grade.
- The judges read finished files on a computer. No judge prints on a physical printer.
- The browser designer sets the label layout itself: name, barcode number, lot, date and barcode. It has
  no place for a logo or ingredients.
- ZPL support covers a verified subset of ZPL II commands. See `crates/zpl/COMPATIBILITY.md`.
- No GxP, 21 CFR Part 11, UDI or EU-FMD compliance claims, and no such packs are sold.
- Team £1,490/yr and Site £2,900/yr are not on sale yet; the hosted tiers and the migration tool are not in this release.

## Building the designer

```bash
tools/build-designer.sh             # the two wasm modules in apps/designer/web/pkg
tools/build-designer.sh --test-key  # a build for the judges that accepts keys signed with the public test seed
node --test apps/designer/test/*.test.mjs
tools/sync-designer.sh              # copies the designer into site/ for a deploy
tools/site-images.py                # redraws the pictures on the site from the designer
tools/licences.py                   # rewrites the list of open source licences
```

## Licence

Engine: FSL-1.1-MIT (converts to MIT after two years). See `LICENSE` and `NOTICE.md` for the
third-party tables and test tools.

Batchmark is built by ALGD LTD, company number NI744090, Omagh, Northern Ireland.
