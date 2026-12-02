//! A 5x7 bitmap font for label text. Deterministic, dependency-free, good enough for the spine;
//! W3 replaces it with real font handling.

use crate::fill_rect;
use batchmark_contracts::label::Rotation;
use batchmark_contracts::render::Raster;

const GLYPHS: &[(char, [u8; 7])] = &[
    (
        ' ',
        [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000,
        ],
    ),
    (
        '0',
        [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
    ),
    (
        '1',
        [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
    ),
    (
        '2',
        [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
    ),
    (
        '3',
        [
            0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110,
        ],
    ),
    (
        '4',
        [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
    ),
    (
        '5',
        [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
    ),
    (
        '6',
        [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        '7',
        [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
    ),
    (
        '8',
        [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        '9',
        [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
    ),
    (
        'A',
        [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
    ),
    (
        'B',
        [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
    ),
    (
        'C',
        [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
    ),
    (
        'D',
        [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
    ),
    (
        'E',
        [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
    ),
    (
        'F',
        [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
    ),
    (
        'G',
        [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ],
    ),
    (
        'H',
        [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
    ),
    (
        'I',
        [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
    ),
    (
        'J',
        [
            0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ],
    ),
    (
        'K',
        [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
    ),
    (
        'L',
        [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
    ),
    (
        'M',
        [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
    ),
    (
        'N',
        [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
    ),
    (
        'O',
        [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        'P',
        [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
    ),
    (
        'Q',
        [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
    ),
    (
        'R',
        [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
    ),
    (
        'S',
        [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
    ),
    (
        'T',
        [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
    ),
    (
        'U',
        [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        'V',
        [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
    ),
    (
        'W',
        [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
        ],
    ),
    (
        'X',
        [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
    ),
    (
        'Y',
        [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
    ),
    (
        'Z',
        [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
    ),
    (
        '-',
        [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
    ),
    (
        '.',
        [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100,
        ],
    ),
    (
        ':',
        [
            0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000,
        ],
    ),
    (
        '/',
        [
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ],
    ),
    (
        '(',
        [
            0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010,
        ],
    ),
    (
        ')',
        [
            0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000,
        ],
    ),
    (
        '%',
        [
            0b11001, 0b11010, 0b00100, 0b00100, 0b01000, 0b01011, 0b10011,
        ],
    ),
    (
        '?',
        [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100,
        ],
    ),
];

fn glyph(character: char) -> [u8; 7] {
    let upper = character.to_ascii_uppercase();
    GLYPHS
        .iter()
        .find(|(candidate, _)| *candidate == upper)
        .map(|(_, rows)| *rows)
        .unwrap_or([
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100,
        ])
}

/// Device pixels per font pixel for a requested text size in dots. Glyphs are 7 pixels tall.
pub fn scale_for(size_px: u32) -> i32 {
    (size_px / 7).max(1) as i32
}

/// Bounding box of `text` in device pixels for the given scale. The trailing inter-character gap is
/// excluded so the box is the ink extent (it can be zero for an empty string).
pub fn extent(text: &str, scale: i32) -> (i32, i32) {
    let scale = scale.max(1);
    let mut longest = 0usize;
    let mut current = 0usize;
    let mut lines = 1usize;
    for character in text.chars() {
        match character {
            '\n' => {
                longest = longest.max(current);
                current = 0;
                lines += 1;
            }
            '\r' => {}
            _ => current += 1,
        }
    }
    longest = longest.max(current);
    let width = if longest == 0 {
        0
    } else {
        (longest * 6 - 1) as i32 * scale
    };
    (width, lines as i32 * 8 * scale)
}

/// Draw text with a 5x7 glyph cell scaled by `scale` device pixels per font pixel.
pub fn draw_text(raster: &mut Raster, text: &str, x: i32, y: i32, scale: i32, value: u8) {
    draw_text_rotated(raster, text, x, y, scale, value, Rotation::None);
}

/// Draw text, rotating the laid-out box in place around its top-left corner. `x`/`y` remain the
/// top-left of the (possibly rotated) box: R90/R270 swap the box dimensions, R180 keeps them.
pub fn draw_text_rotated(
    raster: &mut Raster,
    text: &str,
    x: i32,
    y: i32,
    scale: i32,
    value: u8,
    rotation: Rotation,
) {
    let scale = scale.max(1);
    let (box_width, box_height) = extent(text, scale);
    let mut line = 0i32;
    let mut column = 0i32;
    for character in text.chars() {
        match character {
            '\n' => {
                line += 1;
                column = 0;
                continue;
            }
            '\r' => continue,
            _ => {}
        }
        let rows = glyph(character);
        for (row, bits) in rows.iter().enumerate() {
            for cell in 0..5 {
                if bits & (1 << (4 - cell)) == 0 {
                    continue;
                }
                let gx = column * 6 * scale + cell * scale;
                let gy = line * 8 * scale + row as i32 * scale;
                let (dx, dy) = match rotation {
                    Rotation::None => (gx, gy),
                    Rotation::R90 => (box_height - gy - scale, gx),
                    Rotation::R180 => (box_width - gx - scale, box_height - gy - scale),
                    Rotation::R270 => (gy, box_width - gx - scale),
                };
                fill_rect(raster, x + dx, y + dy, scale, scale, value);
            }
        }
        column += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::new_gray;

    #[test]
    fn digits_have_ink_and_space_does_not() {
        let mut raster = new_gray(40, 16, 255);
        draw_text(&mut raster, "1", 0, 0, 1, 0);
        assert!(raster.data.contains(&0));
        let mut blank = new_gray(40, 16, 255);
        draw_text(&mut blank, " ", 0, 0, 1, 0);
        assert!(blank.data.iter().all(|pixel| *pixel == 255));
    }
}
