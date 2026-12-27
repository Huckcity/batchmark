# ZPL compatibility

Generated from `crates/zpl/src/compat.rs` (`COMMANDS`) and the diagnostics emitted by
`crates/zpl/src/lib.rs`. Regenerate with:

```sh
cargo run -p batchmark-zpl --bin zpl-tool -- compat
```

The interpreter tokenises on `^`, parses every command, and never silently drops one.
Commands outside this table emit a `zpl.unsupported.<CMD>` warning; partial commands
emit `zpl.partial.<CMD>` when an unimplemented parameter is used.
`zpl-tool diagnostics <file>...` prints the diagnostics for a job as JSON.

| Command | Status | Notes |
| --- | --- | --- |
| `^XA` | supported | label start; resets the raster |
| `^XZ` | supported | label end; appends the raster |
| `^PW` | supported | print width in dots; resizes the canvas |
| `^LL` | supported | label length in dots; resizes the canvas |
| `^FO` | supported | field origin (relative to ^LH/^LT) |
| `^BY` | supported | module width, wide-bar ratio (ignored by Code 128), bar height |
| `^BC` | partial | Code 128; orientation N only (other rotations diagnosed); modes N and A; modes U and D diagnosed |
| `^B3` | partial | Code 39; orientation N only; mod-43 check digit diagnosed |
| `^BE` | partial | EAN-13; orientation N only |
| `^BQ` | partial | QR Code; model 2 only, auto-selected mask, ECC defaults to H to match Labelary; other orientations rotate the module grid |
| `^FD` | supported | field data for the pending ^A/^B field |
| `^FS` | supported | field separator |
| `^A0` | partial | scalable font 0; single-line text; metrics mapped to the 5x7 face |
| `^A` | partial | fixed font selection; only font A maps to the 5x7 face |
| `^CF` | partial | default font height/width; font identity beyond A/0 is diagnosed |
| `^FX` | supported | comment to the next ^FS |
| `^LH` | supported | label home offset |
| `^LT` | supported | label top offset |
| `^FW` | partial | default field orientation; justification diagnosed |
| `^FR` | supported | invert the next field |
| `^GB` | partial | box/line; thickness and colour; rounding diagnosed |
| `^GF` | partial | ASCII graphic field (^GFA), plain or with Zebra's repeat letters; binary and compressed binary diagnosed |
| `^CI` | partial | ^CI28 (UTF-8 no-op) only; other encodings diagnosed |
| `^MD` | supported | print darkness; no raster effect |
| `^PR` | supported | print speed; no raster effect |
| `^PQ` | supported | quantity parsed; expands to that many rasters (capped by max_labels) |
| `^LS` | partial | label shift is parsed but not applied (diagnosed) |
| `^FT` | unsupported | field typeset/baseline origin |
| `^FB` | unsupported | field block |
| `^FH` | unsupported | hexadecimal field indicator |
| `^FV` | unsupported | variable field |
| `^SN` | unsupported | serialisation |
| `^A@` | unsupported | external font path |
| `^BX` | unsupported | Data Matrix command (the symbology encoder exists, the command does not) |
| `^B2` | unsupported | interleaved 2 of 5 |
| `^B7` | unsupported | PDF417 |
| `^B8` | unsupported | EAN-8 |
| `^B9` | unsupported | UPC-A |
| `^BA` | unsupported | Codabar |
| `^BB` | unsupported | UPC/EAN extension |
| `^BD` | unsupported | RSS-14 |
| `^BF` | unsupported | MicroPDF417 |
| `^BI` | unsupported | RSS-14 truncated |
| `^BJ` | unsupported | RSS-14 stacked |
| `^BK` | unsupported | RSS-14 stacked omnidirectional |
| `^BL` | unsupported | RSS Limited |
| `^BM` | unsupported | RSS expanded |
| `^BO` | unsupported | Aztec |
| `^BP` | unsupported | Plessey |
| `^BR` | unsupported | RSS-14 stacked |
| `^BS` | unsupported | MicroPDF417 |
| `^BT` | unsupported | TLC39 |
| `^BU` | unsupported | UPC-E |
| `^BZ` | unsupported | planet code |
| `^CC` | unsupported | change caret |
| `^CD` | unsupported | change delimiter |
| `^CM` | unsupported | change magnum |
| `^CN` | unsupported | change network |
| `^CO` | unsupported | change offset |
| `^CP` | unsupported | change prefix |
| `^CV` | unsupported | change virtual |
| `^CW` | unsupported | change default font |
| `^DF` | unsupported | download format |
| `^MW` | unsupported | make width |
| `^XF` | unsupported | recall format |
| `^XG` | unsupported | recall graphic |
| `^IM` | unsupported | image move |
| `^IL` | unsupported | image load |
| `^IS` | unsupported | image save |
| `^DG` | unsupported | download graphic |
| `^DB` | unsupported | download bitmap |
| `^DY` | unsupported | download object |

## Unlisted commands

Any other `^` token (for example `^ZZ`) is reported as `zpl.unsupported.<CMD>` with a
warning that names the command and its parameters. This includes commands that are
read-only configuration, malformed commands, and unknown vendor extensions.

## Diagnostics

| Code | Meaning |
| --- | --- |
| `zpl.unsupported.<CMD>` | command has no interpreter implementation |
| `zpl.partial.<CMD>` | command is implemented but a parameter was diagnosed |
| `zpl.barcode` | the symbology encoder rejected the field data |
| `zpl.max_labels` | the label cap from `InterpretOptions` was reached |
| `zpl.info.BQ` | QR switch-prefix leniency (informational, not a failure) |

## Raster fidelity

Linear barcodes are drawn from `batchmark_symbology::encode` at the field origin with
the module width from `^BY`; the quiet-zone metadata is not drawn (Labelary does not
draw it either). QR codes use the same encoder, model 2, byte mode. `^BQ` data is
parsed with the ZPL `<error correction><input mode>,` switch prefix. Data that does not
carry a valid prefix is parsed the way Labelary parses it: the first three characters
are consumed as the switch, with an info diagnostic.
