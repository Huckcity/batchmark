# Workstreams

Updated 2026-12-02 (checkpoint 3). The spine is done: contracts are frozen at `SCHEMA_VERSION 2`,
the walking skeleton is scored end to end, and every judge rig is scripted. Workstreams are
**ready but not started** pending the checkpoint-3 go-ahead.

## Ownership

| Stream | Owns | Current work | Status | Last judged number |
|---|---|---|---|---|
| **Spine** (orchestrator) | `bench/`, `corpus/`, `.github/`, `crates/cli`, workspace, CI, scoreboard | Done: workspace, judges, corpus, scoreboard, walking skeleton, CI | **done** | J7 all steps pass; scoreboard 2026-12-02T18:48:03Z |
| **W1** Symbology | `crates/symbology`, `bench/judges/symbology/` | 2 of 29 symbologies (Code 128, EAN-13). Next: 27 more, in-spec 100% / degraded parity | ready | J1 in-spec 5/5; degraded 100% vs zint 100% |
| **W2** GS1 | `crates/gs1`, `bench/judges/gs1/` | 26 AIs incl. 91–99; check digits, dates, Digital Link. Next: full dictionary | ready | J2 20/20; agreement 20/20; 0 false accepts |
| **W3** Labeldoc | `crates/labeldoc`, `bench/judges/labeldoc/` | Groups, text 5×7, barcodes, rects, Gray8/PNG. Next: tables, repeats, images, rotation, PDF/SVG | ready | J3 both dpi pass |
| **W4** ZPL | `crates/zpl`, `bench/judges/zpl/` | `^XA ^XZ ^PW ^LL ^FO ^BY ^BC ^B3 ^BE ^FD ^FS ^A0 ^GB ^PQ`. Next: `^BQ`, fonts, images, full corpus | ready | J4 35/40 decode; 96.3% pixel (target not met) |
| **W5** Verification | `crates/verify`, `bench/judges/verify/` | Advisory contrast/ink metrics only. **J5 unjudged; no paid claim** | ready (advisory) | UNJUDGED |
| **W6** Traceability | `crates/trace`, `bench/judges/trace/` | SSCC/SGTIN allocation, aggregation, EPCIS ObjectEvent. Next: events, locations, round trip | ready | J6 schema valid |
| **W7** Designer | `apps/designer`, `bench/judges/designer/` | Not started | ready | — |
| **W8** Service/billing | `services/api`, `bench/judges/api/` | Not started | ready | — |
| **W9** Migration | `crates/migrate`, `bench/judges/migrate/` | Not started | ready | — |

## Contract proposals

None. Proposed changes go here with the exact type/signature and the reason; the orchestrator
applies them and bumps `SCHEMA_VERSION` if serialized shapes change.

## Wave plan

- **Wave 0 (spine, foreground):** done.
- **Wave 1:** W1, W2, W3 — the M1 engines, on the skeleton.
- **Wave 2:** W4, W8 — ZPL and the paid path, M2.
- **Wave 3:** W6, W5 (advisory) — traceability and verification, M3.
- **Wave 4:** W9, W7 depth — migration and designer polish, M4.

Rules: one owner per directory; no edits to `crates/contracts`, `docs/`, CI or another stream's
files; finish by updating this table and committing in the worktree; the orchestrator reruns the
scoreboard and keeps a merge only if no other row regresses.

## Machine budget

At most 4–5 compiling agents at once; one `CARGO_TARGET_DIR` per worktree;
`CARGO_BUILD_JOBS=4`; judges under `nice -n 10`; worktree target dirs deleted after merge;
full-corpus judges batched, not continuous.
