//! Print verification contract.
//!
//! **J5 is unjudged.** There is no independent reference in this project: calibrated ISO test
//! cards are paid physical artefacts, and an earlier "within ±1 grade of reference" target named
//! no reference. Everything produced through [`Verifier`] is advisory: it explains why a symbol is
//! weak, and it is excluded from the scoreboard gate and from every paid claim until a named
//! independent reference exists.

use serde::{Deserialize, Serialize};

use crate::diagnostic::Severity;
use crate::render::PixelRect;
use crate::symbology::Symbology;

/// Hard-coded reminder for the UI, docs and marketing copy.
pub const ADVISORY_ONLY: bool = true;

/// A grade in tenths: 40 = 4.0, 0 = 0.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GradeScore(pub u16);

impl GradeScore {
    pub const MAX: Self = Self(40);

    pub const fn new(tenths: u16) -> Self {
        Self(if tenths > 40 { 40 } else { tenths })
    }

    /// Advisory letter mapping; ISO/IEC 15415 letters are not a certification here.
    pub fn letter(self) -> Grade {
        match self.0 {
            35..=40 => Grade::A,
            25..=34 => Grade::B,
            15..=24 => Grade::C,
            5..=14 => Grade::D,
            _ => Grade::F,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grade {
    A,
    B,
    C,
    D,
    F,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetricName {
    SymbolContrast,
    Modulation,
    FixedPatternDamage,
    Decode,
    UnusedErrorCorrection,
    EdgeDetermination,
    MinimumReflectance,
    CellContrast,
    AxialNonuniformity,
    GridNonuniformity,
    Distortion,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GradeMetric {
    pub name: MetricName,
    pub score: GradeScore,
    pub measured: f64,
    /// Unit as printed in the report (`%`, `grade`, `px`).
    pub unit: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DefectKind {
    QuietZone,
    Contrast,
    Damage,
    Distortion,
    Blur,
    WrongSymbology,
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Defect {
    pub kind: DefectKind,
    pub severity: Severity,
    pub at: Option<PixelRect>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GradeReport {
    pub symbology: Symbology,
    pub overall: GradeScore,
    pub metrics: Vec<GradeMetric>,
    pub defects: Vec<Defect>,
    /// Always true in this release; see the module docs.
    pub advisory: bool,
}
