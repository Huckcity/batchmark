//! Command support registry for the ZPL interpreter.
//!
//! [`COMMANDS`] is the single source for `COMPATIBILITY.md` and for the per-command status the
//! `zpl-tool diagnostics` helper prints. The interpreter dispatches every token and reports each
//! command outside this table as `zpl.unsupported.<CMD>`; partial commands report the specific
//! unimplemented parameter as `zpl.partial.<CMD>`.

/// How much of a command the interpreter implements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// The command's raster effect is implemented for the documented parameter space.
    Full,
    /// The command is implemented, but at least one parameter is parsed and diagnosed rather
    /// than applied.
    Partial,
    /// The command is recognised but has no interpreter implementation.
    Unsupported,
}

impl Support {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Full => "supported",
            Self::Partial => "partial",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CommandSpec {
    pub command: &'static str,
    pub support: Support,
    pub note: &'static str,
}

const fn entry(command: &'static str, support: Support, note: &'static str) -> CommandSpec {
    CommandSpec {
        command,
        support,
        note,
    }
}

use Support::{Full, Partial, Unsupported};

/// Every command with an explicit entry. Metadata, print-process settings without a raster
/// effect, and commands the corpus uses are all represented.
pub const COMMANDS: &[CommandSpec] = &[
    entry("XA", Full, "label start; resets the raster"),
    entry("XZ", Full, "label end; appends the raster"),
    entry("PW", Full, "print width in dots; resizes the canvas"),
    entry("LL", Full, "label length in dots; resizes the canvas"),
    entry("FO", Full, "field origin (relative to ^LH/^LT)"),
    entry("BY", Full, "module width, wide-bar ratio (ignored by Code 128), bar height"),
    entry("BC", Partial, "Code 128; orientation N only (other rotations diagnosed); modes N and A; modes U and D diagnosed"),
    entry("B3", Partial, "Code 39; orientation N only; mod-43 check digit diagnosed"),
    entry("BE", Partial, "EAN-13; orientation N only"),
    entry("BQ", Partial, "QR Code; model 2 only, auto-selected mask, ECC defaults to H to match Labelary; other orientations rotate the module grid"),
    entry("FD", Full, "field data for the pending ^A/^B field"),
    entry("FS", Full, "field separator"),
    entry("A0", Partial, "scalable font 0; single-line text; metrics mapped to the 5x7 face"),
    entry("A", Partial, "fixed font selection; only font A maps to the 5x7 face"),
    entry("CF", Partial, "default font height/width; font identity beyond A/0 is diagnosed"),
    entry("FX", Full, "comment to the next ^FS"),
    entry("LH", Full, "label home offset"),
    entry("LT", Full, "label top offset"),
    entry("FW", Partial, "default field orientation; justification diagnosed"),
    entry("FR", Full, "invert the next field"),
    entry("GB", Partial, "box/line; thickness and colour; rounding diagnosed"),
    entry("GF", Partial, "ASCII graphic field (^GFA), plain or with Zebra's repeat letters; binary and compressed binary diagnosed"),
    entry("CI", Partial, "^CI28 (UTF-8 no-op) only; other encodings diagnosed"),
    entry("MD", Full, "print darkness; no raster effect"),
    entry("PR", Full, "print speed; no raster effect"),
    entry("PQ", Full, "quantity parsed; expands to that many rasters (capped by max_labels)"),
    entry("LS", Partial, "label shift is parsed but not applied (diagnosed)"),
    entry("FT", Unsupported, "field typeset/baseline origin"),
    entry("FB", Unsupported, "field block"),
    entry("FH", Unsupported, "hexadecimal field indicator"),
    entry("FV", Unsupported, "variable field"),
    entry("SN", Unsupported, "serialisation"),
    entry("A@", Unsupported, "external font path"),
    entry("BX", Unsupported, "Data Matrix command (the symbology encoder exists, the command does not)"),
    entry("B2", Unsupported, "interleaved 2 of 5"),
    entry("B7", Unsupported, "PDF417"),
    entry("B8", Unsupported, "EAN-8"),
    entry("B9", Unsupported, "UPC-A"),
    entry("BA", Unsupported, "Codabar"),
    entry("BB", Unsupported, "UPC/EAN extension"),
    entry("BD", Unsupported, "RSS-14"),
    entry("BF", Unsupported, "MicroPDF417"),
    entry("BI", Unsupported, "RSS-14 truncated"),
    entry("BJ", Unsupported, "RSS-14 stacked"),
    entry("BK", Unsupported, "RSS-14 stacked omnidirectional"),
    entry("BL", Unsupported, "RSS Limited"),
    entry("BM", Unsupported, "RSS expanded"),
    entry("BO", Unsupported, "Aztec"),
    entry("BP", Unsupported, "Plessey"),
    entry("BR", Unsupported, "RSS-14 stacked"),
    entry("BS", Unsupported, "MicroPDF417"),
    entry("BT", Unsupported, "TLC39"),
    entry("BU", Unsupported, "UPC-E"),
    entry("BZ", Unsupported, "planet code"),
    entry("CC", Unsupported, "change caret"),
    entry("CD", Unsupported, "change delimiter"),
    entry("CM", Unsupported, "change magnum"),
    entry("CN", Unsupported, "change network"),
    entry("CO", Unsupported, "change offset"),
    entry("CP", Unsupported, "change prefix"),
    entry("CV", Unsupported, "change virtual"),
    entry("CW", Unsupported, "change default font"),
    entry("DF", Unsupported, "download format"),
    entry("MW", Unsupported, "make width"),
    entry("XF", Unsupported, "recall format"),
    entry("XG", Unsupported, "recall graphic"),
    entry("IM", Unsupported, "image move"),
    entry("IL", Unsupported, "image load"),
    entry("IS", Unsupported, "image save"),
    entry("DG", Unsupported, "download graphic"),
    entry("DB", Unsupported, "download bitmap"),
    entry("DY", Unsupported, "download object"),
];

pub fn spec(command: &str) -> Option<&'static CommandSpec> {
    COMMANDS
        .iter()
        .find(|entry| entry.command.eq_ignore_ascii_case(command))
}

