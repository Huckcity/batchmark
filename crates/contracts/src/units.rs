//! Exact geometry. No floating point in the document model: lengths are micrometres, device
//! positions are dots/pixels, and conversions are checked integer arithmetic.

use serde::{Deserialize, Serialize};

pub const MICRONS_PER_MM: i64 = 1_000;
pub const MICRONS_PER_INCH: i64 = 25_400;

/// A length in micrometres. `Microns(1000)` is 1 mm; `Microns(25_400)` is 1 inch.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
pub struct Microns(pub i64);

impl Microns {
    pub const ZERO: Self = Self(0);

    pub const fn mm(v: i64) -> Self {
        Self(v * MICRONS_PER_MM)
    }

    pub const fn inch(v: i64) -> Self {
        Self(v * MICRONS_PER_INCH)
    }

    /// Inches expressed in thousandths, e.g. `inches_milli(4000)` for 4 in.
    pub const fn inches_milli(v: i64) -> Self {
        Self(v * MICRONS_PER_INCH / 1_000)
    }

    /// Convert to device dots at `dpi`, rounding down.
    pub fn dots(self, dpi: Dpi) -> Dots {
        Dots(((self.0 as i128 * dpi.0 as i128) / MICRONS_PER_INCH as i128) as i32)
    }

    pub fn to_mm(self) -> f64 {
        self.0 as f64 / MICRONS_PER_MM as f64
    }
}

impl core::ops::Add for Microns {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl core::ops::Sub for Microns {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl core::ops::Div<i64> for Microns {
    type Output = Self;
    fn div(self, rhs: i64) -> Self {
        Self(self.0 / rhs)
    }
}

/// Print density in dots per inch. 203, 300 and 600 are the supported industrial values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Dpi(pub u16);

impl Dpi {
    pub const DPI_203: Self = Self(203);
    pub const DPI_300: Self = Self(300);
    pub const DPI_600: Self = Self(600);

    pub fn dots_per_mm(self) -> f64 {
        self.0 as f64 / 25.4
    }
}

impl Default for Dpi {
    fn default() -> Self {
        Self::DPI_203
    }
}

/// A device-space distance in dots/pixels.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
pub struct Dots(pub i32);

impl Dots {
    pub fn to_microns(self, dpi: Dpi) -> Microns {
        Microns(((self.0 as i128 * MICRONS_PER_INCH as i128) / dpi.0.max(1) as i128) as i64)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct Point {
    pub x: Microns,
    pub y: Microns,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct Size {
    pub width: Microns,
    pub height: Microns,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct Margin {
    pub top: Microns,
    pub right: Microns,
    pub bottom: Microns,
    pub left: Microns,
}

impl Margin {
    pub const ZERO: Self = Self {
        top: Microns::ZERO,
        right: Microns::ZERO,
        bottom: Microns::ZERO,
        left: Microns::ZERO,
    };
}
