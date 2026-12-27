# Status

**Updated:** 2026-12-27
**Live:** [batchmark.dev](https://batchmark.dev), the designer at `/designer/`, the licence service at
`licence.batchmark.dev`. Pro is on sale at £229 a year. Repo `Huckcity/batchmark` is public.

## What a customer can do

- **Free, in the browser:** make single labels (GS1-128, Code 128, QR, Data Matrix) as PNG, SVG or ZPL.
  Load an Excel, LibreOffice or CSV product list, have the columns matched, see every row checked and
  previewed, read what is wrong with each bad row, and download the first three labels as a PDF or ZPL
  file.
- **With a Pro key pasted into the designer:** every row in one PDF (one label on each page at the exact
  label size) or one ZPL file, with copies taken from the spreadsheet, in all 13 barcode formats. The key
  is checked in the page by the `licence` crate and remembered in that browser. After paying, the customer
  sees the key, gets it by email and pastes it into the designer.
- **On the command line:** single labels, GS1 checks and EPCIS events for free; `batchmark batch` writes a
  PNG for each CSV row with the same Pro key.

Rows that fail a check are never printed. The download buttons stay off until the customer fixes the file
or ticks the box to leave those rows out.

## Where things are

| Part | Path |
|---|---|
| Engines | `crates/{symbology,gs1,labeldoc,zpl,verify,trace}` |
| Print runs (PDF and ZPL files, free limits) | `crates/batch` |
| Licence keys | `crates/licence`; service in `services/licence` |
| Designer page | `apps/designer/web` (`batch.js` spreadsheet view, `rows.js` row checks, `label.js` layout) |
| Designer wasm | `apps/designer/wasm` (engine) and `apps/designer/sheet` (workbook reader, loaded when a workbook is opened) |
| Site | `site/`; read `site/identity.md` before changing words or looks |

## Numbers

The current run is in `docs/SCOREBOARD.md`. Only those numbers may be quoted. J5 (print verification) is
unjudged and never appears in a claim.

## What is not tested

- No judge prints on a physical printer. PDF and ZPL files are read back from drawings of them.
- `--labelary` in J9 sends three labels to labelary.com and is run by hand.
- The Zebra Setup Utilities steps on the site come from Zebra's own guide and have not been followed on a
  Zebra printer here.

## Licence service

The licence service at `licence.batchmark.dev` runs the code on `main`. The claim page and email
link to the designer with the key already in it, keys are issued only for the payment links and
prices named in `PAYMENT_LINKS` and `PRICE_IDS`, and each key expires 14 days after the end of its
paid Stripe subscription year. On yearly renewal (`invoice.paid`), the service mints and emails a
fresh key automatically. The homepage answer "What happens after I buy Pro?" can now mention the
button.

## Limits

- The designer sets the layout: name, barcode number, lot, date, barcode. No logo, ingredients or
  allergens.
- 5,000 rows for each file, 10,000 copies for each row, 5,000 pages for each PDF. A 5,000-row ZPL file is
  about 100 MB and takes about half a minute to make.
- The released program is `v0.1.0`. The GS1 character fix, the label font and the licence messages on
  `main` are not in it until the next release (issue #2).
- 13 of 29 planned symbologies. Team and Site are not built and not on sale.

## Deploy

```sh
tools/build-designer.sh && tools/sync-designer.sh
(cd site && npx wrangler@4.45.0 deploy)                                          # batchmark-site
(cd services/licence && npx wrangler@4.45.0 deploy --config wrangler.live.jsonc) # batchmark-licence
python3 bench/judges/batch/run.py --base https://batchmark.dev/designer/         # the free page, live
```

`npx wrangler@4.45.0 rollback` in the same folder goes back to the version before.

## Resume

`cargo test --workspace`, `bench/setup.sh` if tools are missing, `./bench/scoreboard --full`. Then this
file, `docs/CHARTER.md` for the wider plan and the open issues.
