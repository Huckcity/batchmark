# Batchmark — Growth & Conversion Audit

**Updated:** 2026-12-02  
**Live URL:** `https://batchmark.dev` (designer at `/designer/`)  
**Monetisation:** Free browser designer (£0) · Pro £229/yr live on ALGD shared Stripe (`https://buy.stripe.com/28E7sMdW46Jrdkd5PT9fW0X`) · Team £1,490/yr & Site £2,900/yr planned, unavailable today.

## Scorecard (Before → After)

| Axis | Before | After | Key changes shipped |
|---|---:|---:|---|
| **Search & Click Magnet** | 4/10 | 8/10 | Added 3 targeted landing pages (`/vs-bartender`, `/gs1-barcode-generator`, `/zpl-label-printing`), custom 1200×630 `og.png` + Twitter card tags, `SoftwareApplication` + `FAQPage` JSON-LD, updated `sitemap.xml` |
| **First-5s Hook & Positioning** | 5/10 | 9/10 | Replaced all punchline copy and two-style italic headings with plain buyer statements; stripped build apparatus (`docs/SCOREBOARD.md`, `J1`–`J6`, "scoreboard run") while keeping verified numbers as proof under the value proposition |
| **Visual Trust & Craft** | 6/10 | 9/10 | Switched to calm daylight print-room palette (`#f5f2ea` paper, `#16191d` ink, `#175c3a` verification green, `#181c20` dark thermal platen bed), removed `max-width: NNch` measure caps, minimum text contrast `5.23:1`, `0px` overflow across all viewports |
| **Product-Led Proof** | 6/10 | 9/10 | Added 3 one-click label samples (Food GS1-128, 100×50 Shipping Case, 50×30 GS1 Data Matrix) and a 1-click 3-row sample CSV loader inside `/designer/`, plus fixed preset orientation syncing (`4 × 6 in` auto-switches to Portrait) |
| **Path-to-Buy Friction** | 7/10 | 8/10 | Added calm contextual Pro callout inside the designer's Batch CSV panel, consistent home/pricing navigation in the designer header, transparent refund and offline-key wording next to the Pro CTA |
| **Total** | **28/50** | **43/50** | |

## Shipped Surface Inventory

- `site/index.html` — Calm daylight landing page with hero proof docket, verified numbers strip, common print-room errors, capability/scope table, 4-tier pricing grid, FAQ, browser designer callout, and links to the 3 technical guides.
- `site/vs-bartender.html` — Factual comparison against BarTender published editions (pricing, OS support, GS1 validation, ZPL II output, honest scope boundaries).
- `site/gs1-barcode-generator.html` — Acquisition page for `gs1 barcode generator` (3,600/mo) explaining AI `(01)/(10)/(17)` validation, FNC1 separators, and plain Code 128 pitfalls.
- `site/zpl-label-printing.html` — Acquisition page for ZPL II thermal label printing and CLI CSV batching.
- `site/og.png` — 1200×630 OpenGraph share card featuring the real GS1-128 proof docket on the dark platen.
- `apps/designer/web/` (synced to `site/designer/`) — Matching daylight print-room designer with 3 one-click label presets, 1-click sample CSV batch, contextual Pro upgrade note, and preset orientation fix.
- `bench/judges/designer/run.py` — J8 now enforces `copy-lint.sh --file` on every rendered `site/` page (including guides and legal pages) and the designer, plus tests the sample CSV loader and sample presets.

## Held for Adam (Outward / Commercial)

1. **Distribution posts:** Ready-to-post drafts live in `docs/LAUNCH-KIT.md` (Show HN, r/manufacturing / r/smallbusiness / r/supplychain, awesome-list additions). None have been posted.
2. **Commercial tiers:** Team (£1,490/yr) and Site (£2,900/yr) remain non-purchasable until M2/M3 backend work is scheduled.
