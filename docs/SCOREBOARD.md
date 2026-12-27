# Scoreboard

Latest run: **2026-12-27T12:03:51Z**

| Judge | Component | Result | Status | Target |
|---|---|---|---|---|
| J1 | Symbology engine | in-spec 65/65; degraded ours 100% vs zint 100%; worst parity delta 0.0pp | PASS | 100% in-spec; degraded parity with zint ±2pp |
| J2 | GS1 data layer | AIs 469/469; valid 861/861; invalid 1971/1971; false accepts 0; reference agreement 2832/2832 | PASS | 100% expected; 0 false accepts |
| J3 | Label document + layout | demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 | PASS | no geometry issues; 100% decode |
| J4 | ZPL II suite | decode agreement 500/500; mean pixel 98.2%; unsupported commands none (M2 target met) | PASS | ≥98% decode agreement; ≥98% pixel (M2) |
| J5 | Verification (advisory) | UNJUDGED — advisory output only; no independent reference; no paid claim | UNJUDGED | UNJUDGED — no independent reference |
| J6 | Traceability / EPCIS | examples 47/47 (full); generated 5/5 kinds (5 events); failures 0 | PASS | official schema valid |
| J7 | End to end | render_decode=ok, zpl_roundtrip_decode=ok, gs1_valid=ok, epcis_events=ok, verify_advisory=ok | PASS | all steps pass |
| J8 | Designer, one label | 61/61 checks · full: 4 symbologies, CSV, SVG/ZPL, error state | PASS | every check: proofs, PNG, SVG and ZPL decode; GS1 check; CSV; copy-lint; 380px |
| J9 | Designer, a whole spreadsheet | 53/53 checks · 57 labels printed from a 26-row workbook, every barcode read back from PDF and ZPL · 13 formats | PASS | every label read back from PDF and ZPL; bad rows named; keys; 13 formats; 5,000 rows |

## Details

### J1 — Symbology engine

```json
{
  "cases": [
    {
      "data": "LOT123",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code128"
    },
    {
      "data": "ABC-12345",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code128"
    },
    {
      "data": "0012345678901234",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code128"
    },
    {
      "data": "Shipment-2026-12-02",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code128"
    },
    {
      "data": "A1B2C3D4",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code128"
    },
    {
      "data": "[01]12345678901231",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "gs1-128"
    },
    {
      "data": "[01]01234567890128",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "gs1-128"
    },
    {
      "data": "[01]12345678901231[10]ABC123",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "gs1-128"
    },
    {
      "data": "[01]12345678901231[21]SERIAL9",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "gs1-128"
    },
    {
      "data": "[01]12345678901231[17]261231",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "gs1-128"
    },
    {
      "data": "LOT123",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code39"
    },
    {
      "data": "ABC-12345",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code39"
    },
    {
      "data": "CODE39",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code39"
    },
    {
      "data": "1234567890",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code39"
    },
    {
      "data": "A-1.2/3+4",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code39"
    },
    {
      "data": "LOT123",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code93"
    },
    {
      "data": "ABC-12345",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code93"
    },
    {
      "data": "CODE93",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code93"
    },
    {
      "data": "1234567890",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code93"
    },
    {
      "data": "A1B2C3",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "code93"
    },
    {
      "data": "12345678",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "itf"
    },
    {
      "data": "123456789012",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "itf"
    },
    {
      "data": "00000000",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "itf"
    },
    {
      "data": "9876543210",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "itf"
    },
    {
      "data": "1234567890",
      "degraded_ours": 3,
      "degraded_total": 3,
      "degraded_zint": 3,
      "in_spec": true,
      "symbology": "itf"
    },
    "... 40 more"
  ],
  "degraded_ours_rate": 1.0,
  "degraded_zint_rate": 1.0,
  "errors": [],
  "in_spec_ours": 65,
  "in_spec_total": 65,
  "mode": "full",
  "parity_within_2pp": true,
  "supported": [
    "code128",
    "gs1-128",
    "code39",
    "code93",
    "itf",
    "itf-14",
    "ean-13",
    "ean-8",
    "upc-a",
    "upc-e",
    "codabar",
    "qr",
    "data-matrix"
  ],
  "symbologies": [
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "code128"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "gs1-128"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "code39"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "code93"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "itf"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "itf-14"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "ean-13"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "ean-8"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "upc-a"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "upc-e"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "codabar"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "qr"
    },
    {
      "degraded_ours": "15/15",
      "degraded_ours_rate": 1.0,
      "degraded_zint": "15/15",
      "degraded_zint_rate": 1.0,
      "in_spec": "5/5",
      "in_spec_rate": 1.0,
      "parity_delta_pp": 0.0,
      "parity_ok": true,
      "symbology": "data-matrix"
    }
  ]
}
```

