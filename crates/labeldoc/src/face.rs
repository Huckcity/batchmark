//! The scalable label face, selected with [`BuiltinFont::Zero`] (ZPL's font 0 is its scalable
//! face too). It covers Latin letters with accents, so product names print as they are written.
//!
//! The outlines are a renamed subset of IBM Plex Sans Condensed SemiBold; the licence is next to
//! the font file in `crates/labeldoc/fonts/`.
//!
//! Text is set for a one-bit print head: every glyph starts on a whole dot and a dot is black when
//! the outline covers at least half of it. A letter therefore looks the same each time it appears.

use std::sync::OnceLock;

use ab_glyph::{point, Font, FontRef as Face, GlyphId, OutlineCurve, PxScale, ScaleFont};
use batchmark_contracts::label::{BuiltinFont, FontRef, Rotation};
use batchmark_contracts::render::Raster;

use crate::fill_rect;

const BYTES: &[u8] = include_bytes!("../fonts/label-sans.ttf");

/// Distance from the top of the text box to the baseline, in thousandths of the text size.
const BASELINE_MILLI: u32 = 800;

fn face() -> &'static Face<'static> {
    static FACE: OnceLock<Face<'static>> = OnceLock::new();
    FACE.get_or_init(|| Face::try_from_slice(BYTES).expect("the embedded label font parses"))
}

/// Whether a font reference selects this face.
pub fn selected(font: &FontRef) -> bool {
    matches!(font, FontRef::Builtin(BuiltinFont::Zero))
}

fn em_scale(size_px: u32) -> PxScale {
    let face = face();
    let em = face.units_per_em().unwrap_or(1000.0);
    PxScale::from(size_px.max(1) as f32 * face.height_unscaled() / em)
}

fn advance(id: GlyphId, size_px: u32) -> i32 {
    face().as_scaled(em_scale(size_px)).h_advance(id).round() as i32
}

/// Characters in `text` that the label face has no drawing for, each listed once.
pub fn missing(text: &str) -> Vec<char> {
    let mut out = Vec::new();
    for c in text.chars() {
        if face().glyph_id(c).0 == 0 && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// Width and height of one line of text in dots.
pub fn extent(text: &str, size_px: u32) -> (i32, i32) {
    let width = text
        .chars()
        .map(|c| advance(face().glyph_id(c), size_px))
        .sum();
    (width, size_px as i32)
}

/// Draw one line of text with its box at `x`, `y`, rotated in place like the bitmap face.
pub fn draw(
    raster: &mut Raster,
    text: &str,
    x: i32,
    y: i32,
    size_px: u32,
    value: u8,
    rotation: Rotation,
) {
    let scale = em_scale(size_px);
    let baseline = (size_px * BASELINE_MILLI).div_ceil(1000) as i32;
    let (width, height) = extent(text, size_px);
    let mut pen = 0i32;
    for c in text.chars() {
        let id = face().glyph_id(c);
        let glyph = id.with_scale_and_position(scale, point(pen as f32, baseline as f32));
        if let Some(outlined) = face().outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            let (left, top) = (bounds.min.x as i32, bounds.min.y as i32);
            outlined.draw(|gx, gy, coverage| {
                if coverage < 0.5 {
                    return;
                }
                let (px, py) = (left + gx as i32, top + gy as i32);
                let (dx, dy) = match rotation {
                    Rotation::None => (px, py),
                    Rotation::R90 => (height - 1 - py, px),
                    Rotation::R180 => (width - 1 - px, height - 1 - py),
                    Rotation::R270 => (py, width - 1 - px),
                };
                fill_rect(raster, x + dx, y + dy, 1, 1, value);
            });
        }
        pen += advance(id, size_px);
    }
}

/// The text as SVG path data relative to the top left of its box, so artwork needs no font.
pub fn svg_path(text: &str, size_px: u32) -> String {
    let face = face();
    let factor = size_px as f32 / face.units_per_em().unwrap_or(1000.0);
    let baseline = (size_px * BASELINE_MILLI).div_ceil(1000) as f32;
    let mut out = String::new();
    let mut pen = 0i32;
    for c in text.chars() {
        let id = face.glyph_id(c);
        if let Some(outline) = face.outline(id) {
            let at = |p: ab_glyph::Point| {
                format!(
                    "{:.2} {:.2}",
                    pen as f32 + p.x * factor,
                    baseline - p.y * factor
                )
            };
            let mut last = None;
            for curve in &outline.curves {
                let (start, end, command) = match curve {
                    OutlineCurve::Line(a, b) => (*a, *b, format!("L{}", at(*b))),
                    OutlineCurve::Quad(a, b, c) => (*a, *c, format!("Q{} {}", at(*b), at(*c))),
                    OutlineCurve::Cubic(a, b, c, d) => {
                        (*a, *d, format!("C{} {} {}", at(*b), at(*c), at(*d)))
                    }
                };
                if last != Some(start) {
                    if last.is_some() {
                        out.push('Z');
                    }
                    out.push_str(&format!("M{}", at(start)));
                }
                out.push_str(&command);
                last = Some(end);
            }
            if last.is_some() {
                out.push('Z');
            }
        }
        pen += advance(id, size_px);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::new_gray;

    fn ink(raster: &Raster) -> usize {
        raster.data.iter().filter(|p| **p == 0).count()
    }

    #[test]
    fn names_a_food_producer_writes_have_glyphs() {
        assert!(missing("Crème Brûlée & Ben's Jalapeño, 12 × 1L (½ price) €3.50 Żurek").is_empty());
        assert_eq!(missing("茶 tea 茶"), vec!['茶']);
    }

    #[test]
    fn accents_and_case_change_the_drawing() {
        let draw_ink = |text: &str| {
            let mut raster = new_gray(200, 40, 255);
            draw(&mut raster, text, 0, 4, 30, 0, Rotation::None);
            raster.data
        };
        assert_ne!(draw_ink("e"), draw_ink("é"));
        assert_ne!(draw_ink("a"), draw_ink("A"));
        assert_ne!(draw_ink("&"), draw_ink("?"));
    }

    #[test]
    fn rotation_keeps_the_ink_inside_the_turned_box() {
        let (width, height) = extent("LOT 24", 30);
        for (rotation, box_width, box_height) in [
            (Rotation::None, width, height),
            (Rotation::R90, height, width),
            (Rotation::R180, width, height),
            (Rotation::R270, height, width),
        ] {
            let mut roomy = new_gray(300, 300, 255);
            draw(&mut roomy, "LOT 24", 50, 50, 30, 0, rotation);
            let mut cropped = roomy.clone();
            fill_rect(&mut cropped, 50, 50, box_width, box_height, 255);
            assert!(ink(&roomy) > 100);
            assert_eq!(ink(&cropped), 0, "{rotation:?}");
        }
    }

    #[test]
    fn svg_paths_close_every_contour() {
        let path = svg_path("B8é", 40);
        assert_eq!(path.matches('M').count(), path.matches('Z').count());
        assert!(path.matches('M').count() >= 8);
    }
}
