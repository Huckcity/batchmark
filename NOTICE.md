# NOTICE — third-party material

Batchmark's product code is original. The following tables and algorithms were taken from, or
checked against, third-party open-source projects. No third-party code is shipped in the product;
the tools below are gitignored test-only dependencies under `bench/tools/`.

## Taken

- **Code 128 module patterns** (`crates/symbology/src/lib.rs`, `CODE128_PATTERNS`):
  taken from **python-barcode** (`barcode.charsets.code128`), MIT licence,
  https://github.com/WhyNotHugo/python-barcode. The patterns are the published ISO/IEC 15417
  values; they are reproduced here as a data table with this attribution.

## Checked against (not copied)

- **EAN-13 / EAN-8 / UPC-A / UPC-E patterns** — ISO/IEC 15420 data, verified against **zint**
  (BSD-3-Clause, https://github.com/zint/zint) renders and ZXing-C++/zbar decodes.
- **QR Code, Data Matrix and other symbologies** — implemented from the published ISO/IEC
  specifications and checked against zint encoding and ZXing-C++/zbar decoding. No zint source is
  copied.
- **GS1 AI table** — generated from the **GS1 Barcode Syntax Dictionary**
  (https://github.com/gs1/gs1-syntax-dictionary, GS1 AISBL licence; see the repository). The
  dictionary is test data, not shipped code; the generated table carries the same attribution.
- **EPCIS 2.0 JSON schemas** — GS1 `EPCIS` repository, used only by the judge under
  `corpus/epcis/`.

## Test-only tools (gitignored, never shipped)

| Tool | Licence | Use |
|---|---|---|
| zint 2.15.0 | BSD-3-Clause | reference encoder (J1) |
| zbar 0.23.95 | LGPL-2.1 | independent decoder (J1) |
| ZXing-C++ 2.2.1 | Apache-2.0 | independent decoder (J1/J3/J4/J7) |
| GS1 Barcode Syntax Engine | Apache-2.0 | reference implementation (J2) |
| GS1 EPCIS schemas | GS1 licence | schema validation (J6) |
| Labelary API | service terms — free for any use, personal or commercial, 3 req/s, 5,000 req/day | cached ZPL renders (J4) |
| GraphicsMagick 1.3.45 | ImageMagick licence | zbar runtime dependency, extracted only |

The 5×7 bitmap font in `crates/labeldoc/src/font.rs` is original.
