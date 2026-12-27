//! Pixels as ZPL graphic fields (`^GFA`), and whole labels printed from their own raster.
//!
//! A label sent this way comes out of the printer exactly as the preview shows it: the printer
//! fills in dots and makes no choice about fonts, bar widths or barcode subsets. That matters most
//! for GS1 symbols, where a missing FNC1 turns a valid barcode into one a retailer rejects.
//!
//! The data uses Zebra's ASCII compression: `G`-`Y` and `g`-`z` repeat the next digit, `,` and `!`
//! finish a row with zeros or ones, and `:` repeats the row above.

use batchmark_contracts::render::{PixelFormat, Raster};

/// `^GF` counts stop at 99,999 bytes, so a tall label at 300 dpi needs more than one field.
const MAX_FIELD_BYTES: usize = 99_999;

/// A one-bit picture cropped to its ink.
struct Ink {
    x: i32,
    y: i32,
    bytes_per_row: usize,
    rows: Vec<Vec<u8>>,
}

fn dark(raster: &Raster, x: usize, y: usize) -> bool {
    match raster.format {
        PixelFormat::Gray8 => raster.data[y * raster.stride() + x] < 128,
        PixelFormat::Bilevel => raster.data[y * raster.stride() + x / 8] & (0x80 >> (x % 8)) != 0,
        PixelFormat::Rgba8 => raster.data[y * raster.stride() + x * 4] < 128,
    }
}

fn crop(raster: &Raster) -> Option<Ink> {
    let (width, height) = (raster.width as usize, raster.height as usize);
    let (mut left, mut right, mut top, mut bottom) = (usize::MAX, 0, usize::MAX, 0);
    for y in 0..height {
        for x in 0..width {
            if dark(raster, x, y) {
                left = left.min(x);
                right = right.max(x);
                top = top.min(y);
                bottom = y;
            }
        }
    }
    if top == usize::MAX {
        return None;
    }
    let bytes_per_row = (right - left + 1).div_ceil(8);
    let rows = (top..=bottom)
        .map(|y| {
            let mut row = vec![0u8; bytes_per_row];
            for x in left..=right {
                if dark(raster, x, y) {
                    row[(x - left) / 8] |= 0x80 >> ((x - left) % 8);
                }
            }
            row
        })
        .collect();
    Some(Ink {
        x: left as i32,
        y: top as i32,
        bytes_per_row,
        rows,
    })
}

/// Append `count` copies of one hexadecimal digit, using the repeat letters when they are shorter.
fn push_run(out: &mut String, digit: char, mut count: usize) {
    if count < 3 {
        out.extend(std::iter::repeat_n(digit, count));
        return;
    }
    while count >= 400 {
        out.push('z');
        count -= 400;
        if count == 0 {
            out.push(digit);
            return;
        }
        if count < 400 {
            break;
        }
    }
    if count >= 20 {
        out.push((b'f' + (count / 20) as u8) as char);
        count %= 20;
    }
    if count > 0 {
        out.push((b'F' + count as u8) as char);
    }
    out.push(digit);
}

fn push_row(out: &mut String, row: &[u8]) {
    let digits: Vec<char> = row
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 15])
        .map(|nibble| char::from_digit(nibble as u32, 16).unwrap_or('0'))
        .map(|digit| digit.to_ascii_uppercase())
        .collect();
    let mut index = 0;
    while index < digits.len() {
        let digit = digits[index];
        let run = digits[index..].iter().take_while(|d| **d == digit).count();
        if index + run == digits.len() && matches!(digit, '0' | 'F') {
            out.push(if digit == '0' { ',' } else { '!' });
            return;
        }
        push_run(out, digit, run);
        index += run;
    }
}

/// Graphic fields that draw the dark pixels of `raster` with its top left corner at `x`, `y`.
/// An empty picture gives an empty string.
pub fn fields(raster: &Raster, x: i32, y: i32) -> String {
    let Some(ink) = crop(raster) else {
        return String::new();
    };
    let mut out = String::new();
    let band = (MAX_FIELD_BYTES / ink.bytes_per_row).max(1);
    for (index, rows) in ink.rows.chunks(band).enumerate() {
        let total = rows.len() * ink.bytes_per_row;
        out.push_str(&format!(
            "^FO{},{}^GFA,{total},{total},{},",
            x + ink.x,
            y + ink.y + (index * band) as i32,
            ink.bytes_per_row
        ));
        for (at, row) in rows.iter().enumerate() {
            if at > 0 && rows[at - 1] == *row {
                out.push(':');
            } else {
                push_row(&mut out, row);
            }
        }
        out.push_str("^FS\n");
    }
    out
}

