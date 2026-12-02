//! Symbology engine. Skeleton scope: Code 128 (B/C) and EAN-13 encoders.
//!
//! Decoding is judged externally (ZXing-C++/zbar) in the spine; the in-process `decode` is
//! deliberately unimplemented until W1 owns it.

use batchmark_contracts::render::Raster;
use batchmark_contracts::symbology::{
    DecodeOptions, Decoded, EncodeRequest, ModuleGrid, QuietZone, Symbol, Symbology,
};
use batchmark_contracts::{Error, Result, SymbologyEngine};

pub struct Engine;

impl SymbologyEngine for Engine {
    fn supported(&self) -> &'static [Symbology] {
        &[Symbology::Code128, Symbology::Ean13]
    }

    fn encode(&self, request: &EncodeRequest<'_>) -> Result<Symbol> {
        encode(request)
    }

    fn decode(&self, _raster: &Raster, _options: &DecodeOptions) -> Result<Vec<Decoded>> {
        Err(Error::Unsupported(
            "in-process decoding is not in the spine; J1 uses external decoders".into(),
        ))
    }
}

pub fn encode(request: &EncodeRequest<'_>) -> Result<Symbol> {
    match request.symbology {
        Symbology::Code128 | Symbology::Gs1_128 => code128(request),
        Symbology::Ean13 => ean13(request),
        other => Err(Error::Unsupported(format!(
            "{} is not implemented in the spine",
            other.name()
        ))),
    }
}

// Code 128 module patterns for values 0..=105. Values 103/104/105 are Start A/B/C.
// Table follows the published ISO/IEC 15417 patterns (same data as python-barcode's table).
const CODE128_PATTERNS: [&str; 106] = [
    "11011001100",
    "11001101100",
    "11001100110",
    "10010011000",
    "10010001100",
    "10001001100",
    "10011001000",
    "10011000100",
    "10001100100",
    "11001001000",
    "11001000100",
    "11000100100",
    "10110011100",
    "10011011100",
    "10011001110",
    "10111001100",
    "10011101100",
    "10011100110",
    "11001110010",
    "11001011100",
    "11001001110",
    "11011100100",
    "11001110100",
    "11101101110",
    "11101001100",
    "11100101100",
    "11100100110",
    "11101100100",
    "11100110100",
    "11100110010",
    "11011011000",
    "11011000110",
    "11000110110",
    "10100011000",
    "10001011000",
    "10001000110",
    "10110001000",
    "10001101000",
    "10001100010",
    "11010001000",
    "11000101000",
    "11000100010",
    "10110111000",
    "10110001110",
    "10001101110",
    "10111011000",
    "10111000110",
    "10001110110",
    "11101110110",
    "11010001110",
    "11000101110",
    "11011101000",
    "11011100010",
    "11011101110",
    "11101011000",
    "11101000110",
    "11100010110",
    "11101101000",
    "11101100010",
    "11100011010",
    "11101111010",
    "11001000010",
    "11110001010",
    "10100110000",
    "10100001100",
    "10010110000",
    "10010000110",
    "10000101100",
    "10000100110",
    "10110010000",
    "10110000100",
    "10011010000",
    "10011000010",
    "10000110100",
    "10000110010",
    "11000010010",
    "11001010000",
    "11110111010",
    "11000010100",
    "10001111010",
    "10100111100",
    "10010111100",
    "10010011110",
    "10111100100",
    "10011110100",
    "10011110010",
    "11110100100",
    "11110010100",
    "11110010010",
    "11011011110",
    "11011110110",
    "11110110110",
    "10101111000",
    "10100011110",
    "10001011110",
    "10111101000",
    "10111100010",
    "11110101000",
    "11110100010",
    "10111011110",
    "10111101110",
    "11101011110",
    "11110101110",
    "11010000100",
    "11010010000",
    "11010011100",
];

const CODE128_STOP: &str = "1100011101011";
const START_B: u16 = 104;
const START_C: u16 = 105;

fn code128(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let data = request.data;
    if data.is_empty() {
        return Err(Error::InvalidInput("empty Code 128 payload".into()));
    }
    let mut values: Vec<u16> = Vec::new();
    let start;
    if data.iter().all(u8::is_ascii_digit) && data.len() % 2 == 0 {
        start = START_C;
        for pair in data.chunks(2) {
            let value = (pair[0] - b'0') as u16 * 10 + (pair[1] - b'0') as u16;
            values.push(value);
        }
    } else {
        start = START_B;
        for &byte in data {
            if !(32..=126).contains(&byte) {
                return Err(Error::InvalidInput(format!(
                    "byte {byte} is outside Code 128 set B"
                )));
            }
            values.push((byte - 32) as u16);
        }
    }

    let mut checksum: u32 = start as u32;
    for (index, value) in values.iter().enumerate() {
        checksum += *value as u32 * (index as u32 + 1);
    }
    let check = (checksum % 103) as u16;

    let mut bits = String::new();
    bits.push_str(CODE128_PATTERNS[start as usize]);
    for value in &values {
        bits.push_str(CODE128_PATTERNS[*value as usize]);
    }
    bits.push_str(CODE128_PATTERNS[check as usize]);
    bits.push_str(CODE128_STOP);

    let grid = grid_from_bits(&bits);
    Ok(Symbol {
        symbology: request.symbology,
        grid,
        quiet_zone: if request.options.quiet_zone.modules == 0 {
            QuietZone::new(10)
        } else {
            request.options.quiet_zone
        },
        payload: data.to_vec(),
        human_readable: Some(String::from_utf8_lossy(data).into_owned()),
    })
}

