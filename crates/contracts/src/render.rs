//! Layout and rasterisation contract.

use serde::{Deserialize, Serialize};

use crate::diagnostic::Diagnostic;
use crate::label::{Color, FontRef, ImageSource, Rotation, Shape, Stroke};
use crate::symbology::Symbol;
use crate::units::{Dots, Dpi};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PixelFormat {
    /// 1 bit per pixel, MSB first, rows byte-aligned.
    Bilevel,
    Gray8,
    Rgba8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub format: PixelFormat,
    pub data: Vec<u8>,
}

impl Raster {
    pub fn stride(&self) -> usize {
        match self.format {
            PixelFormat::Bilevel => (self.width as usize).div_ceil(8),
            PixelFormat::Gray8 => self.width as usize,
            PixelFormat::Rgba8 => self.width as usize * 4,
        }
    }

    pub fn rows(&self) -> usize {
        self.height as usize
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderOptions {
    pub dpi: Dpi,
    pub format: PixelFormat,
    /// Render for a one-bit thermal path (no anti-aliasing, thresholded images).
    pub monochrome: bool,
    pub background: Color,
    /// Stop after this many labels; `None` = every data row.
    pub max_labels: Option<usize>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            dpi: Dpi::DPI_203,
            format: PixelFormat::Bilevel,
            monochrome: true,
            background: Color::WHITE,
            max_labels: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutOptions {
    pub dpi: Dpi,
    /// Which row of the bound data set to lay out; `None` = first row.
    pub data_row: Option<usize>,
}

impl Default for LayoutOptions {
    fn default() -> Self {
        Self {
            dpi: Dpi::DPI_203,
            data_row: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PixelPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PixelRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextRun {
    pub text: String,
    pub at: PixelPoint,
    pub font: FontRef,
    pub size_px: u32,
    pub color: Color,
    pub rotation: Rotation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolPlacement {
    pub symbol: Symbol,
    pub at: PixelPoint,
    pub module_size_px: u32,
    /// Rendered bar height for linear symbols (ignored for matrix symbols).
    pub height_px: u32,
    /// The label asks for the printer's own human-readable line under the bars.
    #[serde(default)]
    pub show_text: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapePlacement {
    pub shape: Shape,
    pub origin: PixelPoint,
    pub rect: PixelRect,
    pub stroke: Option<Stroke>,
    pub fill: Option<Color>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImagePlacement {
    pub source: ImageSource,
    pub rect: PixelRect,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaidOutItem {
    Text(TextRun),
    Symbol(SymbolPlacement),
    Shape(ShapePlacement),
    Image(ImagePlacement),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutPage {
    pub width: Dots,
    pub height: Dots,
    pub items: Vec<LaidOutItem>,
}

/// Positioned output for one label (or one page of a multi-label sheet).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layout {
    pub pages: Vec<LayoutPage>,
    pub diagnostics: Vec<Diagnostic>,
}
