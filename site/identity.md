# Batchmark — site identity

```identity
accent: "#175c3a print-room verification green — primary actions, active states, and the CHECK DIGIT OK rubber stamp"
ink: "#16191d thermal carbon black; #4a5058 secondary ink; #5a6069 technical meta; #181c20 platen bed and footer"
paper: "#f5f2ea warm unbleached label backing; #ffffff crisp thermal label surface; #ede9df kraft bench inset; #fcfaf3 proof ticket"
type: "Avenir Next / Segoe UI / system sans (upright only) for headings and body; ui-monospace for GTINs, AIs, ZPL, dimensions, prices and micro-labels"
motif: "the thermal platen proof: a dark platen bed with registration crosshairs, holding a few spreadsheet rows and the real case label made from one of them, with a green CHECK DIGIT OK stamp"
voice: "calm print-room plain; complete sentences in the buyer's words; no set-up-and-twist punchlines or two-style payoff headings; verified numbers as proof under the value statement; limitations stated plainly alongside capabilities"
```

This is the identity of the live Batchmark product site (`site/`) and browser designer (`apps/designer/web`). Read it before changing a token, a headline, a layout rule, or a price block.

## Buyer's world

The buyer runs a small manufacturer, a food producer, or a 3PL warehouse shipping into retail. Their day is thermal label stock, Zebra printers, GTINs from a GS1 member organisation, lot numbers, best-before dates, and retail goods-in scanners. Their artefacts are the printed label, the product spreadsheet, and the shipping docket. They have never opened a terminal, so the browser comes first on every page and the command line sits near the bottom.

The site and designer share a daylight print-room palette rather than a dark developer dashboard. In an operations office or packing room, technical specification sheets and thermal labels are read on bright paper stock; dark rubber platens are where the physical label rests for proofing.

## Palette and type

The palette is shared between `site/` and `apps/designer/web`:

- **Warm label backing (`#f5f2ea`) and crisp white surfaces (`#ffffff`)** form the page and control panels, separated by 1px drafting rules (`#d6d1c5`) and high-contrast control borders (`#7d786c`).
- **Thermal platen (`#181c20`)** is reserved for the proof stage holding the printed label and for the site footer.
- **Print-room verification green (`#175c3a`, hover `#10452b`, tint `#e6f1eb`)** is the single accent. It marks primary buttons, active selections, valid GS1 states, and the hero proof stamp. Status is always carried in words alongside colour.
- **Semantic states in the designer:** warning amber (`#7c4a03` on `#fdf3dc`) for non-GS1 Code 128 notices, and vermilion (`#9e2420` on `#fdeceb`) for invalid GTINs or render errors.

Two typefaces only:

- **Sans** (`Avenir Next` / `Segoe UI` / system sans) carries all headings and body copy. Headings are upright bold in a single typographic style — never italicised or colour-split on the second half.
- **Monospace** (`ui-monospace` / `Menlo` / `Consolas`) carries every machine string and technical figure: GTINs, GS1 element strings, AIs, ZPL commands, label dimensions, DPI, prices (`tabular-nums`), and micro-labels.
- The label itself uses its own face, a condensed sans with a marked zero (`crates/labeldoc/fonts`), inside the rendered label only.

Layout rules:

- **No `max-width: NNch` measure caps** on paragraphs, leads, or headings. Line width is controlled purely by the page container (`1180px` on the site, `1460px` in the designer) and CSS grid columns.
- Corners are sharp `2px`; borders are crisp rules rather than soft rounded cards.

## The signature detail: the thermal platen proof

The hero shows the job in one picture: three rows of the sample product list on the dark platen
(`#181c20`), one of them marked wrong in vermilion, and under them the real 100 × 150 mm case label
made from row 2, with the green `CHECK DIGIT OK` rubber stamp. The words beside it are what the
designer says about the wrong row. `tools/site-images.py` makes the label, the designer screenshot
and the share card (`og.png`) from the designer itself, so run it when either changes.

The same platen frames the live preview inside `/designer/`.

## Voice — no set-up-and-twist punchlines

