# Bench

`bench/scoreboard [--sample|--full]` runs every judge and writes `docs/SCOREBOARD.md` plus a
history row in `docs/scoreboard/history.jsonl`. Unknown arguments are an error. `--sample` runs a
fast subset of each judge; `--full` (the default) runs the whole corpus.

| Judge | Directory | Oracle | Modes |
|---|---|---|---|
| J1 | `judges/symbology` | ZXing-C++ + zbar decode; zint reference encoder | sample: 2 payloads/symbology; full: 5 |
| J2 | `judges/gs1` | official GS1 Barcode Syntax Engine; corpus generated from the official syntax dictionary | sample: 300 cases; full: all |
| J3 | `judges/labeldoc` | layout geometry + ZXing-C++ on renders | sample: demo; full: fixtures |
| J4 | `judges/zpl` | cached Labelary renders of the ZPL corpus | sample: 10 templates; full: all |
| J5 | `judges/verify` | **none** — advisory only, unjudged | n/a |
| J6 | `judges/trace` | GS1 EPCIS 2.0 JSON schemas | fast |
| J7 | `judges/end2end` | decoders + schemas, whole pipeline | fast |
| J8 | `judges/designer` | headless Chrome + ZXing on the designer's single-label view, the site's copy and layout | sample/full |
| J9 | `judges/batch` | headless Chrome loads `products.xlsx`; poppler, a ZPL reader written from Zebra's guide and ZXing read the files back | sample: PDF with a key; full: free and Pro, keys, 13 formats, 5,000 rows |

J9 signs its own keys with the public test seed (32 bytes of `0x07`). Only the build from
`tools/build-designer.sh --test-key` accepts them, and the judge fails if the shipped build does. Two
options are for use by hand: `--labelary` also reads labels back from labelary.com's drawings, and
`--base https://batchmark.dev/designer/` runs the checks that need no key against the live site.

Every judge prints one JSON line: `{"judge", "headline", "pass", "details"}`. `pass: null` means
unjudged (J5). A judge may report a target it has not met; that is recorded, not hidden.

## Tools (not committed)

`bench/tools/` and `bench/bin/zbarraw` are gitignored and rebuilt by hand on this machine:

- x86-64 RPMs extracted into `bench/tools/root`: zint 2.15.0, zbar 0.23.95, libdmtx 0.7.8,
  GraphicsMagick (zbar runtime). No root was used.
- `bench/bin/zbarraw` is built from `bench/bin/zbarraw.c` with the extracted zbar headers
  (raw Y800 decode, because GraphicsMagick's PNG delegate is absent).
- `bench/tools/gs1-syntax-engine` built from source; `bench/bin/gs1check` is a small wrapper that
  calls the reference engine with unknown AIs rejected.
- Python (user site): `zxing-cpp`, `jsonschema`, Pillow, requests, `playwright`, `cryptography`.
- Google Chrome and poppler (`pdfinfo`, `pdftoppm`) from the system, and `wasm-bindgen` 0.2.130.

## Corpus

`corpus/fetch.sh` rebuilds `corpus/`: 500 deterministic ZPL templates, their Labelary renders
(free for any use, personal or commercial; 3 req/s, 5,000 req/day), the GS1 EPCIS schemas and the
GS1 syntax dictionary. `corpus/` contents are gitignored; the scripts and README are committed.

## Rules

- Report numbers only from a scoreboard run of the code on `main`.
- Never weaken a judge to make a row green.
- J5 (verification) has no independent reference: advisory output only, never a gate and never a
  paid claim.
