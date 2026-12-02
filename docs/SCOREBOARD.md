# Scoreboard

Latest run: **2026-12-02T19:24:40Z**

| Judge | Component | Result | Status | Target |
|---|---|---|---|---|
| J1 | Symbology engine | in-spec 65/65; degraded ours 100% vs zint 100%; worst parity delta 0.0pp | PASS | 100% in-spec; degraded parity with zint ±2pp |
| J2 | GS1 data layer | AIs 469/469; valid 493/493; invalid 1719/1719; false accepts 0; reference agreement 2212/2212 | PASS | 100% expected; 0 false accepts |
| J3 | Label document + layout | demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 | PASS | no geometry issues; 100% decode |
| J4 | ZPL II suite | decode agreement 450/500; mean pixel 96.4%; unsupported templates 50 (M2 target not met) | FAIL | ≥98% decode agreement; ≥98% pixel (M2) |
| J5 | Verification (advisory) | UNJUDGED — advisory output only; no independent reference; no paid claim | UNJUDGED | UNJUDGED — no independent reference |
| J6 | Traceability / EPCIS | schema valid; events 1 | PASS | official schema valid |
| J7 | End to end | render_decode=ok, zpl_roundtrip_decode=ok, gs1_valid=ok, epcis_events=ok, verify_advisory=ok | PASS | all steps pass |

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
    "cases": 2212,
    "generated": "2026-12-02T19:15:44Z",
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
  "invalid_rejected": 1719,
  "invalid_total": 1719,
  "miss_count": 0,
  "misses": [],
  "mode": "full",
  "reference_agreement": 2212,
  "reference_total": 2212,
  "skipped": [],
  "stale_reference": 0,
  "uncovered": [],
  "valid_accepted": 493,
  "valid_total": 493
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
  "agreement": 450,
  "mean_pixel_agreement": 0.9636,
  "processed": 500,
  "rows": [
    {
      "golden": [
        "LOT01000"
      ],
      "match": true,
      "ours": [
        "LOT01000"
      ],
      "pixel": 0.9888,
      "template": "label-000.zpl"
    },
    {
      "golden": [
        "LOT01001"
      ],
      "match": true,
      "ours": [
        "LOT01001"
      ],
      "pixel": 0.9872,
      "template": "label-001.zpl"
    },
    {
      "golden": [
        "LOT01002"
      ],
      "match": true,
      "ours": [
        "LOT01002"
      ],
      "pixel": 0.9558,
      "template": "label-002.zpl"
    },
    {
      "golden": [
        "LOT01003"
      ],
      "match": true,
      "ours": [
        "LOT01003"
      ],
      "pixel": 0.9917,
      "template": "label-003.zpl"
    },
    {
      "golden": [
        "LOT01004"
      ],
      "match": true,
      "ours": [
        "LOT01004"
      ],
      "pixel": 0.9604,
      "template": "label-004.zpl"
    },
    {
      "golden": [
        "LOT01005"
      ],
      "match": true,
      "ours": [
        "LOT01005"
      ],
      "pixel": 0.9556,
      "template": "label-005.zpl"
    },
    {
      "golden": [
        "LOT01006"
      ],
      "match": true,
      "ours": [
        "LOT01006"
      ],
      "pixel": 0.9766,
      "template": "label-006.zpl"
    },
    {
      "golden": [
        "LOT01007"
      ],
      "match": true,
      "ours": [
        "LOT01007"
      ],
      "pixel": 0.9618,
      "template": "label-007.zpl"
    },
    {
      "golden": [
        "LOT01008"
      ],
      "match": true,
      "ours": [
        "LOT01008"
      ],
      "pixel": 0.912,
      "template": "label-008.zpl"
    },
    {
      "golden": [
        "009",
        "LOT01009"
      ],
      "match": false,
      "ours": [
        "LOT01009"
      ],
      "pixel": 0.9627,
      "template": "label-009.zpl"
    },
    {
      "golden": [
        "LOT01010"
      ],
      "match": true,
      "ours": [
        "LOT01010"
      ],
      "pixel": 0.9706,
      "template": "label-010.zpl"
    },
    {
      "golden": [
        "LOT01011"
      ],
      "match": true,
      "ours": [
        "LOT01011"
      ],
      "pixel": 0.9706,
      "template": "label-011.zpl"
    },
    {
      "golden": [
        "LOT01012"
      ],
      "match": true,
      "ours": [
        "LOT01012"
      ],
      "pixel": 0.9833,
      "template": "label-012.zpl"
    },
    {
      "golden": [
        "LOT01013"
      ],
      "match": true,
      "ours": [
        "LOT01013"
      ],
      "pixel": 0.9792,
      "template": "label-013.zpl"
    },
    {
      "golden": [
        "LOT01014"
      ],
      "match": true,
      "ours": [
        "LOT01014"
      ],
      "pixel": 0.9358,
      "template": "label-014.zpl"
    },
    {
      "golden": [
        "LOT01015"
      ],
      "match": true,
      "ours": [
        "LOT01015"
      ],
      "pixel": 0.986,
      "template": "label-015.zpl"
    },
    {
      "golden": [
        "LOT01016"
      ],
      "match": true,
      "ours": [
        "LOT01016"
      ],
      "pixel": 0.954,
      "template": "label-016.zpl"
    },
    {
      "golden": [
        "LOT01017"
      ],
      "match": true,
      "ours": [
        "LOT01017"
      ],
      "pixel": 0.9395,
      "template": "label-017.zpl"
    },
    {
      "golden": [
        "LOT01018"
      ],
      "match": true,
      "ours": [
        "LOT01018"
      ],
      "pixel": 0.991,
      "template": "label-018.zpl"
    },
    {
      "golden": [
        "019",
        "LOT01019"
      ],
      "match": false,
      "ours": [
        "LOT01019"
      ],
      "pixel": 0.9536,
      "template": "label-019.zpl"
    },
    {
      "golden": [
        "LOT01020"
      ],
      "match": true,
      "ours": [
        "LOT01020"
      ],
      "pixel": 0.954,
      "template": "label-020.zpl"
    },
    {
      "golden": [
        "LOT01021"
      ],
      "match": true,
      "ours": [
        "LOT01021"
      ],
      "pixel": 0.9901,
      "template": "label-021.zpl"
    },
    {
      "golden": [
        "LOT01022"
      ],
      "match": true,
      "ours": [
        "LOT01022"
      ],
      "pixel": 0.9572,
      "template": "label-022.zpl"
    },
    {
      "golden": [
        "LOT01023"
      ],
      "match": true,
      "ours": [
        "LOT01023"
      ],
      "pixel": 0.9579,
      "template": "label-023.zpl"
    },
    {
      "golden": [
        "LOT01024"
      ],
      "match": true,
      "ours": [
        "LOT01024"
      ],
      "pixel": 0.9824,
      "template": "label-024.zpl"
    },
    "... 475 more"
  ],
  "target_met_m2": false,
  "templates": 500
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
  "document_type": "EPCISDocument",
  "events": 1,
  "schema_errors": []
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

## History

| Run (UTC) | J1 | J2 | J3 | J4 | J5 | J6 | J7 |
|---|---|---|---|---|---|---|---|
| 2026-12-02T18:42:40Z | PASS | PASS | PASS | PASS | FAIL | FAIL | PASS |
| 2026-12-02T18:43:37Z | PASS | PASS | PASS | PASS | UNJUDGED | PASS | PASS |
| 2026-12-02T18:47:42Z | PASS | FAIL | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T18:48:03Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:10:49Z | FAIL | FAIL | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:11:34Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:15:57Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
| 2026-12-02T19:24:40Z | PASS | PASS | PASS | FAIL | UNJUDGED | PASS | PASS |