Words the buyer uses: barcode number, lot, best before date, case label, row, spreadsheet, label
printer, depot. Words to explain or leave out of the first screens: GTIN (say "the numbers are called
GTINs" once), ZPL ("the file a Zebra printer reads"), AI, FNC1, element string, symbology, raster.
A problem with a row always names the row, says what is wrong, and says what to do.

Write plain, complete sentences in the buyer's words: what the product does, who it is for, what it costs, and where its scope ends. State limitations and non-availability directly as ordinary facts. Never expose internal build apparatus (repository paths such as `docs/SCOREBOARD.md`, judge IDs such as `J1`–`J6`, milestone labels such as `M1`–`M4`, or "scoreboard run" phrasing) in buyer-facing copy.

Banned copy shapes:

- "X, not Y" (`stops a line, not a meeting`, `label software, not a compliance service`)
- "not X but Y", "X — not Y", "rather than"
- "isn't X. It's Y."
- "No X. Just Y." and clipped negative fragments (`No print meter.`, `No checkout yet.`, `No regulated pharma.`, `Not yet.`)
- Two-beat punchline fragments (`One annual price. No print meter.`, `Open the designer. Nothing to install.`)
- Headings whose second half switches to italic or the accent colour as a payoff (`The label your buyer scans, *checked before it prints*.`, `Label *designer*`, `What is judged, *and what is not*.`)

### Do / don't pairs from real Batchmark strings

| # | We say | We don't say |
|---|---|---|
| 1 | "Print a barcode label for every row of your product spreadsheet" | "The label your buyer scans, *checked before it prints*." |
| 2 | "Find the mistakes before the depot does" | "A wrong label stops a line, *not a meeting*." |
| 3 | "Test results for the current version" | "What is judged, *and what is not*." |
| 4 | "Check your list for free and print all of it with Pro" | "One annual price. *No print meter.*" |
| 5 | "Load your spreadsheet" | "Open the designer. *Nothing to install.*" |
| 6 | "Label designer" | "Label *designer*" |
| 7 | "Two larger plans are planned and cannot be bought yet." | "Not on sale yet. No checkout yet." |
| 8 | "Batchmark is for food, general goods and logistics. It has not been validated for medicines or medical devices." | "No regulated pharma." |
| 9 | "Labels from a 26-row test spreadsheet read back correctly by a separate barcode reader" | "published scoreboard run · 2026-12-02 · full output in `docs/SCOREBOARD.md`" |
| 10 | "Batchmark is label software. It is not a compliance service." | "Batchmark is label software, not a compliance service." |
| 11 | "It works in your web browser, with nothing to install and no account to set up. Your files stay on your computer." | "No account, no upload, no queue." |
| 12 | "Batchmark does not grade printed labels. Its print quality figures are a guide only." | "No. It measures symbol quality on an advisory basis... behind the J5 metrics." |

## Other rules

- **No third-party assets.** System fonts only, zero analytics, zero cookies on the static site, no stock photography, no icon library, no emoji.
- **No invented proof.** Zero customer logos, testimonials, badges, or review counts. Every number quoted on the page comes directly from `docs/SCOREBOARD.md`: 57 of 57 labels from a 26-row spreadsheet, 13 of 13 formats, 469 GS1 fields, 2,832 of 2,832 GS1 strings, 0 wrong ones let through. The 500 ZPL templates in J4 judge the ZPL reader against Labelary, so never quote them as printer output. The figures sit below the explanation of what the product does. Print quality verification is always described as advisory only.
- **Copy-lint gate.** Every page in `site/` and the designer (`apps/designer/web`) must pass `~/.agents/skills/tools/copy-lint.sh --file <rendered html>` and manual copy review; J8 enforces this in `bench/judges/designer/run.py`.

## Evidence — verified on live design

Contrast ratios computed directly from the CSS palette tokens:

| Pair | Ratio |
|---|---|
| Primary ink `#16191d` on warm ground `#f5f2ea` | 15.76:1 |
| Primary ink `#16191d` on white surface `#ffffff` | 17.63:1 |
| Secondary ink `#4a5058` on warm ground `#f5f2ea` | 7.28:1 |
| Secondary ink `#4a5058` on inset `#ede9df` | 6.72:1 |
| Tertiary meta `#5a6069` on warm ground `#f5f2ea` | 5.67:1 |
| Tertiary meta `#5a6069` on inset `#ede9df` | 5.23:1 |
| Verification green `#175c3a` on white `#ffffff` | 7.99:1 |
| White `#ffffff` on verification green `#175c3a` | 7.99:1 |
| Platen text `#f0ede6` on platen `#181c20` | 14.65:1 |
| Platen muted `#b5bcc6` on platen `#181c20` | 8.95:1 |
| Ticket ink `#16191d` on ticket `#fcfaf3` | 16.88:1 |
| Ticket stamp `#175c3a` on ticket `#fcfaf3` | 7.65:1 |
| Warning `#7c4a03` on warning wash `#fdf3dc` | 6.71:1 |
| Error `#9e2420` on error wash `#fdeceb` | 6.74:1 |
| Control border `#7d786c` on white `#ffffff` | 4.40:1 |
| **Measured minimum across all text pairs** | **5.23:1** |

Live checkout and pricing:

- Prices on page: `£0` (Free), `£229` (Pro), `£1,490` (Team — not on sale yet), `£2,900` (Site — not on sale yet).
- Live Stripe buy link for Pro: `https://buy.stripe.com/28E7sMdW46Jrdkd5PT9fW0X`.
- Live URLs: `https://batchmark.dev/` and `https://batchmark.dev/designer/`.
