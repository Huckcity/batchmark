# Status

**Updated:** 2026-12-02 (wave 3 merged — M1 gate met, awaiting Adam's release approval)
**Milestone:** M1 LIVE on batchmark.dev (2 Dec 2026) — public repo, Pro £229/yr live
**Repo:** `~/switchboard/streams/sy0izg/repos/batchmark` (public target: `Huckcity/batchmark`)

## What works

- **Engine:** 13 symbologies; GS1-128 is the designer default carrying `(01)(10)(17)`; GS1 mode for
  QR (`0101`/FNC1) and Data Matrix (codeword 232); 469 scored AIs; labeldoc with tables, repeats,
  images, rotation, SVG; ZPL incl. `^BQ`/QR and graphics; EPCIS all five event kinds.
- **Surfaces:** CLI (free single-label render, paid batch), browser/WASM designer, product site +
  legal pages, licence service (Cloudflare Worker, not deployed).
- **Licensing:** `BMK1` offline Ed25519 keys; CEOF pattern copied from the estate (Calcwright);
  `batchmark batch` gated; `licence check`; claim Worker mints once per Stripe session.
- **Release machinery:** `.github/workflows/release.yml` for five targets; `bench/setup.sh`;
  scoreboard preflight; `NOTICE.md`; README with judged numbers.

## Numbers — scoreboard run `2026-12-02T22:28:51Z` (full)

| Judge | Result | Status |
|---|---|---|
| J1 symbology | in-spec 65/65; degraded 100% vs zint 100%; delta 0.0pp | PASS |
| J2 GS1 | 469/469 AIs; 493/493 valid; 1,719/1,719 invalid; 0 false accepts | PASS |
| J3 labeldoc | demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 | PASS |
| J4 ZPL | 500/500 decode; 98.2% pixel; unsupported commands none | PASS |
| J5 verification | advisory only | UNJUDGED |
| J6 EPCIS | 47/47 examples; 5/5 kinds | PASS |
| J7 end to end | all five steps ok | PASS |
| J8 designer | 56/56 checks (GS1 default, warning, sticky, orientation, 380px, live buy link, copy-lint, samples, 4 decodes, CSV, downloads) | PASS |

Only these numbers may be quoted. J5 never appears in paid claims.

## M1 release gate

All five gate items in `docs/RELEASE-M1.md` are marked **done** with their checks, including an
independent sandbox purchase (`cs_test_a0SNZ…`), key verification in the real binary, three rendered
batches, tamper rejection, and cancellation of the test subscription.

## Next actions

No further work until Adam answers. Then:

1. Await Adam: publish approval, domain, live Stripe objects, signing certificates, legal review.
2. On approval: push repo, tag `v0.1.0` (release workflow), deploy designer + site to Pages, replace
   the sandbox link with live Stripe.
3. After M1: wave 4 — remaining 16 symbologies, Team/Site tiers, API service, migration tool.

## Open merges / worktrees

None. All wave-3 worktrees merged and removed.

## Resume instructions

Read `docs/CHARTER.md`, `docs/RELEASE-M1.md`, `docs/SCOREBOARD.md` and this file. `cargo test
--workspace`, `./bench/setup.sh` if tools are missing, `./bench/scoreboard --full`. Do not publish
without Adam.

## Adam owes (release)

- Publish approval (repo, Pages, site).
- Domain `batchmark.dev` or a Pages URL.
- Live Stripe product/price for Pro £229; sandbox ids in `site/sandbox-links.json`.
- Windows/macOS signing certificates.
- Name/trademark and patent legal review; legal-page review.
