# Workstreams

Updated 2026-12-02 (checkpoint 4). Wave 1 is merged on `main`. Wave 2 is next.

## Ownership

| Stream | Owns | Current work | Status | Last judged number |
|---|---|---|---|---|
| **Spine** (orchestrator) | `bench/`, `corpus/`, `.github/`, `crates/cli`, workspace, CI, scoreboard | Done; keeps scoreboard and merges | **done** | J7 all steps pass; 2026-12-02T19:24:40Z |
| **W1** Symbology | `crates/symbology`, `bench/judges/symbology/` | 13 of 29 symbologies; remaining: code39-ext, plessey, telepen, micro-qr, pdf417, aztec, maxicode, dotcode, han-xin, six DataBar variants | **merged** | J1 in-spec 65/65; degraded parity 0.0pp |
| **W2** GS1 | `crates/gs1`, `bench/judges/gs1/`, `tools/gen_aitable.py` | 469 scored AIs; 72 excluded pending linters (ISO lists, IBAN, coupon, percent-encoding, GCP-position) | **merged** | J2 469/469 AIs; 2,212/2,212; 0 false accepts |
| **W3** Labeldoc | `crates/labeldoc`, `bench/judges/labeldoc/` | Tables, repeats, images, rotations, SVG; URL images diagnostic-only | **merged** | J3 demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 |
| **W4** ZPL | `crates/zpl`, `bench/judges/zpl/` | `^BQ`, graphics, fonts, compatibility table | **merged** | J4 500/500; 98.2% pixel |
| **W5** Verification | `crates/verify`, `bench/judges/verify/` | Advisory metrics only | unjudged | J5 UNJUDGED |
| **W6** Traceability | `crates/trace`, `bench/judges/trace/` | All five EPCIS event kinds; official examples | **merged** | J6 47/47 examples; 5/5 kinds |
| **W7** Designer | `apps/designer`, `bench/judges/designer/` | GS1-128 default, GS1 QR/DM, sticky preview, orientation, 380px, milestone-copy checks | **merged** | J8 50/50 checks |
| **W8** Service/billing | `services/licence`, `crates/licence`, `crates/cli` | BMK1 keys, batch gate, claim Worker; sandbox purchase proven | **merged** | gate: paid key renders; tamper rejected |
| **W9** Site/migration | `site/` (migration later in `crates/migrate`) | Product site, pricing, legal pages (unpublished) | **site merged** | overflow 0 at 380/1280; contrast ≥5.76:1 |

## Contract proposals

None. Proposed changes go here with the exact type/signature and the reason; the orchestrator
applies them and bumps `SCHEMA_VERSION` if serialized shapes change.

## Wave plan

- **Wave 1:** W1, W2, W3 — merged. Judges grew to 65 / 2,212 / 7-fixture cases.
- **Wave 2:** W4 (ZPL to ≥98%), W8 (API + Pro tier), W7 (designer/free tier for M1).
- **Wave 3:** W5 (advisory), W6 depth (aggregation/locations), M3 Team tier.
- **Wave 4:** W9 migration, Site tier, public comparisons.

Rules: one owner per directory; no edits to `crates/contracts`, `docs/`, CI or another stream's
files; finish by updating this table and committing in the worktree; the orchestrator reruns the
scoreboard and keeps a merge only if no other row regresses.

## Machine budget

At most 4–5 compiling agents at once; one `CARGO_TARGET_DIR` per worktree;
`CARGO_BUILD_JOBS=4`; judges under `nice -n 10`; worktree target dirs deleted after merge;
full-corpus judges batched, not continuous. Wave-1 worktrees are merged and can be removed.