### J2 — GS1 data layer

```json
{
  "advisory_only": [
    "00",
    "01",
    "02",
    "03",
    "253",
    "255",
    "401",
    "402",
    "410",
    "411",
    "412",
    "413",
    "414",
    "415",
    "416",
    "417",
    "7023",
    "8003",
    "8004",
    "8010",
    "8017",
    "8018"
  ],
  "ais_covered": 469,
  "ais_supported": 469,
  "canonical_mismatches": 0,
  "corpus": {
    "cases": 2832,
    "generated": "2026-12-27T11:16:47Z",
    "path": "corpus/gs1/cases.json"
  },
  "digital_link_checked": 23,
  "digital_link_mismatches": 0,
  "digital_link_samples": [],
  "excluded": [
    "3910",
    "3911",
    "3912",
    "3913",
    "3914",
    "3915",
    "3916",
    "3917",
    "3918",
    "3919",
    "3930",
    "3931",
    "3932",
    "3933",
    "3934",
    "3935",
    "3936",
    "3937",
    "3938",
    "3939",
    "421",
    "422",
    "423",
    "424",
    "425",
    "... 47 more"
  ],
  "excluded_count": 72,
  "false_accept_samples": [],
  "false_accepts": 0,
  "invalid_rejected": 1971,
  "invalid_total": 1971,
  "miss_count": 0,
  "misses": [],
  "mode": "full",
  "reference_agreement": 2832,
  "reference_total": 2832,
  "skipped": [],
  "stale_reference": 0,
  "uncovered": [],
  "valid_accepted": 861,
  "valid_total": 861
}
```

### J3 — Label document + layout

