# Status

**Updated:** 2026-12-02 (checkpoint 2 complete)
**Milestone:** M1 — spine not built yet
**Repo:** `~/switchboard/streams/sy0izg/repos/batchmark` (public target: `Huckcity/batchmark`)

## What works

- `docs/PICK.md` — demand (paid 1,810/mo, free 7,650/mo; Adam accepted the below-bar count
  2026-12-02), sourced incumbent prices, free incumbents, judges with availability evidence,
  duplicate check, labels-only scope.
- `docs/CHARTER.md` — product, buyers, prices, component/owner/judge table, milestone gates,
  workstream rules, quality bar, risks.
- `crates/contracts` — frozen IR and component traits; `cargo check -p batchmark-contracts`
  passes. `SCHEMA_VERSION = 1`.
- Workspace `Cargo.toml`, `.gitignore` (targets, corpus, bench tools).

## Numbers

No judged numbers yet. `bench/scoreboard` does not exist; `docs/SCOREBOARD.md` will be generated in
the spine. Do not quote any performance or accuracy number in README, product page or chat until a
scoreboard run produces it.

## Next three actions (spine, checkpoint 3)

1. Add crate skeletons (`crates/symbology`, `gs1`, `labeldoc`, `zpl`, `verify`, `trace`, `migrate`,
   `crates/cli`) wired to `batchmark-contracts`; CI with fmt/clippy/test on three OSes.
2. Install and script every judge (zbar, zint, ZXing-C++, libdmtx, GS1 syntax engine, EPCIS
   validator) and write `corpus/fetch.sh` for the GS1 cases, ZPL fixtures, Labelary goldens and
   barcode images; record each judge command in `bench/judges/`.
3. Build `bench/scoreboard` (one row per component + end-to-end, history kept) and score one real
   label through the walking skeleton.

## Open merges

None.

## Resume instructions

Read `docs/CHARTER.md` and this file, then `cargo check` and continue from "Next three actions".
Do not re-plan the pick. Do not start workstreams before the walking skeleton scores end to end.

## Adam owes (batched, not blocking the spine)

- Domain purchase: `batchmark.dev` (RDAP 404 on 2026-12-02; name provisional).
- Live Stripe objects and prices for Pro £229 / Team £1,490 / Site £2,900 (sandbox first).
- Code-signing certificates for Windows and macOS Tauri builds.
- ISO/IEC standards documents for the team (paid; not redistributable).
- Legal review of the name/trademark and of symbology patent status before M1 marketing.