const EAN_L: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011",
    "0110111", "0001011",
];
const EAN_R: [&str; 10] = [
    "1110010", "1100110", "1101100", "1000010", "1011100", "1001110", "1010000", "1000100",
    "1001000", "1110100",
];
const EAN_G: [&str; 10] = [
    "0100111", "0110011", "0011011", "0100001", "0011101", "0111001", "0000101", "0010001",
    "0001001", "0010111",
];
const EAN_PARITY: [&str; 10] = [
    "LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG", "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL",
    "LGGLGL",
];

fn ean13(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = std::str::from_utf8(request.data)
        .map_err(|_| Error::InvalidInput("EAN-13 payload must be ASCII digits".into()))?;
    if !text.chars().all(|c| c.is_ascii_digit()) {
        return Err(Error::InvalidInput("EAN-13 payload must be digits".into()));
    }
    let mut digits: Vec<u8> = text.bytes().map(|b| b - b'0').collect();
    match digits.len() {
        12 => digits.push(mod10_check_digit(&digits)),
        13 => {
            let check = mod10_check_digit(&digits[..12]);
            if digits[12] != check {
                return Err(Error::InvalidInput(format!(
                    "EAN-13 check digit is {}, expected {check}",
                    digits[12]
                )));
            }
        }
        n => {
            return Err(Error::InvalidInput(format!(
                "EAN-13 needs 12 or 13 digits, got {n}"
            )))
        }
    }

    let parity = EAN_PARITY[digits[0] as usize];
    let mut bits = String::from("101");
    for (index, digit) in digits[1..7].iter().enumerate() {
        let pattern = if parity.as_bytes()[index] == b'L' {
            EAN_L[*digit as usize]
        } else {
            EAN_G[*digit as usize]
        };
        bits.push_str(pattern);
    }
    bits.push_str("01010");
    for digit in &digits[7..13] {
        bits.push_str(EAN_R[*digit as usize]);
    }
    bits.push_str("101");

    let human: String = digits.iter().map(|d| (b'0' + d) as char).collect();
    Ok(Symbol {
        symbology: Symbology::Ean13,
        grid: grid_from_bits(&bits),
        quiet_zone: QuietZone::new(11),
        payload: human.clone().into_bytes(),
        human_readable: Some(human),
    })
}

fn grid_from_bits(bits: &str) -> ModuleGrid {
    let mut grid = ModuleGrid::new(bits.len() as u16, 1);
    for (x, byte) in bits.bytes().enumerate() {
        grid.set(x as u16, 0, byte == b'1');
    }
    grid
}

/// GS1 mod-10 check digit over digits without the check digit.
pub fn mod10_check_digit(digits: &[u8]) -> u8 {
    let mut sum = 0u32;
    for (index, digit) in digits.iter().rev().enumerate() {
        let weight = if index % 2 == 0 { 3 } else { 1 };
        sum += *digit as u32 * weight;
    }
    ((10 - (sum % 10)) % 10) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use batchmark_contracts::symbology::EncodeOptions;

    fn request(symbology: Symbology, data: &[u8]) -> Symbol {
        encode(&EncodeRequest {
            symbology,
            data,
            options: EncodeOptions::default(),
        })
        .expect("encode")
    }

    #[test]
    fn code128_starts_with_start_b_and_stop() {
        let symbol = request(Symbology::Code128, b"ABC123");
        let width = symbol.grid.width as usize;
        let bits: String = (0..width)
            .map(|x| {
                if symbol.grid.get(x as u16, 0) {
                    '1'
                } else {
                    '0'
                }
            })
            .collect();
        assert!(bits.starts_with(CODE128_PATTERNS[START_B as usize]));
        assert!(bits.ends_with(CODE128_STOP));
    }

    #[test]
    fn ean13_computes_and_verifies_check_digit() {
        let symbol = request(Symbology::Ean13, b"9781861972712");
        assert_eq!(symbol.grid.width, 95);
        assert_eq!(symbol.human_readable.as_deref(), Some("9781861972712"));
        assert!(encode(&EncodeRequest {
            symbology: Symbology::Ean13,
            data: b"9781861972713",
            options: EncodeOptions::default(),
        })
        .is_err());
    }

    #[test]
    fn mod10_known_values() {
        assert_eq!(
            mod10_check_digit(&[0, 9, 5, 0, 1, 1, 0, 1, 5, 3, 0, 0, 0]),
            3
        );
        assert_eq!(mod10_check_digit(&[4, 0, 0, 6, 3, 8, 1, 3, 3, 3, 9, 3]), 1);
    }
}