```json
{
  "barcodes": {
    "decoded": 12,
    "expected": 12
  },
  "demo": [
    {
      "decoded": [
        "LOT123"
      ],
      "dpi": 203,
      "issues": [],
      "items": 3,
      "svg_ok": true
    },
    {
      "decoded": [
        "LOT123"
      ],
      "dpi": 300,
      "issues": [],
      "items": 3,
      "svg_ok": true
    }
  ],
  "fixtures": [
    {
      "counts": {
        "Text": 3
      },
      "decoded": [],
      "diagnostics": [],
      "dpi": 203,
      "fixture": "text",
      "issues": [],
      "items": 3,
      "svg_ok": true
    },
    {
      "counts": {
        "Text": 3
      },
      "decoded": [],
      "diagnostics": [],
      "dpi": 300,
      "fixture": "text",
      "issues": [],
      "items": 3,
      "svg_ok": true
    },
    {
      "counts": {
        "Symbol": 2
      },
      "decoded": [
        "9781861972712",
        "ABC-12345"
      ],
      "diagnostics": [],
      "dpi": 203,
      "fixture": "barcode",
      "issues": [],
      "items": 2,
      "svg_ok": true
    },
    {
      "counts": {
        "Symbol": 2
      },
      "decoded": [
        "9781861972712",
        "ABC-12345"
      ],
      "diagnostics": [],
      "dpi": 300,
      "fixture": "barcode",
      "issues": [],
      "items": 2,
      "svg_ok": true
    },
    {
      "counts": {
        "Shape": 10,
        "Text": 15
      },
      "decoded": [],
      "diagnostics": [],
      "dpi": 203,
      "fixture": "table",
      "issues": [],
      "items": 25,
      "svg_ok": true
    },
    {
      "counts": {
        "Shape": 10,
        "Text": 15
      },
      "decoded": [],
      "diagnostics": [],
      "dpi": 300,
      "fixture": "table",
      "issues": [],
      "items": 25,
      "svg_ok": true
    },
    {
      "counts": {
        "Text": 6
      },
      "decoded": [],
      "diagnostics": [],
      "dpi": 203,
      "fixture": "repeat",
      "issues": [],
      "items": 6,
      "svg_ok": true
    },
    {
      "counts": {
        "Text": 6
      },
      "decoded": [],
      "diagnostics": [],
      "dpi": 300,
      "fixture": "repeat",
      "issues": [],
      "items": 6,
      "svg_ok": true
    },
    {
      "counts": {
        "Image": 3
      },
      "decoded": [],
      "diagnostics": [],
      "dpi": 203,
      "fixture": "image",
      "issues": [],
      "items": 3,
      "svg_ok": true
    },
    {
      "counts": {
        "Image": 3
      },
      "decoded": [],
      "diagnostics": [],
      "dpi": 300,
      "fixture": "image",
      "issues": [],
      "items": 3,
      "svg_ok": true
    },
    {
      "counts": {
        "Symbol": 3,
        "Text": 3
      },
      "decoded": [
        "ROT180",
        "ROT270",
        "ROT90"
      ],
      "diagnostics": [],
      "dpi": 203,
      "fixture": "rotation",
      "issues": [],
      "items": 6,
      "svg_ok": true
    },
    {
      "counts": {
        "Symbol": 3,
        "Text": 3
      },
      "decoded": [
        "ROT180",
        "ROT270",
        "ROT90"
      ],
      "diagnostics": [],
      "dpi": 300,
      "fixture": "rotation",
      "issues": [],
      "items": 6,
      "svg_ok": true
    },
    {
      "counts": {
        "Text": 1
      },
      "decoded": [],
      "diagnostics": [
        "labeldoc.image.url",
        "labeldoc.repeat.count"
      ],
      "dpi": 203,
      "fixture": "unsupported",
      "issues": [],
      "items": 1,
      "svg_ok": true
    },
    {
      "counts": {
        "Text": 1
      },
      "decoded": [],
      "diagnostics": [
        "labeldoc.image.url",
        "labeldoc.repeat.count"
      ],
      "dpi": 300,
      "fixture": "unsupported",
      "issues": [],
      "items": 1,
      "svg_ok": true
    }
  ],
  "issues": [],
  "mode": "full"
}
```

### J4 — ZPL II suite

