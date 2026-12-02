# Charter

Status: frozen at checkpoint 2, 2026-12-02. Buyer and price figures come from `docs/PICK.md`
with its sources; nothing here is estimated without saying so.

## 1. Product

Batchmark designs, validates, renders and prints **labels**. It combines:

- 29 judged barcode symbologies (encode + decode) — `crates/symbology`
- GS1 application-identifier parsing, validation and Digital Link — `crates/gs1`
- a label document model, expressions, data binding, layout and raster/PDF/SVG output —
  `crates/labeldoc`
- ZPL II (then EPL/CPCL) emit and interpret — `crates/zpl`
- advisory print verification (ISO/IEC 15415/15416-style metrics) — `crates/verify`
- batch/serial identifiers and EPCIS 2.0 events — `crates/trace`
- a browser/WASM designer and Tauri desktop shell — `apps/designer`
- a hosted runtime, accounts, licence keys and billing — `services/api`
- import from ZPL/CSV/legacy templates — `crates/migrate`

One data model: `batchmark-contracts` (`Document`, `Batch`, `Event`). Only the orchestrator edits
that crate.

### Scope (hard boundaries)

**In scope:** label documents, symbologies, GS1 element strings, printer languages, label printing
via browser/CSV/API, batch identifiers and EPCIS events tied to labels, advisory symbol quality.

**Out of scope, decided 2026-12-02 (labels only):** imposition, RIP/colour management, print-
production workflow, artwork preflight for presses.

**Out of scope until a compliance owner and independent validation exist (not merely deferred
features):** GxP, 21 CFR Part 11, UDI, EU-FMD. No public claim may imply compliance with any of
them. Regulated pharma serialisation packs are post-M3 backlog only.

**Verification is advisory.** J5 has no independent reference (paid test cards; no named oracle),
so verification output is labelled advisory everywhere, is not a scoreboard gate, and is not used
in paid claims. `verify::ADVISORY_ONLY` is a constant, not a setting.

## 2. Buyers, demand and price

- **Buyers:** SMB and mid-market manufacturers, food producers, 3PLs. First wedge: GS1-correct
  labels printed from a browser, CSV and an API, including ZPL output.
- **Paid intent:** 1,810 searches/mo, ~10% under the 2,000 bar; free/acquisition intent 7,650/mo.
  Adam accepted the miss on 2026-12-02 for the recorded reasons in `PICK.md` §2. The 2×
  engineering-standards bar is not met and is not claimed.
- **Prices:** Free / Pro **£229/yr** / Team **£1,490/yr** / Site **£2,900/yr**. Pro is at or below
  BarTender Professional ($299/yr ≈ £229). Team is under BarTender Cloud Automation ($1,750/yr).
  Enterprise incumbents (Loftware Spectrum, TEKLYNX SENTINEL/CENTRAL, TraceLink) are quote-only —
  see `PICK.md` §3 for every source URL.
- **Licensing:** engine FSL-1.1-MIT (public repo), SDK samples MIT, hosted tier closed; Ed25519
  offline keys for CLI/desktop; Stripe subscriptions for hosted; everything proven in the ALGD
  Tests sandbox.

## 3. Components, owners, judges, gates

Every row has a local scripted judge. "Target" is what the scoreboard must show before the row is
called green. Sizes are planning targets, not quotas.

