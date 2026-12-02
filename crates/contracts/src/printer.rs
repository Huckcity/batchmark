//! Printer-language contract (ZPL first; EPL and CPCL share the shapes).

use serde::{Deserialize, Serialize};

use crate::diagnostic::Diagnostic;
use crate::render::Raster;
use crate::units::{Dpi, Microns};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dialect {
    Zpl,
    Epl,
    Cpcl,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmitOptions {
    pub dialect: Dialect,
    pub dpi: Dpi,
    pub copies: u16,
    /// Print darkness (dialect-specific range, `None` = printer default).
    pub darkness: Option<u8>,
    /// Print speed in inches per second, `None` = printer default.
    pub speed: Option<u8>,
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self {
            dialect: Dialect::Zpl,
            dpi: Dpi::DPI_203,
            copies: 1,
            darkness: None,
            speed: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandStream {
    pub dialect: Dialect,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterpretOptions {
    pub dpi: Dpi,
    pub width: Microns,
    pub height: Microns,
    /// Guard against a hostile job that loops on `^PQ` or repeats a label forever.
    pub max_labels: usize,
}

impl Default for InterpretOptions {
    fn default() -> Self {
        Self {
            dpi: Dpi::DPI_203,
            width: Microns::inch(4),
            height: Microns::inch(6),
            max_labels: 64,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterpretedJob {
    pub labels: Vec<Raster>,
    pub diagnostics: Vec<Diagnostic>,
}