```json
{
  "agreement": 500,
  "diagnostics_total": 50,
  "mean_pixel_agreement": 0.9822,
  "partial_commands": {},
  "processed": 500,
  "rows": [
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01000"
      ],
      "ours": [
        "LOT01000"
      ],
      "pixel": 0.9944,
      "template": "label-000.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01001"
      ],
      "ours": [
        "LOT01001"
      ],
      "pixel": 0.9936,
      "template": "label-001.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01002"
      ],
      "ours": [
        "LOT01002"
      ],
      "pixel": 0.9808,
      "template": "label-002.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01003"
      ],
      "ours": [
        "LOT01003"
      ],
      "pixel": 0.9931,
      "template": "label-003.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01004"
      ],
      "ours": [
        "LOT01004"
      ],
      "pixel": 0.9799,
      "template": "label-004.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01005"
      ],
      "ours": [
        "LOT01005"
      ],
      "pixel": 0.9823,
      "template": "label-005.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01006"
      ],
      "ours": [
        "LOT01006"
      ],
      "pixel": 0.9877,
      "template": "label-006.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01007"
      ],
      "ours": [
        "LOT01007"
      ],
      "pixel": 0.9811,
      "template": "label-007.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01008"
      ],
      "ours": [
        "LOT01008"
      ],
      "pixel": 0.9617,
      "template": "label-008.zpl"
    },
    {
      "decode": true,
      "diagnostics": [
        "zpl.info.BQ"
      ],
      "golden": [
        "009",
        "LOT01009"
      ],
      "ours": [
        "009",
        "LOT01009"
      ],
      "pixel": 0.9814,
      "template": "label-009.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01010"
      ],
      "ours": [
        "LOT01010"
      ],
      "pixel": 0.9865,
      "template": "label-010.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01011"
      ],
      "ours": [
        "LOT01011"
      ],
      "pixel": 0.9856,
      "template": "label-011.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01012"
      ],
      "ours": [
        "LOT01012"
      ],
      "pixel": 0.9931,
      "template": "label-012.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01013"
      ],
      "ours": [
        "LOT01013"
      ],
      "pixel": 0.9903,
      "template": "label-013.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01014"
      ],
      "ours": [
        "LOT01014"
      ],
      "pixel": 0.9701,
      "template": "label-014.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01015"
      ],
      "ours": [
        "LOT01015"
      ],
      "pixel": 0.9915,
      "template": "label-015.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01016"
      ],
      "ours": [
        "LOT01016"
      ],
      "pixel": 0.9812,
      "template": "label-016.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01017"
      ],
      "ours": [
        "LOT01017"
      ],
      "pixel": 0.9742,
      "template": "label-017.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01018"
      ],
      "ours": [
        "LOT01018"
      ],
      "pixel": 0.9943,
      "template": "label-018.zpl"
    },
    {
      "decode": true,
      "diagnostics": [
        "zpl.info.BQ"
      ],
      "golden": [
        "019",
        "LOT01019"
      ],
      "ours": [
        "019",
        "LOT01019"
      ],
      "pixel": 0.972,
      "template": "label-019.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01020"
      ],
      "ours": [
        "LOT01020"
      ],
      "pixel": 0.9793,
      "template": "label-020.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01021"
      ],
      "ours": [
        "LOT01021"
      ],
      "pixel": 0.9938,
      "template": "label-021.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01022"
      ],
      "ours": [
        "LOT01022"
      ],
      "pixel": 0.9831,
      "template": "label-022.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01023"
      ],
      "ours": [
        "LOT01023"
      ],
      "pixel": 0.9796,
      "template": "label-023.zpl"
    },
    {
      "decode": true,
      "diagnostics": [],
      "golden": [
        "LOT01024"
      ],
      "ours": [
        "LOT01024"
      ],
      "pixel": 0.9863,
      "template": "label-024.zpl"
    },
    "... 475 more"
  ],
  "target_met_m2": true,
  "templates": 500,
  "unsupported_commands": {}
}
```

### J5 — Verification (advisory)

```json
{
  "advisory": true,
  "metrics": [
    {
      "measured": 1.0,
      "name": "SymbolContrast",
      "score": 40,
      "unit": "ratio"
    },
    {
      "measured": 0.0,
      "name": "MinimumReflectance",
      "score": 0,
      "unit": "level"
    },
    {
      "measured": 0.06067545924433983,
      "name": "Modulation",
      "score": 2,
      "unit": "ink-ratio"
    }
  ],
  "note": "excluded from gates and public claims until a named independent reference exists",
  "overall_tenths": 40
}
```

### J6 — Traceability / EPCIS

```json
{
  "cli": {
    "checked": true,
    "counts": {
      "ObjectEvent": 1
    },
    "events": 1
  },
  "examples": {
    "available": 47,
    "counts_by_type": {
      "AggregationEvent": 4,
      "AssociationEvent": 10,
      "ObjectEvent": 32,
      "TransactionEvent": 4,
      "TransformationEvent": 6
    },
    "selected": 47,
    "validated": 47,
    "wrapped_bare_events": 0
  },
  "failures": [],
  "generated": {
    "counts": {
      "AggregationEvent": 1,
      "AssociationEvent": 1,
      "ObjectEvent": 1,
      "TransactionEvent": 1,
      "TransformationEvent": 1
    },
    "kinds": [
      "ObjectEvent",
      "AggregationEvent",
      "TransactionEvent",
      "TransformationEvent",
      "AssociationEvent"
    ]
  },
  "mode": "full"
}
```

