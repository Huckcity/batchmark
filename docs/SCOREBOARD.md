# Scoreboard

Latest run: **2026-12-02T18:48:03Z**

| Judge | Component | Result | Status | Target |
|---|---|---|---|---|
| J1 | Symbology engine | in-spec 5/5; degraded ours 100% vs zint 100% | PASS | 100% in-spec; degraded parity with zint ±2pp |
| J2 | GS1 data layer | expected 20/20; reference agreement 20/20; false accepts 0 | PASS | 100% expected; 0 false accepts |
| J3 | Label document + layout | 203dpi ok; 300dpi ok | PASS | no geometry issues; 100% decode |
| J4 | ZPL II suite | decode agreement 35/40; mean pixel 96.3%; unsupported templates 5 (M2 target not met) | FAIL | ≥98% decode agreement; ≥98% pixel (M2) |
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
      "symbology": "ean13"
    },
    {
      "data": "4006381333931",
      "degraded_ours": "3/3",
      "degraded_zint": "3/3",
      "in_spec": true,
      "symbology": "ean13"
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
  "results": [
    {
      "decoded": [
        "LOT123"
      ],
      "dpi": 203,
      "issues": [],
      "items": 3,
      "symbols": 1,
      "texts": 1
    },
    {
      "decoded": [
        "LOT123"
      ],
      "dpi": 300,
      "issues": [],
      "items": 3,
      "symbols": 1,
      "texts": 1
    }
  ]
}
```

### J4 — ZPL II suite

```json
{
  "agreement": 35,
  "mean_pixel_agreement": 0.9629,
  "processed": 40,
  "rows": [
    {
      "golden": [
        "LOT1000"
      ],
      "match": true,
      "ours": [
        "LOT1000"
      ],
      "pixel": 0.9866,
      "template": "label-00.zpl"
    },
    {
      "golden": [
        "LOT1001"
      ],
      "match": true,
      "ours": [
        "LOT1001"
      ],
      "pixel": 0.9773,
      "template": "label-01.zpl"
    },
    {
      "golden": [
        "LOT1002"
      ],
      "match": true,
      "ours": [
        "LOT1002"
      ],
      "pixel": 0.9381,
      "template": "label-02.zpl"
    },
    {
      "golden": [
        "LOT1003"
      ],
      "match": true,
      "ours": [
        "LOT1003"
      ],
      "pixel": 0.9815,
      "template": "label-03.zpl"
    },
    {
      "golden": [
        "LOT1004"
      ],
      "match": true,
      "ours": [
        "LOT1004"
      ],
      "pixel": 0.95,
      "template": "label-04.zpl"
    },
    {
      "golden": [
        "LOT1005"
      ],
      "match": true,
      "ours": [
        "LOT1005"
      ],
      "pixel": 0.9701,
      "template": "label-05.zpl"
    },
    {
      "golden": [
        "LOT1006"
      ],
      "match": true,
      "ours": [
        "LOT1006"
      ],
      "pixel": 0.9807,
      "template": "label-06.zpl"
    },
    {
      "golden": [
        "007",
        "LOT1007"
      ],
      "match": false,
      "ours": [
        "LOT1007"
      ],
      "pixel": 0.9462,
      "template": "label-07.zpl"
    },
    {
      "golden": [
        "LOT1008"
      ],
      "match": true,
      "ours": [
        "LOT1008"
      ],
      "pixel": 0.9359,
      "template": "label-08.zpl"
    },
    {
      "golden": [
        "LOT1009"
      ],
      "match": true,
      "ours": [
        "LOT1009"
      ],
      "pixel": 0.9804,
      "template": "label-09.zpl"
    },
    {
      "golden": [
        "LOT1010"
      ],
      "match": true,
      "ours": [
        "LOT1010"
      ],
      "pixel": 0.9734,
      "template": "label-10.zpl"
    },
    {
      "golden": [
        "LOT1011"
      ],
      "match": true,
      "ours": [
        "LOT1011"
      ],
      "pixel": 0.9663,
      "template": "label-11.zpl"
    },
    {
      "golden": [
        "LOT1012"
      ],
      "match": true,
      "ours": [
        "LOT1012"
      ],
      "pixel": 0.975,
      "template": "label-12.zpl"
    },
    {
      "golden": [
        "LOT1013"
      ],
      "match": true,
      "ours": [
        "LOT1013"
      ],
      "pixel": 0.9713,
      "template": "label-13.zpl"
    },
    {
      "golden": [
        "LOT1014"
      ],
      "match": true,
      "ours": [
        "LOT1014"
      ],
      "pixel": 0.9214,
      "template": "label-14.zpl"
    },
    {
      "golden": [
        "015",
        "LOT1015"
      ],
      "match": false,
      "ours": [
        "LOT1015"
      ],
      "pixel": 0.9586,
      "template": "label-15.zpl"
    },
    {
      "golden": [
        "LOT1016"
      ],
      "match": true,
      "ours": [
        "LOT1016"
      ],
      "pixel": 0.9685,
      "template": "label-16.zpl"
    },
    {
      "golden": [
        "LOT1017"
      ],
      "match": true,
      "ours": [
        "LOT1017"
      ],
      "pixel": 0.9607,
      "template": "label-17.zpl"
    },
    {
      "golden": [
        "LOT1018"
      ],
      "match": true,
      "ours": [
        "LOT1018"
      ],
      "pixel": 0.9719,
      "template": "label-18.zpl"
    },
    {
      "golden": [
        "LOT1019"
      ],
      "match": true,
      "ours": [
        "LOT1019"
      ],
      "pixel": 0.967,
      "template": "label-19.zpl"
    },
    {
      "golden": [
        "LOT1020"
      ],
      "match": true,
      "ours": [
        "LOT1020"
      ],
      "pixel": 0.9631,
      "template": "label-20.zpl"
    },
    {
      "golden": [
        "LOT1021"
      ],
      "match": true,
      "ours": [
        "LOT1021"
      ],
      "pixel": 0.9858,
      "template": "label-21.zpl"
    },
    {
      "golden": [
        "LOT1022"
      ],
      "match": true,
      "ours": [
        "LOT1022"
      ],
      "pixel": 0.9613,
      "template": "label-22.zpl"
    },
    {
      "golden": [
        "023",
        "LOT1023"
      ],
      "match": false,
      "ours": [
        "LOT1023"
      ],
      "pixel": 0.922,
      "template": "label-23.zpl"
    },
    {
      "golden": [
        "LOT1024"
      ],
      "match": true,
      "ours": [
        "LOT1024"
      ],
      "pixel": 0.9718,
      "template": "label-24.zpl"
    },
    {
      "golden": [
        "LOT1025"
      ],
      "match": true,
      "ours": [
        "LOT1025"
      ],
      "pixel": 0.9833,
      "template": "label-25.zpl"
    },
    {
      "golden": [
        "LOT1026"
      ],
      "match": true,
      "ours": [
        "LOT1026"
      ],
      "pixel": 0.9492,
      "template": "label-26.zpl"
    },
    {
      "golden": [
        "LOT1027"
      ],
      "match": true,
      "ours": [
        "LOT1027"
      ],
      "pixel": 0.9847,
      "template": "label-27.zpl"
    },
    {
      "golden": [
        "LOT1028"
      ],
      "match": true,
      "ours": [
        "LOT1028"
      ],
      "pixel": 0.9559,
      "template": "label-28.zpl"
    },
    {
      "golden": [
        "LOT1029"
      ],
      "match": true,
      "ours": [
        "LOT1029"
      ],
      "pixel": 0.9506,
      "template": "label-29.zpl"
    },
    {
      "golden": [
        "LOT1030"
      ],
      "match": true,
      "ours": [
        "LOT1030"
      ],
      "pixel": 0.9804,
      "template": "label-30.zpl"
    },
    {
      "golden": [
        "031",
        "LOT1031"
      ],
      "match": false,
      "ours": [
        "LOT1031"
      ],
      "pixel": 0.9456,
      "template": "label-31.zpl"
    },
    {
      "golden": [
        "LOT1032"
      ],
      "match": true,
      "ours": [
        "LOT1032"
      ],
      "pixel": 0.9432,
      "template": "label-32.zpl"
    },
    {
      "golden": [
        "LOT1033"
      ],
      "match": true,
      "ours": [
        "LOT1033"
      ],
      "pixel": 0.981,
      "template": "label-33.zpl"
    },
    {
      "golden": [
        "LOT1034"
      ],
      "match": true,
      "ours": [
        "LOT1034"
      ],
      "pixel": 0.9485,
      "template": "label-34.zpl"
    },
    {
      "golden": [
        "LOT1035"
      ],
      "match": true,
      "ours": [
        "LOT1035"
      ],
      "pixel": 0.9726,
      "template": "label-35.zpl"
    },
    {
      "golden": [
        "LOT1036"
      ],
      "match": true,
      "ours": [
        "LOT1036"
      ],
      "pixel": 0.9799,
      "template": "label-36.zpl"
    },
    {
      "golden": [
        "LOT1037"
      ],
      "match": true,
      "ours": [
        "LOT1037"
      ],
      "pixel": 0.9742,
      "template": "label-37.zpl"
    },
    {
      "golden": [
        "LOT1038"
      ],
      "match": true,
      "ours": [
        "LOT1038"
      ],
      "pixel": 0.934,
      "template": "label-38.zpl"
    },
    {
      "golden": [
        "039",
        "LOT1039"
      ],
      "match": false,
      "ours": [
        "LOT1039"
      ],
      "pixel": 0.9479,
      "template": "label-39.zpl"
    }
  ],
  "target_met_m2": false,
  "templates": 40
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
      "measured": 0.061048557353976074,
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
