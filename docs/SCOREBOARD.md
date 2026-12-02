# Scoreboard

Latest run: **2026-12-02T19:11:34Z**

| Judge | Component | Result | Status | Target |
|---|---|---|---|---|
| J1 | Symbology engine | in-spec 5/5; degraded ours 100% vs zint 100% | PASS | 100% in-spec; degraded parity with zint ±2pp |
| J2 | GS1 data layer | expected 20/20; reference agreement 20/20; false accepts 0 | PASS | 100% expected; 0 false accepts |
| J3 | Label document + layout | demo 2/2; barcodes 12/12; SVG 16/16; fixtures 7/7 | PASS | no geometry issues; 100% decode |
| J4 | ZPL II suite | decode agreement 450/500; mean pixel 96.1%; unsupported templates 50 (M2 target not met) | FAIL | ≥98% decode agreement; ≥98% pixel (M2) |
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
      "degraded_ours": "3/3",
      "degraded_zint": "3/3",
      "in_spec": true,
      "symbology": "code128"
    },
    {
      "data": "ABC-12345",
      "degraded_ours": "3/3",
      "degraded_zint": "3/3",
      "in_spec": true,
      "symbology": "code128"
    },
    {
      "data": "0012345678901234",
      "degraded_ours": "3/3",
      "degraded_zint": "3/3",
      "in_spec": true,
      "symbology": "code128"
    },
    {
      "data": "9781861972712",
      "degraded_ours": "3/3",
      "degraded_zint": "3/3",
      "in_spec": true,
      "symbology": "ean-13"
    },
    {
      "data": "4006381333931",
      "degraded_ours": "3/3",
      "degraded_zint": "3/3",
      "in_spec": true,
      "symbology": "ean-13"
    }
  ],
  "degraded_ours_rate": 1.0,
  "degraded_zint_rate": 1.0,
  "in_spec_ours": 5,
  "in_spec_total": 5,
  "parity_within_2pp": true
}
```

### J2 — GS1 data layer

```json
{
  "cases": [
    {
      "data": "(01)09501101530003",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(01)09501101530003(10)LOT123",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(01)09501101530003(17)270630",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(01)09501101530003(11)261130(10)BATCH7",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(00)106141411234567897",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(01)09501101530003(30)12",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(01)09501101530003(21)SER123",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(8003)0950110153000312",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(01)09501101530003(400)ORDER-42",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(99)123",
      "expected": true,
      "ours": true,
      "reference": true
    },
    {
      "data": "(49)123",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(01)09501101530004",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(01)0950110153000",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(01)0950110153000A",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(01)09501101530003(17)271332",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(10)",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(01)09501101530003(10)ABCDEFGHIJKLMNOPQRSTU",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(00)106141411234567898",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(01)09501101530003(17)261232",
      "expected": false,
      "ours": false,
      "reference": false
    },
    {
      "data": "(410)0950110153000",
      "expected": false,
      "ours": false,
      "reference": false
    }
  ],
  "expected_hits": 20,
  "false_accepts": 0,
  "reference_agreement": 20,
  "total": 20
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
  "mean_pixel_agreement": 0.9608,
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
      "pixel": 0.9887,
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
      "pixel": 0.9843,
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
      "pixel": 0.9526,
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
      "pixel": 0.9889,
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
      "pixel": 0.9579,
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
      "pixel": 0.952,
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
      "pixel": 0.9744,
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
      "pixel": 0.9657,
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
      "pixel": 0.9042,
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
      "pixel": 0.9626,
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
      "pixel": 0.9691,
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
      "pixel": 0.9664,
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
      "pixel": 0.9832,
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
      "pixel": 0.9754,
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
      "pixel": 0.9292,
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
      "pixel": 0.9828,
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
      "pixel": 0.947,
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
      "pixel": 0.9413,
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
      "pixel": 0.9887,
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
      "pixel": 0.9528,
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
      "pixel": 0.951,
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
      "pixel": 0.988,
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
      "pixel": 0.9563,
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
      "pixel": 0.9542,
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
      "pixel": 0.9803,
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
