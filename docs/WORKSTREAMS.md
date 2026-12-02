# Workstreams

Updated 2026-12-02 (checkpoint 2). Contracts are frozen; no engine code exists yet. Every stream
is **blocked on the spine** (checkpoint 3) and must not start until the walking skeleton exists.

## Ownership

| Stream | Owns | Current work | Status | Last judged number |
|---|---|---|---|---|
| **Spine** (orchestrator) | `bench/`, `corpus/`, `.github/`, `crates/cli`, workspace, CI, scoreboard | Build workspace, install/script every judge, gather corpus, scoreboard, walking skeleton | in progress | — |
| **W1** Symbology | `crates/symbology`, `bench/judges/symbology/` | Nothing until spine. Then 29 encoders + decoders, worst-first on J1 | blocked | — |
| **W2** GS1 | `crates/gs1`, `bench/judges/gs1/` | Nothing until spine. Then AI grammar, check digits, FNC1, Digital Link against official cases | blocked | — |
| **W3** Labeldoc | `crates/labeldoc`, `bench/judges/labeldoc/` | Nothing until spine. Then IR evaluation, layout, raster/PDF/SVG, J3 structural diff | blocked | — |
| **W4** ZPL | `crates/zpl`, `bench/judges/zpl/` | Nothing until spine. Then parser/emitter/interpreter against cached Labelary renders | blocked | — |
| **W5** Verification | `crates/verify`, `bench/judges/verify/` | Nothing until spine. Advisory metrics only; **J5 unjudged, no paid claim** | blocked | — |
| **W6** Traceability | `crates/trace`, `bench/judges/trace/` | Nothing until spine. Then SSCC/SGTIN allocation, aggregation, EPCIS 2.0 | blocked | — |
| **W7** Designer | `apps/designer`, `bench/judges/designer/` | Nothing until spine. Then WASM designer, Tauri shell, Playwright tasks | blocked | — |
| **W8** Service/billing | `services/api`, `bench/judges/api/` | Nothing until spine. Then hosted runtime, accounts, Ed25519 keys, Stripe sandbox | blocked | — |
| **W9** Migration | `crates/migrate`, `bench/judges/migrate/` | Nothing until spine. Then ZPL/CSV/legacy import, round-trip corpus | blocked | — |

## Contract proposals

None. Proposed changes go here with the exact type/signature and the reason; the orchestrator
applies them and bumps `SCHEMA_VERSION` if serialized shapes change.

## Wave plan

- **Wave 0 (spine, foreground):** workspace, CLI, judge rigs, corpus, scoreboard, walking skeleton.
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