/// One complete label printed `copies` times, drawn from its raster at the printer's resolution.
pub fn label(raster: &Raster, copies: u32) -> String {
    format!(
        "^XA\n^PW{}\n^LL{}\n^LH0,0\n{}^PQ{}\n^XZ\n",
        raster.width,
        raster.height,
        fields(raster, 0, 0),
        copies.max(1)
    )
}

/// Expand `^GFA` data, compressed or plain, to `total` bytes at most.
pub(crate) fn decode(data: &str, bytes_per_row: usize, total: usize) -> Vec<u8> {
    let per_row = bytes_per_row * 2;
    let mut digits: Vec<u8> = Vec::new();
    let mut repeat = 0usize;
    for c in data.chars() {
        match c {
            'G'..='Y' => repeat += (c as u8 - b'F') as usize,
            'g'..='z' => repeat += (c as u8 - b'f') as usize * 20,
            ',' | '!' if per_row > 0 => {
                let fill = if c == ',' { 0 } else { 15 };
                let end = (digits.len() / per_row + 1) * per_row;
                digits.resize(end, fill);
            }
            ':' if per_row > 0 && digits.len() >= per_row => {
                let start = digits.len() - per_row;
                digits.extend_from_within(start..);
            }
            _ => {
                if let Some(digit) = c.to_digit(16) {
                    digits.extend(std::iter::repeat_n(digit as u8, repeat.max(1)));
                    repeat = 0;
                }
            }
        }
        if total > 0 && digits.len() >= total * 2 {
            digits.truncate(total * 2);
            break;
        }
    }
    digits
        .chunks(2)
        .map(|pair| pair[0] << 4 | pair.get(1).copied().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpret;
    use batchmark_contracts::printer::InterpretOptions;
    use batchmark_contracts::units::{Dpi, Microns};
    use batchmark_labeldoc::{fill_rect, new_gray};

    fn sample(width: u32, height: u32) -> Raster {
        let mut raster = new_gray(width, height, 255);
        fill_rect(&mut raster, 0, 0, width as i32, 40, 0);
        fill_rect(&mut raster, 10, 10, 90, 12, 255);
        let mut seed = 7u32;
        for y in (60..height as i32 - 5).step_by(3) {
            for x in 13..width as i32 - 9 {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                if seed >> 28 < 5 {
                    fill_rect(&mut raster, x, y, 1, 2, 0);
                }
            }
        }
        raster
    }

    fn printed(zpl: &str) -> Vec<Raster> {
        let job = interpret(
            zpl.as_bytes(),
            &InterpretOptions {
                dpi: Dpi(203),
                width: Microns::inch(1),
                height: Microns::inch(1),
                max_labels: 64,
            },
        )
        .expect("interpret");
        assert!(job.diagnostics.is_empty(), "{:?}", job.diagnostics);
        job.labels
    }

    #[test]
    fn a_label_prints_dot_for_dot() {
        let raster = sample(559, 359);
        let labels = printed(&label(&raster, 3));
        assert_eq!(labels.len(), 3);
        assert_eq!(labels[0], raster);
        assert_eq!(labels[2], raster);
    }

    #[test]
    fn a_tall_label_is_split_below_the_field_limit() {
        let raster = sample(1200, 1800);
        let zpl = label(&raster, 1);
        let counts: Vec<usize> = zpl
            .split("^GFA,")
            .skip(1)
            .map(|field| field.split(',').next().unwrap().parse().unwrap())
            .collect();
        assert!(counts.len() > 1, "{counts:?}");
        assert!(counts.iter().all(|count| *count <= MAX_FIELD_BYTES));
        assert_eq!(printed(&zpl)[0], raster);
    }

    #[test]
    fn runs_use_the_published_letters() {
        let run = |count| {
            let mut out = String::new();
            push_run(&mut out, '6', count);
            out
        };
        // The examples in Zebra's programming guide: M6 is seven sixes and hB is forty Bs.
        assert_eq!(run(7), "M6");
        assert_eq!(run(40), "h6");
        assert_eq!(run(47), "hM6");
        assert_eq!(run(2), "66");
        for count in 1..=1300 {
            let decoded = decode(&run(count), 0, 0);
            assert_eq!(decoded.len(), count.div_ceil(2), "{count}");
        }
    }

    #[test]
    fn blank_paper_needs_no_graphic() {
        assert_eq!(fields(&new_gray(50, 50, 255), 0, 0), "");
    }
}
