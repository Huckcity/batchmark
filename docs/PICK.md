# Pick: Batchmark — product identification, labels and batch traceability

Status: **picked 2026-12-02; amended after checkpoint-1 review.** This file is the demand,
price, judge and duplicate record required before any engine code (big-build §0 items 1–4,
huge-build §1). Figures in `Demand` are one AdCopilot `get_keyword_metrics` pull for customer
`4413055045`, taken 2026-12-02; unlabelled "CPC" values are as returned by that account
(USD-denominated). Everything priced below carries a source URL; anything without one is marked
**unknown**.

## 1. The pick in four sentences

Batchmark is a self-hosted-or-hosted **product identification platform**: label design, a judged
barcode/GS1 engine, ZPL-class printer-language emulation, print verification, and
serialisation/traceability (SSCC/SGTIN, aggregation, EPCIS 2.0). It takes on the label-management
tier that Loftware (Spectrum), TEKLYNX (SENTINEL/CENTRAL) and TraceLink sell by quote, and the
per-seat design tools BarTender, NiceLabel and CODESOFT sell at $299–$2,035, by running anywhere
(browser, Linux, macOS, CI/API) instead of Windows-only print stations.
Buyers are SMB and mid-market manufacturers, food producers and 3PLs who must print GS1-correct
labels and show batch traceability.
The moat is the combination: twenty judged symbologies, official GS1 syntax conformance, a ZPL
interpreter and EPCIS in one data model — a single-symbol web generator or an AI label-text tool
does not replace any of it.