/// Hunks of the table with the heading in place, used by `zpl-tool compat`.
pub fn markdown() -> String {
    let mut out = String::new();
    out.push_str("# ZPL compatibility\n\n");
    out.push_str(
        "Generated from `crates/zpl/src/compat.rs` (`COMMANDS`) and the diagnostics emitted by\n\
         `crates/zpl/src/lib.rs`. Regenerate with:\n\n\
         ```sh\n\
         cargo run -p batchmark-zpl --bin zpl-tool -- compat\n\
         ```\n\n\
         The interpreter tokenises on `^`, parses every command, and never silently drops one.\n\
         Commands outside this table emit a `zpl.unsupported.<CMD>` warning; partial commands\n\
         emit `zpl.partial.<CMD>` when an unimplemented parameter is used.\n\
         `zpl-tool diagnostics <file>...` prints the diagnostics for a job as JSON.\n\n\
         | Command | Status | Notes |\n\
         | --- | --- | --- |\n",
    );
    for entry in COMMANDS {
        out.push_str(&format!(
            "| `^{}` | {} | {} |\n",
            entry.command,
            entry.support.label(),
            entry.note
        ));
    }
    out.push_str(
        "\n## Unlisted commands\n\n\
         Any other `^` token (for example `^ZZ`) is reported as `zpl.unsupported.<CMD>` with a\n\
         warning that names the command and its parameters. This includes commands that are\n\
         read-only configuration, malformed commands, and unknown vendor extensions.\n\n\
         ## Diagnostics\n\n\
         | Code | Meaning |\n\
         | --- | --- |\n\
         | `zpl.unsupported.<CMD>` | command has no interpreter implementation |\n\
         | `zpl.partial.<CMD>` | command is implemented but a parameter was diagnosed |\n\
         | `zpl.barcode` | the symbology encoder rejected the field data |\n\
         | `zpl.max_labels` | the label cap from `InterpretOptions` was reached |\n\
         | `zpl.info.BQ` | QR switch-prefix leniency (informational, not a failure) |\n\n\
         ## Raster fidelity\n\n\
         Linear barcodes are drawn from `batchmark_symbology::encode` at the field origin with\n\
         the module width from `^BY`; the quiet-zone metadata is not drawn (Labelary does not\n\
         draw it either). QR codes use the same encoder, model 2, byte mode. `^BQ` data is\n\
         parsed with the ZPL `<error correction><input mode>,` switch prefix. Data that does not\n\
         carry a valid prefix is parsed the way Labelary parses it: the first three characters\n\
         are consumed as the switch, with an info diagnostic.\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_unique_and_sorted_metadata_is_sane() {
        let mut names: Vec<&str> = COMMANDS.iter().map(|entry| entry.command).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), COMMANDS.len(), "duplicate command in COMMANDS");
        assert!(COMMANDS.iter().any(|entry| entry.command == "BQ"));
        assert!(spec("bq").is_some(), "lookup is case-insensitive");
        assert!(markdown().contains("| `^BQ` | partial |"));
    }
}