### J7 — End to end

```json
{
  "steps": {
    "epcis_events": true,
    "gs1_valid": true,
    "render_decode": true,
    "verify_advisory": true,
    "zpl_roundtrip_decode": true
  }
}
```

### J8 — Designer, one label

```json
{
  "barcodes": {
    "code128": [
      {
        "bytes": "09501101530003",
        "format": "Code 128",
        "symbology": "]C0",
        "text": "09501101530003"
      }
    ],
    "data_matrix": [
      {
        "bytes": "01095011015300031727013110LOT-77A",
        "format": "Data Matrix",
        "symbology": "]d2",
        "text": "(01)09501101530003(17)270131(10)LOT-77A"
      }
    ],
    "default": [
      {
        "bytes": "01095011015300031727013110LOT-77A",
        "format": "Code 128",
        "symbology": "]C1",
        "text": "(01)09501101530003(17)270131(10)LOT-77A"
      }
    ],
    "gs1_128": [
      {
        "bytes": "01095011015300031727013110LOT-77A",
        "format": "Code 128",
        "symbology": "]C1",
        "text": "(01)09501101530003(17)270131(10)LOT-77A"
      }
    ],
    "qr": [
      {
        "bytes": "01095011015300031727013110LOT-77A",
        "format": "QR Code",
        "symbology": "]Q3",
        "text": "(01)09501101530003(17)270131(10)LOT-77A"
      }
    ]
  },
  "checks": [
    {
      "detail": "Batchmark Designer: barcode labels from a spreadsheet",
      "name": "page-title",
      "pass": true
    },
    {
      "detail": "Label designer",
      "name": "heading-renders",
      "pass": true
    },
    {
      "detail": "Blank stock",
      "name": "empty-state",
      "pass": true
    },
    {
      "detail": "ready",
      "name": "engine-ready",
      "pass": true
    },
    {
      "detail": "0px",
      "name": "no-overflow-desktop-empty",
      "pass": true
    },
    {
      "detail": "70 \u00d7 45 mm \u00b7 300 dpi",
      "name": "preview-renders",
      "pass": true
    },
    {
      "detail": "70 \u00d7 45 mm \u00b7 300 dpi",
      "name": "preview-meta",
      "pass": true
    },
    {
      "detail": "Landscape \u00b7 70 \u00d7 45 mm \u00b7 300 dpi",
      "name": "orientation-default-matches-stock",
      "pass": true
    },
    {
      "detail": "0px",
      "name": "no-overflow-desktop-filled",
      "pass": true
    },
    {
      "detail": "gs1-128",
      "name": "default-symbology-gs1-128",
      "pass": true
    },
    {
      "detail": "GS1-128 is GS1 by definition",
      "name": "default-warning-hidden",
      "pass": true
    },
    {
      "detail": "[{'format': 'Code 128', 'text': '(01)09501101530003(17)270131(10)LOT-77A', 'bytes': '01095011015300031727013110LOT-77A', 'symbology': ']C1'}]",
      "name": "default-gs1-payload",
      "pass": true
    },
    {
      "detail": "{'position': 'sticky', 'stageTop': 347.453125, 'controlsTop': 347.453125, 'scrollY': 0}",
      "name": "preview-sticky-top-aligned",
      "pass": true
    },
    {
      "detail": "{'width': 40, 'height': 40, 'expiry': 40, 'copies': 40}",
      "name": "input-heights-equal",
      "pass": true
    },
    {
      "detail": "{'widthHeight': 0.0, 'expiryCopies': 0.0}",
      "name": "input-baselines-aligned",
      "pass": true
    },
    {
      "detail": "{'gap': 12.0}",
      "name": "batch-dropzone-no-overlap",
      "pass": true
    },
    {
      "detail": "70 \u00d7 45 mm \u00b7 300 dpi",
      "name": "one-label-kept-between-views",
      "pass": true
    },
    {
      "detail": "This Code 128 barcode holds the number only. A retailer that asks for a GS1 barcode needs the lot and date in it as well. Choose GS1-128 for those.",
      "name": "code128-warning-visible",
      "pass": true
    },
    {
      "detail": "[{'format': 'Code 128', 'text': '09501101530003', 'bytes': '09501101530003', 'symbology': ']C0'}]",
      "name": "code128-decode",
      "pass": true
    },
    {
      "detail": "GS1-128 selected",
      "name": "code128-warning-clears",
      "pass": true
    },
    {
      "detail": "[{'format': 'Code 128', 'text': '(01)09501101530003(10)LOT-77A(17)270131', 'bytes': '010950110153000310LOT-77A\\x1d17270131', 'symbology': ']C1'}]",
      "name": "gs1-typed-separator",
      "pass": true
    },
    {
      "detail": "(01) / 09501101530003 / Barcode number / (10) / LOT-77A / Lot / (17) / 270131 / Use by",
      "name": "gs1-valid",
      "pass": true
    },
    {
      "detail": "(01) / 09501101530004 / Barcode number / (10) / Lot / The check digit of the barcode number is wrong. For these digits the last one should be 3. / The lot number is 0 characters long. GS1 allows 20.",
      "name": "gs1-invalid",
      "pass": true
    },
    {
      "detail": "(01)09501101530003(17)270131(10)LOT-77A",
      "name": "gs1-sync-from-fields",
      "pass": true
    },
    {
      "detail": "[]",
      "name": "copy-no-internal-strings",
      "pass": true
    },
    "... 36 more"
  ],
  "console_errors": [],
  "mode": "full",
  "screenshots": {
    "default_preview": "apps/designer/screenshots/preview-default.png",
    "desktop": "apps/designer/screenshots/desktop.png",
    "download_png": "apps/designer/screenshots/download.png",
    "empty_desktop": "apps/designer/screenshots/empty-desktop.png",
    "error_state": "apps/designer/screenshots/error-state.png",
    "mobile_380": "apps/designer/screenshots/mobile-380.png"
  }
}
```