| ID | Component | Directory | Owner | Judge | Metric / target | Size target | Milestone |
|---|---|---|---|---|---:|---|
| C1 | Symbology engine | `crates/symbology` | W1 | J1: ZXing-C++ 2.2.1, zbar 0.23.95, libdmtx 0.7.8 decode our renders; zint 2.15.0 reference encoder | **In-spec renders (X-dimension, quiet zone, contrast): 100% decode.** Degraded renders (blur, low contrast, rotation): **decode-rate parity with zint renders of the same data under the same degradation** (±2 pp). Both numbers reported. Symbol area ≤ zint for same data/EC | 30k | M1 |
| C2 | GS1 layer | `crates/gs1` | W2 | J2: GS1 Barcode Syntax Engine + official `gs1-syntax-tests` | 100% of valid/invalid cases; zero false accepts | 14k | M1 |
| C3 | Label document + layout/render | `crates/labeldoc` | W3 | J3: cached Labelary renders + geometry assertions + decoders on output | ≥99% structural match; 100% of rendered barcodes decode | 26k | M1 |
| C4 | ZPL/EPL/CPCL | `crates/zpl` | W4 | J4: cached Labelary renders of a 500-template corpus + real-world ZPL fixtures | ≥98% pixel agreement at 8 dpmm; 100% corpus statement coverage | 26k | M2 |
| C5 | Verification (advisory) | `crates/verify` | W5 | **J5 unjudged** — no independent reference | Advisory labels only; never a gate, never a paid claim | 10k | M3 (advisory) |
| C6 | Traceability/EPCIS | `crates/trace` | W6 | J6: GS1 EPCIS 2.0 schemas + OpenEPCIS test suite | 100% schema validation; event round trip; aggregation invariants | 16k | M3 |
| C7 | Designer (browser/WASM/Tauri) | `apps/designer` | W7 | J7: Playwright end-to-end + decoders on rendered output | 20 core tasks pass; 0 decode failures; keyboard + 380px checks | 22k | M1/M2 |
| C8 | Service, accounts, billing | `services/api` | W8 | J7: contract tests + Stripe sandbox end-to-end | All pass; webhook idempotency; licence issue/verify | 16k | M2 |
| C9 | Migration/import | `crates/migrate` | W9 | J4/J7: round-trip corpus (ZPL/CSV in → model → out) | Decode-equal output on the corpus | 12k | M4 |
| S | Spine | `bench/`, `corpus/`, CI, CLI | orchestrator | J7 end-to-end | Scoreboard runs every judge; walking skeleton scored | 10k | M1 |

**End-to-end judge (J7):** real labels and ZPL jobs → import → render → decode → (advisory verify)
→ EPCIS event. Every artifact must pass. This row gates releases.

**Total target:** 150k+ lines by M4 (tests and generated fixtures excluded). If a row meets its
judge early, the workstream moves to the next red row, not to polish.

## 4. Milestones and gates

| Milestone | Content | Gate | If the gate fails |
|---|---|---|---|
| **M1** | Spine, C1–C3, CLI, browser designer, free tier public | J1/J2/J3 green on the scoreboard; J7 walks one real label end to end | Cut C1 breadth to the 12 highest-demand symbologies; mark the rest experimental in the UI and docs; ship |
| **M2** | C4 (ZPL), C8 (API + billing), Pro tier | J4 ≥95% pixel agreement; Pro purchase proven in Stripe sandbox | Ship the judged ZPL subset; publish the unsupported-command list; keep Pro honest |
| **M3** | C6 (EPCIS), C5 advisory verifier, Team tier | J6 100%; J5 not a gate | If J6 short, hold Team tier; verifier ships advisory or not at all |
| **M4** | C9 migration, Site tier, comparisons, docs | 150k+ LOC; every judged row green; full-corpus numbers published | Ship what is green; publish what is not |

Release train: each milestone is a tagged release with changelog, updated scoreboard, product page
and a comparison/migration page. No milestone waits for the next one to be released.

## 5. Workstream rules

1. **One owner per directory.** A workstream edits only its own directory plus its judge scripts
   under `bench/judges/<component>/`. It never edits `crates/contracts`, `docs/`, CI, or another
   component.
2. **Contracts are frozen.** A needed contract change is proposed in `docs/WORKSTREAMS.md`
   ("Contract proposals") with the exact type/signature and why. The orchestrator applies it,
   bumps `SCHEMA_VERSION` if serialized shapes change, and announces it. No workstream edits the
   contracts crate directly.
