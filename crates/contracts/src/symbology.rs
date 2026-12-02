//! Symbology contract: what every encoder produces and every decoder consumes.

use crate::units::Microns;
use serde::{Deserialize, Serialize};

/// Every symbology the platform promises to judge. Order is stable; the scoreboard prints it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Symbology {
    Code128,
    Gs1_128,
    Code39,
    Code39Ext,
    Code93,
    Itf,
    Itf14,
    Ean13,
    Ean8,
    UpcA,
    UpcE,
    Codabar,
    Msi,
    Plessey,
    Telepen,
    Qr,
    MicroQr,
    DataMatrix,
    Pdf417,
    Aztec,
    MaxiCode,
    DotCode,
    HanXin,
    DataBarOmni,
    DataBarTruncated,
    DataBarStacked,
    DataBarLimited,
    DataBarExpanded,
    DataBarExpandedStacked,
}

impl Symbology {
    pub const ALL: [Symbology; 29] = [
        Symbology::Code128,
        Symbology::Gs1_128,
        Symbology::Code39,
        Symbology::Code39Ext,
        Symbology::Code93,
        Symbology::Itf,
        Symbology::Itf14,
        Symbology::Ean13,
        Symbology::Ean8,
        Symbology::UpcA,
        Symbology::UpcE,
        Symbology::Codabar,
        Symbology::Msi,
        Symbology::Plessey,
        Symbology::Telepen,
        Symbology::Qr,
        Symbology::MicroQr,
        Symbology::DataMatrix,
        Symbology::Pdf417,
        Symbology::Aztec,
        Symbology::MaxiCode,
        Symbology::DotCode,
        Symbology::HanXin,
        Symbology::DataBarOmni,
        Symbology::DataBarTruncated,
        Symbology::DataBarStacked,
        Symbology::DataBarLimited,
        Symbology::DataBarExpanded,
        Symbology::DataBarExpandedStacked,
    ];

    pub fn from_name(name: &str) -> Option<Symbology> {
        Symbology::ALL
            .iter()
            .copied()
            .find(|symbology| symbology.name() == name)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Symbology::Code128 => "code128",
            Symbology::Gs1_128 => "gs1-128",
            Symbology::Code39 => "code39",
            Symbology::Code39Ext => "code39-ext",
            Symbology::Code93 => "code93",
            Symbology::Itf => "itf",
            Symbology::Itf14 => "itf-14",
            Symbology::Ean13 => "ean-13",
            Symbology::Ean8 => "ean-8",
            Symbology::UpcA => "upc-a",
            Symbology::UpcE => "upc-e",
            Symbology::Codabar => "codabar",
            Symbology::Msi => "msi",
            Symbology::Plessey => "plessey",
            Symbology::Telepen => "telepen",
            Symbology::Qr => "qr",
            Symbology::MicroQr => "micro-qr",
            Symbology::DataMatrix => "data-matrix",
            Symbology::Pdf417 => "pdf417",
            Symbology::Aztec => "aztec",
            Symbology::MaxiCode => "maxicode",
            Symbology::DotCode => "dotcode",
            Symbology::HanXin => "han-xin",
            Symbology::DataBarOmni => "gs1-databar-omni",
            Symbology::DataBarTruncated => "gs1-databar-truncated",
            Symbology::DataBarStacked => "gs1-databar-stacked",
            Symbology::DataBarLimited => "gs1-databar-limited",
            Symbology::DataBarExpanded => "gs1-databar-expanded",
            Symbology::DataBarExpandedStacked => "gs1-databar-expanded-stacked",
        }
    }

    pub const fn is_two_dimensional(self) -> bool {
        matches!(
            self,
            Symbology::Qr
                | Symbology::MicroQr
                | Symbology::DataMatrix
                | Symbology::Pdf417
                | Symbology::Aztec
                | Symbology::MaxiCode
                | Symbology::DotCode
                | Symbology::HanXin
        )
    }

    /// True when the symbology carries GS1 element strings natively (FNC1/AI encoding).
    pub const fn is_gs1_capable(self) -> bool {
        matches!(
            self,
            Symbology::Gs1_128
                | Symbology::DataBarOmni
                | Symbology::DataBarTruncated
                | Symbology::DataBarStacked
                | Symbology::DataBarLimited
                | Symbology::DataBarExpanded
                | Symbology::DataBarExpandedStacked
                | Symbology::Qr
                | Symbology::DataMatrix
        )
    }
}

/// Error-correction level for symbologies that expose one (QR, Aztec, PDF417 by sense).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EccLevel {
    Low,
    Medium,
    Quartile,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct QuietZone {
    pub modules: u8,
}

impl QuietZone {
    pub const fn new(modules: u8) -> Self {
        Self { modules }
    }
}

/// The module grid a symbol consists of. Linear symbologies use height 1 and encode bar widths;
/// the renderer expands them to the requested bar height.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleGrid {
    pub width: u16,
    pub height: u16,
    /// Row-major, `width * height` entries. `true` = dark.
    pub modules: Vec<bool>,
}

impl ModuleGrid {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            modules: vec![false; width as usize * height as usize],
        }
    }

    pub fn get(&self, x: u16, y: u16) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.modules[y as usize * self.width as usize + x as usize]
    }

    pub fn set(&mut self, x: u16, y: u16, dark: bool) {
        if x < self.width && y < self.height {
            let index = y as usize * self.width as usize + x as usize;
            self.modules[index] = dark;
        }
    }

    pub fn dark_modules(&self) -> usize {
        self.modules.iter().filter(|m| **m).count()
    }
}

/// One encoded symbol, independent of rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Symbol {
    pub symbology: Symbology,
    pub grid: ModuleGrid,
    pub quiet_zone: QuietZone,
    /// Exact payload bytes as encoded (after GS1 FNC1 insertion, before human-readable formatting).
    pub payload: Vec<u8>,
    /// Human-readable interpretation (check digit included where the symbology prints one).
    pub human_readable: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuredAppend {
    pub index: u8,
    pub total: u8,
    pub parity: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncodeOptions {
    pub ecc: Option<EccLevel>,
    /// Nominal module width. Ignored by symbologies with fixed module proportions.
    pub module_size: Microns,
    /// Bar height for linear symbologies.
    pub height: Microns,
    pub quiet_zone: QuietZone,
    /// Encode as a GS1 element string (FNC1 where the symbology supports it).
    pub gs1: bool,
    pub structured_append: Option<StructuredAppend>,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        Self {
            ecc: None,
            module_size: Microns::mm(1) / 3,
            height: Microns::mm(10),
            quiet_zone: QuietZone::new(10),
            gs1: false,
            structured_append: None,
        }
    }
}

/// Borrowed encode request so callers do not clone payloads.
pub struct EncodeRequest<'a> {
    pub symbology: Symbology,
    pub data: &'a [u8],
    pub options: EncodeOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quad {
    pub x: [i32; 4],
    pub y: [i32; 4],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decoded {
    pub symbology: Symbology,
    pub data: Vec<u8>,
    pub text: Option<String>,
    pub location: Option<Quad>,
    /// Symbology-defined quality signal (0..=100) when the decoder reports one.
    pub quality: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecodeOptions {
    /// Empty means "all supported symbologies".
    pub symbologies: Vec<Symbology>,
    pub max_symbols: usize,
    pub try_harder: bool,
}

impl Default for DecodeOptions {
    fn default() -> Self {
        Self {
            symbologies: Vec::new(),
            max_symbols: 8,
            try_harder: true,
        }
    }
}
