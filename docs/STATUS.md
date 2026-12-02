# Status

**Updated:** 2026-12-02 (checkpoint 3 complete)
**Milestone:** M1 — spine built, walking skeleton scored end to end; wave 1 not started
**Repo:** `~/switchboard/streams/sy0izg/repos/batchmark` (public target: `Huckcity/batchmark`)

## What works

- **Workspace:** `crates/{contracts,symbology,gs1,labeldoc,zpl,verify,trace,cli}`; contracts
  `SCHEMA_VERSION = 2` (added raster bar height/shape rect and EPCIS event-time offset fields).
  `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
  all clean.
- **CLI** (`target/release/batchmark`): `render`, `layout`, `encode`, `zpl-emit`, `zpl-render`,
  `gs1-check`, `trace`, `verify`, `version`.
- **Walking skeleton:** `examples/demo-label.json` → layout → PNG (barcode decodes `LOT123` with
  ZXing-C++ and zbar) → ZPL emit → our interpreter (decodes) → GS1 check → EPCIS 2.0 JSON
  (official schema valid) → advisory verification.
- **Judges**, all local and scripted under `bench/judges/`:
  - J1 symbology: ZXing-C++ 2.2.1 + zbar 0.23.95 decoders, zint 2.15.0 reference encoder.
  - J2 GS1: official GS1 Barcode Syntax Engine built from source (`bench/tools/`) as reference.
  - J3 labeldoc: layout geometry + decoders on output.
  - J4 ZPL: cached Labelary renders of a 40-template corpus (`corpus/`), decode + pixel agreement.
  - J5 verification: **UNJUDGED**, advisory only.
  - J6 trace: GS1 EPCIS 2.0 JSON schemas + `jsonschema`.
  - J7 end to end.
- **Corpus:** `corpus/fetch.sh` rebuilds 40 ZPL templates, 40 Labelary goldens (terms:
  commercial use allowed, 3 rps / 5,000 req/day), EPCIS schemas and the GS1 syntax dictionary.
  `corpus/` and `bench/tools/` are gitignored.
- **Scoreboard:** `bench/scoreboard` runs every judge and writes `docs/SCOREBOARD.md` plus
  `docs/scoreboard/history.jsonl`.
- **CI:** `.github/workflows/ci.yml` (fmt, clippy `-D warnings`, tests on Linux/macOS/Windows).

Toolchain note: no root was used. Judge tools were extracted from x86_64 RPMs into
`bench/tools/root` (zint, zbar, libdmtx, GraphicsMagick), zbar is driven through
`bench/bin/zbarraw` (raw Y800 API) because GraphicsMagick's PNG delegate is absent, and the GS1
engine is built from source. Python: `zxing-cpp`, `jsonschema`, Pillow, requests (user site).

## Numbers — scoreboard run `2026-12-02T18:48:03Z`

| Judge | Result | Status |
|---|---|---|
| J1 symbology | in-spec 5/5; degraded decode 100% ours vs 100% zint | PASS |
| J2 GS1 | expected 20/20; reference agreement 20/20; false accepts 0 | PASS |
| J3 labeldoc | 203 dpi ok; 300 dpi ok (geometry within page, decode) | PASS |
| J4 ZPL | decode agreement 35/40; mean pixel 96.3%; 5 templates use `^BQ` (unsupported) | **FAIL — M2 target** |
| J5 verification | advisory only | UNJUDGED |
| J6 EPCIS | official schema valid; 1 event | PASS |
| J7 end to end | render, ZPL round trip, GS1, EPCIS, advisory verify all ok | PASS |

These are the only numbers allowed in README/product copy until a later full run replaces them.
J4 is red on purpose: that is wave-2 work, not spine work.

## Next three actions

1. Wave 1 (after go-ahead): W1 breadth to 29 symbologies under J1's split target (in-spec 100%,
   degraded parity with zint); W2 full GS1 AI table from the syntax dictionary; W3 labeldoc depth
   (tables, repeats, images, rotation, PDF/SVG).
2. Orchestrator: merge each worktree, rerun `bench/scoreboard` on main, keep only no-regression
   merges; then wave 2 (W4 ZPL, W8 API/billing).
3. M1 release: free browser designer (W7), CLI binaries, product page, Ed25519 licence keys,
   Stripe sandbox proof.

## Open merges

None. No worktrees exist yet.

## Resume instructions

Read `docs/CHARTER.md` and this file. `cargo check && cargo test --workspace`, then
`./corpus/fetch.sh` if `corpus/` is missing, then `./bench/scoreboard`. Continue at
"Next three actions". Do not re-plan the pick. Do not start workstreams before the go-ahead.

## Adam owes (batched — not planned around)

- Domain purchase: `batchmark.dev` (RDAP 404 on 2026-12-02; name provisional).
- Live Stripe objects and prices for Pro £229 / Team £1,490 / Site £2,900 (sandbox first).
- Code-signing certificates for Windows and macOS Tauri builds.
- **ISO/IEC standards documents** (paid; listed for Adam — the plan does not depend on buying
  them; implementation uses public algorithms and our own tests).
- **Legal review** of the product name/trademark and symbology patent status (needs a person;
  batched here, not a build dependency before M1 marketing).