### J9 — Designer, a whole spreadsheet

```json
{
  "bar_mm": 0.614,
  "checks": [
    {
      "detail": "",
      "name": "shipped-build-has-no-test-key",
      "pass": true
    },
    {
      "detail": "",
      "name": "workbook-opens-on-the-product-sheet",
      "pass": true
    },
    {
      "detail": "",
      "name": "title-row-is-skipped",
      "pass": true
    },
    {
      "detail": "{'product': 'Product', 'code': 'Case GTIN', 'lot': 'Lot no.', 'date': 'Best before end', 'copies': 'Cases'}",
      "name": "columns-are-matched",
      "pass": true
    },
    {
      "detail": "(20, 5, 57)",
      "name": "counts",
      "pass": true
    },
    {
      "detail": "[12, 16, 17, 22, 26]",
      "name": "bad-rows-are-named",
      "pass": true
    },
    {
      "detail": "{12: 'Row 12\\nTomato Chutney. The lot number C 0915 has a space in it, which a GS1 barcode cannot hold. Use letters, digits and marks such as - . /', 16: 'Row 16\\nHoney Mustard Dressing. The barcode number 9501101531310 is not a real GTIN: its last digit should be 4. A digit is wrong or two are swapped, so check it against your product list.', 17: 'Row 17\\nBeetroot Dressing. There is no best before date in this row.', 22: 'Row 22\\nPickled Beetroot. Excel has turned this lot number into a date (2027-03-07). Format the column as text, type the lot number again and save the file.', 26: 'Row 26\\nT",
      "name": "bad-rows-say-what-is-wrong",
      "pass": true
    },
    {
      "detail": "",
      "name": "problems-are-in-plain-words",
      "pass": true
    },
    {
      "detail": "Fix the rows above in your spreadsheet and load it again, or tick the box to leave them out.",
      "name": "nothing-downloads-until-bad-rows-are-dealt-with",
      "pass": true
    },
    {
      "detail": "",
      "name": "a-bad-row-shows-no-label",
      "pass": true
    },
    {
      "detail": "labels-products-3.pdf: 3",
      "name": "free-pdf-has-three-labels",
      "pass": true
    },
    {
      "detail": "[(100.0, 150.0)]",
      "name": "free-pdf-is-label-size",
      "pass": true
    },
    {
      "detail": "[]",
      "name": "free-pdf-reads-back",
      "pass": true
    },
    {
      "detail": "[]",
      "name": "free-zpl-reads-back",
      "pass": true
    },
    {
      "detail": "Print all 57 labels with Pro\n\nYou can check a whole spreadsheet and download its first three labels without a key, to try them on your printer. A Pro licence key puts every row in one file, prints as many copies of each as the spreadsheet asks for, and adds nine more barcode formats. It costs \u00a3229 a year.\n\nBuy a Pro key\nI have a key",
      "name": "offer-gives-price-and-count",
      "pass": true
    },
    {
      "detail": "",
      "name": "offer-links-to-checkout",
      "pass": true
    },
    {
      "detail": "ITF-14 labels need a Pro licence key. GS1-128, Code 128, QR and Data Matrix are free to try.",
      "name": "extra-formats-wait-for-a-key",
      "pass": true
    },
    {
      "detail": "That is not a Batchmark licence key. Keys start with BMK1.",
      "name": "refuses-not-a-key",
      "pass": true
    },
    {
      "detail": "The key is damaged. Copy it again in full.",
      "name": "refuses-damaged-key",
      "pass": true
    },
    {
      "detail": "That key does not check out. Copy it again in full.",
      "name": "refuses-key-from-someone-else",
      "pass": true
    },
    {
      "detail": "That key does not check out. Copy it again in full.",
      "name": "refuses-altered-key",
      "pass": true
    },
    {
      "detail": "That key does not check out. Copy it again in full.",
      "name": "refuses-test-key-in-shipped-build",
      "pass": true
    },
    {
      "detail": "That key does not check out. Copy it again in full.",
      "name": "refuses-test-key-with-expiry-in-shipped-build",
      "pass": true
    },
    {
      "detail": "0",
      "name": "fits-1440px",
      "pass": true
    },
    {
      "detail": "0",
      "name": "fits-390px",
      "pass": true
    },
    "... 28 more"
  ],
  "labels": 57,
  "long_list": {
    "check_s": 0.7,
    "pdf_mb": 28.1,
    "pdf_s": 14.4,
    "zpl_mb": 97.3,
    "zpl_s": 31.6
  },
  "mode": "full",
  "zpl_rows": 20
}
```

## History

| Run (UTC) | J1 | J2 | J3 | J4 | J5 | J6 | J7 | J8 | J9 |
|---|---|---|---|---|---|---|---|---|---|
| 2026-12-02T18:42:40Z | PASS | PASS | PASS | PASS | FAIL | FAIL | PASS |
| 2026-12-02T18:43:37Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS |
| 2026-12-02T18:47:42Z | PASS | FAIL | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T18:48:03Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:10:49Z | FAIL | FAIL | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:11:34Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:15:57Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:24:40Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:38:54Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:57:44Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS |
| 2026-12-02T20:21:56Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS |
| 2026-12-02T20:22:48Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS |
| 2026-12-02T20:35:35Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS |
| 2026-12-02T20:37:18Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS |
| 2026-12-02T20:57:28Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS |
| 2026-12-02T22:15:35Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS |
| 2026-12-02T22:28:51Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS |
| 2026-12-27T11:51:52Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS | PASS |
| 2026-12-27T12:03:51Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS | PASS | PASS |
