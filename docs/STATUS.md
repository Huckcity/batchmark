# Status

**Updated:** 2026-12-02 (checkpoint 4 — wave 1 merged)
**Milestone:** M1 in progress — spine done, W1/W2/W3 merged; designer, API and release not started
**Repo:** `~/switchboard/streams/sy0izg/repos/batchmark` (public target: `Huckcity/batchmark`)

## What works

- **Workspace:** 8 crates, contracts frozen at `SCHEMA_VERSION 2`; fmt, clippy `-D warnings` and
  tests clean across the workspace (16 test binaries).
- **Symbologies (13):** Code 128, GS1-128, Code 39, Code 93, ITF, ITF-14, EAN-13, EAN-8, UPC-A,
  UPC-E, Codabar, QR (byte mode, v1–10, ECC L/M/Q/H), Data Matrix ECC200 (ASCII, single-block).
  MSI is implemented and verified against zint but excluded from `SUPPORTED` because no
  independent decoder exists for J1.
- **GS1:** AI table generated from the official syntax dictionary (541 AIs, 469 scored), full
  component/linter validation for check digit, dates (calendar-accurate), yes/no, hh/mi/ss/hhmi,
  nonzero/no-zero-prefix/zero, hyphen; 72 AIs excluded pending linters (ISO lists, IBAN, coupon,
  percent-encoding, GCP-position checks).
- **Labeldoc:** groups, text, barcodes, shapes, tables, repeats, embedded/file PNG images,
  rotation (90/180/270), raster/PNG and SVG export.
- **ZPL:** supported subset (`^XA ^XZ ^PW ^LL ^FO ^BY ^BC ^B3 ^BE ^FD ^FS ^A0 ^GB ^PQ`);
  `^BQ` and other commands are diagnostics.
- **Traceability:** SSCC/SGTIN allocation, aggregation, EPCIS 2.0 ObjectEvent JSON.
- **Judges:** J1 65/65 in-spec with degraded parity vs zint; J2 2,212 cases over 469 AIs against
  the reference engine; J3 fixtures with tables/repeats/images/rotations; J4 500 cached Labelary
  renders; J6 official EPCIS schemas; J7 end to end. J5 remains unjudged by design.
- **Scoreboard:** `bench/scoreboard --sample|--full`; unknown args error; details pruned; history in
  `docs/scoreboard/history.jsonl`.
- **Corpus:** `corpus/fetch.sh` rebuilds 500 ZPL templates + 500 Labelary renders, EPCIS schemas,
  GS1 dictionary. `tools/gen_aitable.py` regenerates the AI table.

## Numbers — scoreboard run `2026-12-02T19:24:40Z` (full)

| Judge | Result | Status |
|---|---|---|
| J1 symbology | in-spec 65/65; degraded 100% ours vs 100% zint; worst delta 0.0pp | PASS |
| J2 GS1 | AIs 469/469; valid 493/493; invalid 1,719/1,719; 0 false accepts; agreement 2,212/2,212 | PASS |
| J3 labeldoc | demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 | PASS |
| J4 ZPL | decode agreement 450/500; mean pixel 96.4%; 50 templates use `^BQ` | **FAIL — wave 2** |
| J5 verification | advisory only | UNJUDGED |
| J6 EPCIS | schema valid; 1 event | PASS |
| J7 end to end | all five steps ok | PASS |

Only these numbers may be quoted until a later full run replaces them.

## Next three actions (wave 2)

1. W4: ZPL depth — `^BQ`/QR, fonts, images, `^GF`, full 500-template agreement to ≥98%, then the
   M2 target.
2. W8: hosted API, accounts, Ed25519 licence keys and the Pro tier in the Stripe sandbox.
3. W7: browser/WASM designer and the free tier for the M1 release; then tag M1.

## Open merges / worktrees

None. Wave-1 worktrees (`wt-w1`, `wt-w2`, `wt-w3`) are merged and can be removed.

## Resume instructions

Read `docs/CHARTER.md` and this file. `cargo check && cargo test --workspace`, then
`./corpus/fetch.sh` if `corpus/` is missing, then `./bench/scoreboard --full`. Continue at
"Next three actions". Do not re-plan the pick.

## Adam owes (batched — not planned around)

- Domain purchase: `batchmark.dev` (RDAP 404 on 2026-12-02; name provisional).
- Live Stripe objects and prices for Pro £229 / Team £1,490 / Site £2,900 (sandbox first).
- Code-signing certificates for Windows and macOS Tauri builds.
- ISO/IEC standards documents (paid; listed, not a build dependency).
- Legal review of the product name/trademark and symbology patent status (needs a person).

## Wave-1 corrections applied

- Judges grew: J1 5→65 cases (13 symbologies), J2 20→2,212 cases (469 AIs), J4 40→500 templates.
- `bench/scoreboard` has `--sample`/`--full`; unknown arguments are an error.
- `NOTICE.md` records the Code 128 table provenance (python-barcode, MIT) and every tool used.
- Sub-agents worked after the task-role switch; W1/W2/W3 ran in parallel worktrees.
