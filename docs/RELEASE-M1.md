# M1 release plan

Status: **gate met, not published.** Release is Adam's checkpoint. Nothing has been pushed to a
public repo, domain, package registry or store.

## Gate — evidence

| # | Gate item | State | How it was checked |
|---|---|---|---|
| 1 | Scoreboard rows PASS on the release commit; J5 unjudged and absent from claims | **done** | `bench/scoreboard --full` run `2026-12-02T20:22:48Z`: J1–J4, J6–J8 PASS; J5 UNJUDGED |
| 2 | Free designer loads, renders/decodes 4 symbologies, no console errors, no 380px overflow | **done** | J8 `51/51 checks` (GS1-128 default, Code 128 warning, batch overlap, sticky preview, equal input heights, orientation matches stock, 380px card widths, no milestone names in designer or site, 4 decodes, CSV, downloads); screenshots at 1280 and 380 read back |
| 3 | Pro purchase proven in ALGD Tests sandbox; key unlocks the paid feature in the real binary | **done** | Paid Checkout Session `cs_test_a0SNZcaYXxylq8o3VLqUqx8WMVumaoliwyPm6ySHWFjc68wXPYZU9T38IZ` (£229/yr, 4242 card) → claim Worker minted `BMK1…` → `target/release/batchmark licence check` reports `tier: pro`; `batchmark batch` rendered 3 labels with the key and PNG 0001 decodes `LOT-1001`; tampered key rejected with exit 1; subscription `sub_1UiJw9RCupACf0ZE3gIj8fPA` cancelled. Duplicate sandbox product `prod_VjnQdiMiJwWybP` and its price deactivated. |
| 4 | README numbers from a full board of the release commit + reproduce command | **done** | README table matches run `2026-12-02T20:22:48Z`; reproduce block: `./bench/setup.sh && ./bench/scoreboard --full` |
| 5 | Legal pages and entity block; NOTICE present | **done** | `site/terms.html`, `privacy.html`, `refunds.html` carry `ALGD LTD, company number NI744090, 121 Glencam Road, Omagh, Tyrone, BT79 7HB, United Kingdom`; NI law, 12-month fee cap, settled refund/retention terms, 2026-09-28; `NOTICE.md` lists third-party tables/tools |

## What ships at M1

| Item | Where | State |
|---|---|---|
| Public repo `Huckcity/batchmark`, FSL-1.1-MIT | GitHub | prepared; **not pushed** |
| `v0.1.0` binaries: Linux musl x86_64/aarch64, macOS arm64/x86_64, Windows x86_64 | GitHub Releases via `.github/workflows/release.yml` | workflow written, not run |
| Free tier: browser designer (WASM; Code 128/GS1-128/QR/Data Matrix; GS1 check; CSV; PNG/SVG/ZPL) | GitHub Pages, static `apps/designer/web` | built, judged; not deployed |
| Pro £229/yr: offline `BMK1` key unlocks batch printing | `services/licence` Worker + Stripe sandbox | proven locally against the sandbox |
| Product site with prices and sandbox buy button | `site/` | built and screenshot-checked; not deployed |
| Docs: README with judged numbers, ZPL compatibility, reproduce command | repo + Pages | done |

**Not in M1:** 16 remaining symbologies, hosted Team/Site tiers, the API/billing service, and the
migration tool.

## Adam's approvals (batched)

1. **Publish:** push `Huckcity/batchmark` public; deploy `apps/designer/web` and `site/` to Pages.
2. **Domain:** buy `batchmark.dev` (RDAP 404 on 2026-12-02) or approve a Pages URL only.
3. **Stripe live:** create live product/price for Pro £229/yr (and later Team £1,490 / Site £2,900);
   replace the sandbox link `https://buy.stripe.com/test_fZu9AV0LD97ebtg2Yg9Zm1s`. Sandbox ids:
   product `prod_VjnIVtLD3kKWcC`, price `price_1UiJhlRCupACf0ZEujLQPx2t`.
4. **Signing:** Windows and macOS code-signing certificates for Tauri/CLI artefacts.
5. **Legal:** trademark/name check and symbology patent review; review the three legal pages.
6. **Optional:** crates.io/npm accounts and any marketplace listing.

## Rollback

Static site: un-publish the Pages deployment. Repo can stay public without a live buy button. No
customer data exists until the hosted tier; licence keys are self-contained and can be reissued.