Working name **Batchmark** (`batchmark.dev` returned RDAP 404 = unregistered on 2026-12-02; the
domain purchase is Adam's call, as are live Stripe objects).

**Scope exclusions, in the product and in every public claim:** no GxP, no 21 CFR Part 11, no UDI,
no EU-FMD compliance or certification claims. Regulated pharma serialisation packs are post-M3
backlog, not part of the first paid wedge. The first paid wedge is **SMB manufacturers, food
producers and 3PLs: GS1-correct labels printed from a browser, from CSV and from an API, including
ZPL output.** Verification output is advisory (see J5, §6), never a certification. **Labels only
(decided by Adam, 2 Dec 2026):** imposition, RIP/colour management and print-production workflow
are out of scope. Batchmark designs, validates, renders and prints labels; it does not prepare
artwork for a press.

## 2. Demand (step A)

54 searches a buyer types when they want *software*, across 12 unrelated domains, one call.
Bar: **≥2,000 monthly software-intent searches across the platform's clusters, with CPC ≥ £2 on
some** (huge-build §1). An engineering-standards-adjacent pick needs 2×; this is not one (the core
is a label document/print workflow, not a standards-validation engine), but the 2× bar is applied
conservatively below anyway.

| # | Keyword | Avg monthly searches | CPC |
|---:|---|---:|---:|
| 1 | barcode label software | 880 | 7.95 |
| 2 | label design software | 1,600 | 3.56 |
| 3 | label printing software | 2,400 | 3.88 |
| 4 | zpl printer software | 10 | — |
| 5 | gs1 barcode generator | 3,600 | 2.28 |
| 6 | barcode verifier software | 30 | 10.81 |
| 7 | pharmaceutical serialization software | 30 | — |
| 8 | epcis software | <10 | — |
| 9 | food traceability software | 480 | 59.41 |
| 10 | variable data printing software | 390 | 13.10 |
| 11 | imposition software | 590 | 4.55 |
| 12 | rip software | 2,400 | 1.97 |
| 13 | color management software | 480 | — |
| 14 | video transcoding software | 260 | 2.57 |
| 15 | hls streaming server | 50 | 2.08 |
| 16 | video encoding software | 390 | 0.87 |
| 17 | live streaming software | 9,900 | 2.94 |
| 18 | video qc software | 50 | 5.35 |
| 19 | captioning software | 480 | 1.87 |
| 20 | solar design software | 1,300 | 4.17 |
| 21 | solar proposal software | 170 | 5.65 |
| 22 | pv system design software | 110 | 1.90 |
| 23 | payroll software | 49,500 | 52.57 |
| 24 | payslip software | 590 | 16.52 |
| 25 | hr software for small business | 3,600 | 86.45 |
| 26 | translation memory software | 480 | 13.75 |
| 27 | cat tool translation | 1,600 | 2.25 |
| 28 | xliff editor | 390 | 5.10 |
| 29 | subtitle editor | 74,000 | 0.85 |
| 30 | plc programming software | 5,400 | 1.62 |
| 31 | ladder logic software | 170 | 2.97 |
| 32 | hmi software | 1,300 | 6.43 |
| 33 | steel connection design software | 260 | 5.88 |
| 34 | structural analysis software | 3,600 | 11.71 |
| 35 | e-invoicing software | 14,800 | 6.61 |
| 36 | peppol access point | 1,300 | 6.65 |
| 37 | xrechnung converter | 20 | 3.95 |
| 38 | fattura elettronica software | 880 | 9.24 |
| 39 | nutrition analysis software | 480 | 4.48 |
| 40 | recipe costing software | 590 | 30.23 |
| 41 | food label maker software | 40 | 13.79 |
| 42 | dmarc analyzer | 2,400 | 5.40 |
| 43 | email authentication software | 30 | — |
| 44 | cobol compiler | 1,000 | 2.66 |
| 45 | cobol modernization software | <10 | — |
| 46 | warehouse management software | 18,100 | 14.82 |
| 47 | route planning software | 1,300 | 25.19 |
| 48 | cmms software | 14,800 | 32.16 |
| 49 | lims software | 12,100 | 6.18 |
| 50 | claims management software | 1,000 | 38.04 |
| 51 | construction estimating software | 14,800 | 29.35 |
| 52 | hvac load calculation software | 1,000 | 12.88 |
| 53 | electrical design software | 1,600 | 6.09 |
| 54 | least squares adjustment software | 30 | — |

### Paid intent vs free intent (correction from checkpoint-1 review)

The labelling cluster is **not** all buyers. "GS1 barcode generator" and much of label
design/printing is free one-off tool intent (consumer address labels, a single barcode image).
Split it:

| Intent | Keywords | Searches/mo | CPC | Role |
|---|---|---:|---|---|
| **Paid (buyers)** | barcode label software 880; variable data printing 390; food traceability 480; barcode verifier 30; pharma serialisation 30; EPCIS <10 | **1,810** | 7.95 / 13.10 / 59.41 / 10.81 | market size |
| **Free / acquisition** | gs1 barcode generator 3,600; label design software 1,600; label printing software 2,400; zpl printer software 10; food label maker 40 | **7,650** | 2.28–3.88 | free-tier funnel, not market size |

**Does paid intent clear the bar? No: 1,810/mo, about 10% under the 2,000 bar.** Imposition and RIP
were in the first draft of this count; they are out of the product (labels only), so they are out
of the count. **Adam accepted the miss on 2 Dec 2026** (option 1 of the checkpoint-1 review)
because (a) the 7,650/mo free-intent traffic is a real, searchable acquisition funnel for the free
tier, and (b) the paid keywords carry genuine buyer CPCs (7.95, 13.10, 59.41, 10.81), not
consumer curiosity. This is a recorded exception to the volume bar, not a redefined bar. The 2×
engineering-standards bar (4,000) is not met and is not claimed.

### Clusters and verdicts

| Cluster | Software-intent searches/mo | CPC evidence | Verdict |
|---|---:|---|---|
| **Labelling / product ID / traceability** | 1,810 paid (7,650 free/acquisition) | 7.95, 13.10, 10.81, 59.41 | **PICK — accepted below bar by Adam, 2 Dec 2026** |
| E-invoicing / PEPPOL | 17,000 | 6.61, 6.65, 9.24 | Reject: duplicate core (see §5) |
| Payroll / HR / payslips | 53,690 | 52.57, 86.45 | Reject: crowded, liability, no judged moat |
| WMS, CMMS, LIMS, construction estimating, claims | 15,300–18,100 each | 6.18–32.16 | Reject: no independent oracle; workflow SaaS, not engines |
| PLC / HMI | 6,870 | 1.62–6.43 | Reject: free/demo incumbents; PLCopen suite gated |
| Localisation (CAT/XLIFF/TM) | 2,470 | 13.75, 5.10 | Reject: soft oracle for the paid part (fuzzy match) |
| Structural / steel design | 3,860 | 5.88–11.71 | Reject: niche paid part 260/mo; sales-led |
| Solar design | 1,580 | 4.17–5.65 | Reject: below 2,000 |
| Video encoding/streaming/QC | 1,230 (+9,900 consumer "live streaming") | 0.87–5.35 | Reject: software-intent core below bar |
| DMARC / email auth | 2,430 | 5.40 | Reject: single engine, not a platform |
| COBOL | 1,000 | 2.66 | Reject: below bar |
| Nutrition / recipe / food-label maker | 1,110 | 4.48–30.23 | Reject: below bar |

Imposition (590/mo) and RIP (2,400/mo) stay in the raw keyword table but are **excluded from the
product and from the paid-intent count**: labels only (Adam, 2 Dec 2026).

## 3. Incumbents and prices (step B)

| Product | Published price | Source | Notes |
|---|---|---|---|
| BarTender On-premises Starter | $199/yr | https://www.bartendersoftware.com/product/pricing | per workstation |
| BarTender On-premises Professional | $299/yr | https://www.bartendersoftware.com/product/pricing | |
| BarTender On-premises Automation | $575/yr | https://www.bartendersoftware.com/product/pricing | REST API, file drop |
| BarTender Cloud Essentials | $390/yr | https://www.bartendersoftware.com/product/pricing | |
| BarTender Cloud Automation | $1,750/yr | https://www.bartendersoftware.com/product/pricing | direct cloud printing |
| BarTender Enterprise (on-prem & cloud) | **unknown — quote only** | https://www.bartendersoftware.com/product/pricing | audit trails, RBAC |
| Loftware NiceLabel Designer Pro, unlimited users, 10 printers | £2,035 excl VAT (£2,442 inc) | https://www.thebarcodewarehouse.co.uk/shop/loftware-nicelabel/designers/NLDPXX010S | retailer listing |
| Loftware NiceLabel Designer Professional, 3 printers, 3-year subscription | $1,275.99 | https://www.cdw.com/product/loftware-nicelabel-designer-professional-subscription-license-3-years/8469199 | CDW listing |
| TEKLYNX LABEL MATRIX | from $370 | https://shop.teklynx.com/products | |
| TEKLYNX LABELVIEW | from $344 | https://shop.teklynx.com/products | |
| TEKLYNX CODESOFT | from $626 | https://shop.teklynx.com/products | |
| TEKLYNX SENTINEL / LABEL ARCHIVE / CENTRAL | **unknown — consult only** | https://www.teklynx.com/en/products/enterprise-label-management-solutions/sentinel | enterprise label management |
| Loftware Spectrum | **unknown — contact sales** | https://www.loftware.com/ | enterprise |
| TraceLink (serialisation/traceability) | **unknown — contact sales** | https://www.tracelink.com/ | per-serial enterprise |
| Axicon 15200 linear + 2D verifier | £4,950 excl VAT | https://amlabels.co.uk/axicon-15200-linear-and-2d-barcode-verifier-html.html | hardware verifier |
| Axicon 15500 linear + 2D verifier | £5,050 excl VAT | https://amlabels.co.uk/axicon-15500-linear-and-2d-barcode-verifier-html.html | hardware verifier |

Read: the design seat is cheap ($299–$626/yr); the money is in **automation, central management,
compliance and traceability**, all quote-only. That is the tier Batchmark attacks, and the design
seat is the free/cheap wedge that gets it found. Verifier hardware at £5k is a second wedge: a
software verifier on a phone/scanner image cannot certify a symbol, but it can catch the failures
that matter before a customer does — and that limitation is stated in the product and the docs.

Pain points that are structural and verifiable from the sources: Windows print-station software
(BarTender/CODESOFT/NiceLabel designer are local Windows applications), printer-count licensing,
and enterprise features (audit trail, RBAC, API) fenced into quote-only editions. Third-party
complaint volume is not quoted here because it was not measured **[INFERENCE]**.

### Free tools buyers already have (and why Batchmark wins anyway)

These are the real competitors at the low end. None removes the paid opportunity, and each one's
limit is the argument for Batchmark.

| Free tool | What it is | Source | Limit Batchmark exploits |
|---|---|---|---|
| ZebraDesigner Essentials | "complimentary" basic barcode label/tag design; Zebra says it "supports all Zebra Link-OS and Link-OS Basic printers" | https://www.zebra.com/us/en/software/printer-software/zebradesigner.html | Zebra-only; basic design; no API/CI, no GS1 validation, no traceability, Windows desktop |
| ZebraDesigner for Developers | free edition to "create label, tag and receipt templates in ZPL" | https://www.zebra.com/us/en/software/printer-software/zebradesigner.html | template authoring only; no browser/API print pipeline, no verification, no batch records |
| GS1 member-organisation barcode tools | GS1 UK supplies a Barcode Image Generator to members under a service contract; GTINs require (paid) membership | https://gs1uk.org/terms-and-conditions/barcode-image-generator (membership: https://gs1uk.org/get-a-barcode) | one image per GTIN; not a template/print/automation system; no multi-printer, no EPCIS |
| Labelary ZPL viewer + free API | free online ZPL viewer and REST renderer; "free for any use, personal or commercial", no key; 3 req/s, 5,000 req/day | https://labelary.com/viewer.html , https://labelary.com/service.html (§3–4) | viewer/renderer only: no design, no printing, no GS1 validation, no traceability, and their own FAQ offers on-prem licensing because the free API has no SLA |
| Avery Design & Print | free online label designer; "Automatically generate QR and Barcodes, serial numbers and batch codes" | https://www.avery.co.uk/software/design-print | consumer/sheet labels, Avery stock, no industrial thermal/ZPL path, no data integration or traceability |
| Canva label templates | free templates with paid Pro tier | https://www.canva.com/labels/templates/ | graphic design, not compliant barcode/GS1 production; no printer language, no API |

Batchmark wins on the four things none of them do together: **cross-printer output** (ZPL/EPL/CPCL
and raster/PDF, not one vendor), **API/CI and browser printing** (no Windows print station),
**GS1 validation with an explanation** (not just an image), and **batch traceability/EPCIS**.
The free tier deliberately matches the free tools where they are strong (designer, ZPL viewer, GS1
checker) and charges for the pipeline.

## 4. Price and free/paid split

Price against the automation/enterprise tier, and keep the entry seat at or below the leader's
equivalent:

| Tier | Price | What it is |
|---|---:|---|
| Free | £0 | Browser designer, 12 symbologies, 25 labels/day, PNG/SVG, ZPL viewer, GS1 AI checker, saved locally |
| Pro | **£229/yr** | All symbologies, templates, CSV/batch printing, ZPL/CPCL/EPL output, verification reports (advisory), 5 printers |
| Team | £1,490/yr | 10 users, REST API, unlimited printers, audit trail, EPCIS 2.0 export, roles, hosted runtime |
| Site | £2,900/yr | On-prem server, SSO, unlimited users/printers, priority support |

Pro is £229, **at or below BarTender Professional ($299/yr ≈ £229 at the Dec 2026 rate)** rather
than above it: a new, unknown entrant does not get a premium over the category leader's seat.
There is no feature argument for charging more at that tier. Team undercuts BarTender Cloud
Automation ($1,750 ≈ £1,380) on judged capability (API + EPCIS + audit trail) at a comparable
price, and Site lands under the quote-only enterprise tier. No UDI/EU-FMD/GxP packs are sold.

Licensing: public repo `Huckcity/batchmark`, engine under **FSL-1.1-MIT** (converts to MIT after
two years), SDK samples MIT, hosted tier closed. Offline Ed25519 licence keys for CLI/desktop
(copy the estate's kiln/Unpane licence pattern), Stripe subscriptions for hosted. Everything
proven in the ALGD Tests sandbox; live objects are Adam's approvals.

## 5. Duplicate check (step D)

Checked after the pick was stated, against `~/.claude/projects/-home-adam/memory/`:

- Grep for `barcode|zpl|gs1|epcis|label|traceab|serialization` returns no product. Hits are
  unrelated (`ci-runners-desktop`, `ghwatch`, `lookout-observability`, `overnight-builds`,
  `rescuepubfiles-ads-test`).
- No estate product owns a symbology encoder/decoder, label document model, printer-language
  interpreter, verifier or EPCIS engine. **70%+ of the core is new.**
- Closed products to avoid by name and scope: **Lotdesk** (closed, no customers; warehouse/lot
  adjacent), **Invisimark** (closed watermarking), **AEC Markup** (closed). Batchmark's name and
  engine share nothing with them.
- **E-invoicing was the runner-up and is rejected on duplication**, despite larger volume:
  the hard core there is an XPath 2.0/Schematron validator, and the estate already ships
  `xmloom` (Rust XSLT 3.0/XPath 3.1/Schematron, public, on crates.io/npm/PyPI) plus `crossfoot`
  (structured-report validation at scale). Reusing them would leave less than 70% new core and
  put the build in the estate's existing lane. Recorded so it is not re-mined.

## 6. Judges and corpus (step C) — named before any code

Every judged metric is local, scripted and independent of our code. Availability checked on this
machine/network on 2026-12-02: Fedora carries `zbar 0.23.95`, `zint 2.15.0`, `zxing-cpp 2.2.1`
(+ `python3-zxing-cpp`), `libdmtx 0.7.8`; `api.labelary.com` answers; `gs1/gs1-syntax-engine`
and `gs1/EPCIS` repositories are reachable.

| # | Component | Independent judge | Metric / target | Status |
|---:|---|---|---|---|
| J1 | Symbology engine (20+ symbologies, encode + decode) | ZXing-C++ 2.2.1, zbar 0.23.95, libdmtx 0.7.8 as independent decoders; zint 2.15.0 as reference encoder | 100% decode on a 25k-render matrix (203/300/600 dpi, rotation, blur, low contrast); symbol area ≤ zint for identical data/EC | judged |
| J2 | GS1 data layer (AIs, check digits, FNC1, Digital Link) | GS1 Barcode Syntax Engine + the official `gs1-syntax-tests` cases | 100% of valid/invalid cases; zero false accepts on malformed input | judged |
| J3 | Label document + layout/render engine | Labelary renders cached from `api.labelary.com` + geometry assertions + decoders on output | ≥99% structural match; 100% of rendered barcodes decode | judged |
| J4 | ZPL II suite (parser, emitter, raster interpreter) | Labelary cached renders of a 500-template corpus; real-world ZPL fixtures | ≥98% pixel agreement at 8 dpmm; 100% statement coverage of the corpus | judged |
| J5 | Print verification (ISO/IEC 15415/15416 grading) | **No independent reference exists in this project.** Calibrated test cards are paid physical artefacts; "within ±1 grade of reference" named no reference | **UNJUDGED.** Ships as advisory labels only; excluded from the scoreboard gate and from every paid claim until a named independent reference is acquired | **unjudged — do not claim** |
| J6 | Serialisation/traceability (SSCC/SGTIN, aggregation, EPCIS 2.0) | GS1 EPCIS 2.0 official schemas + OpenEPCIS test suite | 100% schema validation; event round trip; aggregation invariants | judged |
| J7 | End-to-end | Whole-artifact corpus: real labels and ZPL jobs → import → render → decode → EPCIS event | every artifact passes; this row gates releases | judged |

Corpus plan (gitignored folders, fetch script in the spine): GS1 syntax test cases; GS1 EPCIS
examples; public ZPL files and Labelary outputs; public barcode image sets; generated hostile-input
matrices we own (so CI never needs the network). Fuzz every parser (symbology decoders, ZPL, GS1,
EPCIS) before any public release.

**Labelary terms (checked 2026-12-02):** there is no `/terms.html` (HTTP 404). The API page states
the service "is free for any use, personal or commercial, and requires no sign-up or API key", with
free-plan limits of 3 requests/second and 5,000 requests/day
(https://labelary.com/service.html §4; limits table §3). Benchmark use with cached renders is
therefore permitted within those limits. We cache renders under `corpus/labelary/` (gitignored),
never redistribute Labelary's engine, and do not make Labelary a runtime dependency of the product.

## 7. Component list (the platform)

One data model (`LabelDoc` + `Batch` + `Event`) shared by all components. Owners and milestones
are fixed in `docs/CHARTER.md`; this is the pick-time list with its oracle.

1. `crates/symbology` — 20+ symbologies, exact ISO/IEC encoders, robust decoders (J1)
2. `crates/gs1` — AI grammar, check digits, FNC1, Digital Link, element strings (J2)
3. `crates/labeldoc` — template model, expressions, data binding, layout, raster/PDF/SVG (J3)
4. `crates/zpl` (+ EPL/CPCL) — printer-language parse/emit/interpret (J4)
5. `crates/verify` — grade, decode margin, defect map, report; **advisory only, J5 unjudged**
6. `crates/trace` — serial allocation, aggregation, EPCIS 2.0 (SSCC/SGTIN only; no UDI claims) (J6)
7. `apps/designer` — browser/WASM designer, Tauri desktop shell (J7)
8. `services/api` — hosted runtime, accounts, licence keys, Stripe (J7)
9. `crates/migrate` — ZPL/CSV/legacy template import, replace-an-incumbent path (J4/J7)

## 8. Language choice (big-build §0)

**Rust** for the core: exact integer/bit-level symbol construction, Reed–Solomon, raster work and
a ZPL interpreter are performance- and correctness-sensitive, and one codebase compiles to a CLI,
a native library, a server binary and **WebAssembly** for the zero-install browser designer.
**TypeScript** for the designer/UI and the hosted API edge; **Tauri v2** for the desktop shell.
This is chosen for the product (browser + native + CI), not from habit. `wasm-bindgen` keeps the
same judged engine in the free browser tier.

## 9. Milestones and gates (repeated in CHARTER.md)

- **M1**: spine + symbology + GS1 + labeldoc, CLI and browser designer, free tier live.
  Gate: J1/J2/J3 green on the scoreboard. If J1 is short, cut breadth to the 12 highest-demand
  symbologies and ship, keeping the row honest.
- **M2**: ZPL suite + print service + Pro tier (browser, CSV, API, ZPL output — the first paid
  wedge). Gate: J4 ≥95% pixel agreement; otherwise ship the judged subset and publish the
  unsupported-command list.
- **M3**: traceability (SSCC/SGTIN, aggregation, EPCIS) + Team tier. Gate: J6 100%. J5 is not a
  gate and not a claim; the advisory verifier ships labelled as advisory or not at all.
- **M4**: on-prem/Site tier, migration path, public comparisons, 150k+ LOC, all judged rows green.
- **Post-M3 backlog, not part of this plan's claims:** regulated serialisation packs, UDI, EU-FMD,
  GxP/21 CFR Part 11. Revisit only with a compliance owner and independent validation.

## 10. Why a free clone does not kill it

A web page that draws one Code 128 is a weekend, and ZebraDesigner, Labelary and Avery already
give away the shallow parts. What buyers cannot clone cheaply is the *combination under judgement*:
twenty symbologies that decode under real print conditions, GS1 syntax conformance against the
official cases, a ZPL interpreter that agrees with the printer, an advisory verifier that says
*why* a symbol is weak, and EPCIS events that validate — all in one model, running in a browser
and in CI. The free tier exists to be found (GS1 checker, ZPL viewer, designer); the judged
engines, automation and traceability are paid.