3. **Every agent gets:** goal, contract it builds against, judge command, metric and target, stop
   condition (target reached, N hours, or no gain after K iterations).
4. **Hand-off:** update the workstream row in `WORKSTREAMS.md`, commit in the worktree, report the
   judge command and its final output. A half-finished worktree is reviewed before merging, never
   merged blind.
5. **Never trust a reported number.** The orchestrator merges, reruns the full scoreboard on main,
   and keeps the merge only if no other row regresses.
6. **Waves:** wave 1 deepens C1–C3 on the skeleton; later waves take the worst row first, then add
   surfaces once the engines under them are judged. Next wave starts while the orchestrator
   integrates the last.
7. **Machine budget:** at most 4–5 agents compiling at once; each worktree gets its own
   `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS=4`; judges run under `nice -n 10`; clean worktree
   target dirs after merging; full-corpus judges in batches, not around the clock.

## 6. Quality bar

- `cargo fmt`, clippy with warnings denied, tests green on Linux, macOS and Windows in CI from M1.
- **Fuzz every parser** (symbology decoders, ZPL, GS1, EPCIS) for at least an hour before any
  public release. A crash on a hostile label is a stop-ship bug.
- **Performance budgets** in the scoreboard: encode ≥1,000 symbols/s single core; render a 4×6
  label at 203 dpi in <50 ms; interpret a 20-command ZPL label in <100 ms; decode a 600-dpi image
  in <200 ms. Budgets are checked as regressions, not vanity numbers.
- **No number outside the scoreboard.** README and product pages quote only full-corpus runs of
  the released build, with the command that reproduces them.
- **Browser surfaces** are checked in a real browser at desktop and 380 px, keyboard-only, with
  empty/error states, and with hostile input rendered inert.
- **Docs as a product surface:** reference manual, a migration page from ZPL/incumbent templates,
  and one page per judged claim with reproduction steps.
- **Advisory means advisory:** verification reports carry the advisory banner; marketing copy
  never says "certified", "compliant", "validated", "GxP", "21 CFR Part 11", "UDI" or "EU-FMD".

## 7. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Paid demand 1,810/mo is below the 2,000 bar | Recorded and accepted by Adam 2026-12-02; free-intent 7,650 funnel + real CPCs; revisit at M4 with GSC/ads evidence, not before |
| J5 has no oracle | Advisory only; excluded from gates and claims; revisit only with a named independent reference (paid test cards or a licensed verifier) |
| Labelary is the J3/J4 oracle and a third party | Terms allow commercial use, 3 rps / 5,000 req/day; renders cached in gitignored `corpus/`; no runtime dependency; budget for an on-prem licence if the API changes |
| ISO/IEC standards text is paid and not redistributable | **Listed as an Adam-owed item in STATUS.md; the plan does not depend on buying it.** Implement from public algorithms and our own tests; never ship standard text or tables copied from a paid document |
| Symbology patents | Use only symbologies whose relevant patents have expired or that are published royalty-free; legal review is an Adam-owned item before M1 marketing |
| Scope creep into compliance/print production | The hard exclusion list in §1; no exceptions without a charter amendment |
| 150k LOC ambition on a labels-only product | Breadth is real: 29 symbologies, 3 dialects, 9 formats, designer, API; sizes are per-component planning targets, tracked against the scoreboard, not padded |
| Machine contention | 4–5 compiling agents max, per-worktree target dirs, `nice`, batched full-corpus runs |

## 8. Definition of done (per milestone)

A milestone is done when: the scoreboard runs end to end on main; every judged row for that
milestone is at or above target; CI is green on three OSes; the release is tagged with binaries;
the product page shows the new numbers and the tier is purchasable in the sandbox; `STATUS.md`,
`WORKSTREAMS.md` and `SCOREBOARD.md` are current; and the next wave's first three actions are
written down.
