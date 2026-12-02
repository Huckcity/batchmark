# Status

**Updated:** 2026-12-02 (checkpoint 4 — wave 2 merged)
**Milestone:** M1 ready to release — spine + wave 1 + wave 2 merged; release is Adam's checkpoint
**Repo:** `~/switchboard/streams/sy0izg/repos/batchmark` (public target: `Huckcity/batchmark`)

## What works

- **Engine:** 13 symbologies (Code 128, GS1-128, Code 39, Code 93, ITF, ITF-14, EAN-13/8,
  UPC-A/E, Codabar, QR, Data Matrix); GS1 table from the official dictionary (469 scored AIs);
  labeldoc with tables/repeats/images/rotation/SVG; ZPL subset incl. `^BQ`/QR and graphics;
  EPCIS 2.0 for object/aggregation/transaction/transformation/association events.
- **Surfaces:** CLI, browser/WASM designer (free tier), SVG/ZPL/PNG export, EPCIS JSON.
- **Judges:** J1 65/65 in-spec + degraded parity; J2 2,212 cases; J3 fixtures; J4 500/500 at 98.2%
  pixel; J5 unjudged; J6 47 official examples + 5 generated kinds; J7 end to end; J8 30/30
  browser checks.
- **Reproducibility:** `bench/setup.sh` builds the CLI, installs judge tools (x86-64 RPMs, no
  root), builds `zbarraw` and `gs1check`, installs Python deps and the corpus. Verified from a
  fresh clone: setup complete, `bench/scoreboard --sample` runs. `bench/scoreboard` preflights and
  names the missing setup step instead of failing per case.
- **Notices:** `NOTICE.md` records every third-party table/tool and licence; `crates/zpl/
  COMPATIBILITY.md` records ZPL command coverage.

## Numbers — scoreboard run `2026-12-02T19:57:44Z` (full)

| Judge | Result | Status |
|---|---|---|
| J1 symbology | in-spec 65/65; degraded 100% ours vs 100% zint; worst delta 0.0pp | PASS |
| J2 GS1 | AIs 469/469; valid 493/493; invalid 1,719/1,719; 0 false accepts; agreement 2,212/2,212 | PASS |
| J3 labeldoc | demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 | PASS |
| J4 ZPL | decode 500/500; mean pixel 98.2%; unsupported commands none | PASS |
| J5 verification | advisory only | UNJUDGED |
| J6 EPCIS | examples 47/47; generated 5/5 kinds; failures 0 | PASS |
| J7 end to end | all five steps ok | PASS |
| J8 designer | 30/30 checks (4 symbologies, CSV, downloads, 380px, no overflow) | PASS |

Only these numbers may be quoted until a later full run replaces them. J5 must never appear in
paid claims.

## Next actions

1. **M1 release (gated on Adam's go-ahead):** follow `docs/RELEASE-M1.md` — write `release.yml`,
   README with these numbers, Pages deploy of the designer, Ed25519 Pro keys, sandbox-proven
   checkout. No public push before approval.
2. Wave 3: W5 advisory verifier depth (still unjudged), W6 event breadth, M3 Team tier.
3. Remaining symbologies (16) as their own judged waves; J4 stays at target.

## Open merges / worktrees

None. Wave-2 worktrees are merged and removed.

## Resume instructions

Read `docs/CHARTER.md`, `docs/RELEASE-M1.md` and this file. `cargo test --workspace`, then
`./bench/setup.sh` if `bench/tools/` is missing, then `./bench/scoreboard --full`. Do not re-plan
the pick.

## Adam owes (batched — release checkpoint)

- Approve publishing the repo, Pages demo and product page.
- Domain `batchmark.dev` (RDAP 404 on 2026-12-02) or approve a Pages URL.
- Live Stripe objects for Pro £229 / Team £1,490 / Site £2,900 (sandbox proven first).
- Windows/macOS code-signing certificates.
- Legal review of name/trademark and symbology patents; ISO/IEC specs optional (plan does not
  depend on buying them).
