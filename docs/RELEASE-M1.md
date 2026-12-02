# M1 release plan

Status: **draft, not published.** Release is a checkpoint for Adam. Nothing in this plan has
been pushed to a public repo, domain, package registry or store.

## What ships at M1

| Item | Where | State |
|---|---|---|
| Public repo `Huckcity/batchmark`, FSL-1.1-MIT | GitHub | prepared locally; not pushed |
| `v0.1.0` binaries: CLI (`batchmark`) for Linux x86_64/aarch64 (musl), macOS arm64/x86_64, Windows x86_64 | GitHub Releases via `release.yml` | workflow still to be written |
| Free tier: browser designer (WASM, 4 symbologies, GS1 check, CSV, PNG/SVG/ZPL export) | GitHub Pages, static `apps/designer/web` | built and judged; not deployed |
| Docs: README with scoreboard numbers, ZPL compatibility page, migration/reproduce pages | repo + Pages | compatibility page exists; README/pages to write |
| Pro tier £229/yr: licence key unlock (all 13 symbologies, batch/API later) | Ed25519 offline keys; Stripe sandbox | key format + sandbox wiring still to build |
| Product page with prices and buy button | Cloudflare Pages/Worker, sandbox until approved | not built |
| Screenshots and identity | repo/Pages | desktop + 380px captured |

**Not in M1:** the remaining 16 symbologies (PDF417, Aztec, MaxiCode, DotCode, Han Xin,
Micro QR, Plessey, Telepen, Code 39 Extended, six GS1 DataBar variants), the hosted Team tier,
API/billing service, migration tool. Those stay in the plan for M2–M4.

## M1 gate (all must hold before asking Adam)

1. `bench/scoreboard --full` on the release commit: J1–J4, J6–J8 PASS; J5 UNJUDGED and absent
   from every claim.
2. Free designer loads from a clean checkout, renders and decodes Code 128/GS1-128/QR/Data Matrix,
   has no console errors, no horizontal overflow at 380px.
3. Pro purchase proven in the ALGD Tests sandbox: £229 checkout issues a key; the key unlocks the
   paid feature in the real binary; refund/cancel path tested.
4. README numbers are copied from the scoreboard run of that commit, with the command to reproduce.
5. Legal pages and entity block from the ALGD LTD details; NOTICE.md present.

## Adam's approvals (batched)

- **Publish:** push `Huckcity/batchmark` public and publish the Pages demo.
- **Domain:** buy `batchmark.dev` (RDAP 404 on 2026-12-02) or approve a Pages URL only.
- **Stripe:** create live product/price objects for Pro £229 (and later Team £1,490 / Site £2,900).
- **Signing:** Windows and macOS code-signing certificates for Tauri/CLI artefacts.
- **Legal:** trademark/name check and symbology patent review; legal pages review.
- **Optional:** package registry accounts (crates.io/npm) and any marketplace listing.

## Rollback

The free demo is static: un-publishing the Pages deployment removes it. The repo can stay public
without a live buy button. No customer data exists until the hosted tier.
