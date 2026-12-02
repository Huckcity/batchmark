//! Symbology engine: production encoders for the J1 judged symbologies.
//!
//! Encoders produce a [`ModuleGrid`] plus quiet zone, payload and human-readable text.
//! Decoding is judged externally (ZXing-C++ and zbar) by `bench/judges/symbology`; the
//! in-process [`SymbologyEngine::decode`] remains unimplemented until it is in scope.

use batchmark_contracts::render::Raster;
use batchmark_contracts::symbology::{
    DecodeOptions, Decoded, EccLevel, EncodeRequest, ModuleGrid, QuietZone, Symbol, Symbology,
};
use batchmark_contracts::{Error, Result, SymbologyEngine};

pub struct Engine;

/// Symbologies [`encode`] renders that J1 can judge against an independent decoder.
///
/// MSI is encoded but deliberately absent: neither ZXing-C++ nor zbar decodes MSI, so it has no
/// independent oracle and cannot meet the J1 in-spec gate.
pub const SUPPORTED: &[Symbology] = &[
    Symbology::Code128,
    Symbology::Gs1_128,
    Symbology::Code39,
    Symbology::Code93,
    Symbology::Itf,
    Symbology::Itf14,
    Symbology::Ean13,
    Symbology::Ean8,
    Symbology::UpcA,
    Symbology::UpcE,
    Symbology::Codabar,
    Symbology::Qr,
    Symbology::DataMatrix,
];

impl SymbologyEngine for Engine {
    fn supported(&self) -> &'static [Symbology] {
        SUPPORTED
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
        Symbology::Code128 => code128(request, false),
        Symbology::Gs1_128 => code128(request, true),
        Symbology::Code39 => code39(request),
        Symbology::Code93 => code93(request),
        Symbology::Itf => itf(request),
        Symbology::Itf14 => itf14(request),
        Symbology::Ean13 => ean13(request),
        Symbology::Ean8 => ean8(request),
        Symbology::UpcA => upc_a(request),
        Symbology::UpcE => upc_e(request),
        Symbology::Codabar => codabar(request),
        Symbology::Msi => msi(request),
        Symbology::Qr => qr(request),
        Symbology::DataMatrix => data_matrix(request),
        other => Err(Error::Unsupported(format!(
            "{} is not implemented yet",
            other.name()
        ))),
    }
}

fn ascii<'a>(data: &'a [u8], symbology: &str) -> Result<&'a str> {
    std::str::from_utf8(data)
        .map_err(|_| Error::InvalidInput(format!("{symbology} payload must be ASCII")))
}

fn digits(text: &str, symbology: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len());
    for ch in text.chars() {
        if !ch.is_ascii_digit() {
            return Err(Error::InvalidInput(format!(
                "{symbology} payload must be digits"
            )));
        }
        out.push(ch as u8 - b'0');
    }
    Ok(out)
}

fn digits_string(digits: &[u8]) -> String {
    digits.iter().map(|digit| (b'0' + digit) as char).collect()
}

fn quiet_zone(request: &EncodeRequest<'_>, default: u8) -> QuietZone {
    if request.options.quiet_zone.modules == 0 {
        QuietZone::new(default)
    } else {
        request.options.quiet_zone
    }
}

fn linear(
    request: &EncodeRequest<'_>,
    bits: &str,
    quiet: u8,
    payload: Vec<u8>,
    human_readable: Option<String>,
) -> Symbol {
    Symbol {
        symbology: request.symbology,
        grid: grid_from_bits(bits),
        quiet_zone: quiet_zone(request, quiet),
        payload,
        human_readable,
    }
}

// -------------------------------------------------------------------------------------------
// Code 128 / GS1-128 (ISO/IEC 15417)
// -------------------------------------------------------------------------------------------

// Module patterns for values 0..=105. Values 103/104/105 are Start A/B/C.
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
const CODE128_START_B: u16 = 104;
const CODE128_START_C: u16 = 105;
const CODE128_CODE_C: u16 = 99;
const CODE128_CODE_B: u16 = 100;
const CODE128_FNC1: u16 = 102;

fn code128(request: &EncodeRequest<'_>, gs1: bool) -> Result<Symbol> {
    let data = if gs1 {
        gs1_element_string(request.data)?
    } else {
        request.data.to_vec()
    };
    if data.is_empty() {
        return Err(Error::InvalidInput("empty Code 128 payload".into()));
    }

    let all_even_digits = !gs1 && data.iter().all(u8::is_ascii_digit) && data.len() % 2 == 0;
    let starts_with_pair =
        gs1 && data.len() >= 2 && data[0].is_ascii_digit() && data[1].is_ascii_digit();
    let start = if all_even_digits || starts_with_pair {
        CODE128_START_C
    } else {
        CODE128_START_B
    };

    let mut values: Vec<u16> = Vec::with_capacity(data.len() + 1);
    if gs1 {
        values.push(CODE128_FNC1);
    }
    let mut in_set_c = start == CODE128_START_C;
    let mut index = 0usize;
    while index < data.len() {
        let byte = data[index];
        if gs1 && byte == 0x1d {
            // Group separator: FNC1 ends the current variable-length field.
            values.push(CODE128_FNC1);
            index += 1;
            continue;
        }
        if in_set_c {
            let pair = index + 1 < data.len()
                && data[index].is_ascii_digit()
                && data[index + 1].is_ascii_digit();
            if pair {
                let value = (data[index] - b'0') as u16 * 10 + (data[index + 1] - b'0') as u16;
                values.push(value);
                index += 2;
            } else {
                values.push(CODE128_CODE_B);
                in_set_c = false;
            }
            continue;
        }
        if !(32..=126).contains(&byte) {
            return Err(Error::InvalidInput(format!(
                "byte {byte} is outside Code 128 set B"
            )));
        }
        let digit_run = data[index..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digit_run >= 4 {
            if digit_run % 2 == 1 {
                values.push((byte - 32) as u16);
                index += 1;
            }
            values.push(CODE128_CODE_C);
            in_set_c = true;
        } else {
            values.push((byte - 32) as u16);
            index += 1;
        }
    }

    let mut checksum: u32 = start as u32;
    for (position, value) in values.iter().enumerate() {
        checksum += *value as u32 * (position as u32 + 1);
    }
    let check = (checksum % 103) as u16;

    let mut bits = String::with_capacity((values.len() + 3) * 11);
    bits.push_str(CODE128_PATTERNS[start as usize]);
    for value in &values {
        bits.push_str(CODE128_PATTERNS[*value as usize]);
    }
    bits.push_str(CODE128_PATTERNS[check as usize]);
    bits.push_str(CODE128_STOP);

    let human = std::str::from_utf8(&data)
        .map(|text| {
            if gs1 && text.contains('\u{1d}') {
                text.replace('\u{1d}', "")
            } else {
                text.to_string()
            }
        })
        .ok();
    Ok(linear(request, &bits, 10, data, human))
}

/// Parse GS1 element-string input into the bytes to encode.
///
/// Accepts either the bracketed AI form (`[01]12345678901231[10]ABC123`, the form zint and
/// humans use) or a raw element string where variable-length fields are separated by `0x1d`.
/// Brackets are removed; every field boundary except the first becomes an FNC1 separator.
fn gs1_element_string(data: &[u8]) -> Result<Vec<u8>> {
    let text = ascii(data, "GS1-128")?;
    if !text.contains('[') && !text.contains(']') {
        return Ok(data.to_vec());
    }
    let mut out = Vec::with_capacity(text.len());
    let mut rest = text;
    let mut first = true;
    while let Some(open) = rest.find('[') {
        if open != 0 {
            return Err(Error::InvalidInput(
                "GS1 bracketed data must start every field with '['".into(),
            ));
        }
        let close = rest
            .find(']')
            .ok_or_else(|| Error::InvalidInput("GS1 AI is missing its closing ']'".into()))?;
        let ai = &rest[1..close];
        if ai.is_empty() || !ai.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(Error::InvalidInput(format!("GS1 AI {ai:?} is not numeric")));
        }
        rest = &rest[close + 1..];
        let next = rest.find('[').unwrap_or(rest.len());
        let value = &rest[..next];
        if !first {
            out.push(0x1d);
        }
        out.extend_from_slice(ai.as_bytes());
        out.extend_from_slice(value.as_bytes());
        first = false;
        rest = &rest[next..];
    }
    if !rest.is_empty() {
        return Err(Error::InvalidInput(
            "GS1 bracketed data has trailing bytes outside a field".into(),
        ));
    }
    Ok(out)
}

// -------------------------------------------------------------------------------------------
// Code 39
// -------------------------------------------------------------------------------------------

/// Code 39 element widths: bit 8 is the first bar, 1 = wide (2 modules), 0 = narrow (1 module).
const CODE39_PATTERNS: [(char, u16); 44] = [
    ('0', 0x034),
    ('1', 0x121),
    ('2', 0x061),
    ('3', 0x160),
    ('4', 0x031),
    ('5', 0x130),
    ('6', 0x070),
    ('7', 0x025),
    ('8', 0x124),
    ('9', 0x064),
    ('A', 0x109),
    ('B', 0x049),
    ('C', 0x148),
    ('D', 0x019),
    ('E', 0x118),
    ('F', 0x058),
    ('G', 0x00d),
    ('H', 0x10c),
    ('I', 0x04c),
    ('J', 0x01c),
    ('K', 0x103),
    ('L', 0x043),
    ('M', 0x142),
    ('N', 0x013),
    ('O', 0x112),
    ('P', 0x052),
    ('Q', 0x007),
    ('R', 0x106),
    ('S', 0x046),
    ('T', 0x016),
    ('U', 0x181),
    ('V', 0x0c1),
    ('W', 0x1c0),
    ('X', 0x091),
    ('Y', 0x190),
    ('Z', 0x0d0),
    ('-', 0x085),
    ('.', 0x184),
    (' ', 0x0c4),
    ('$', 0x0a8),
    ('/', 0x0a2),
    ('+', 0x08a),
    ('%', 0x02a),
    ('*', 0x094),
];

fn code39_pattern(ch: char) -> Option<u16> {
    CODE39_PATTERNS
        .iter()
        .find(|(candidate, _)| *candidate == ch)
        .map(|(_, pattern)| *pattern)
}

fn code39_char_bits(ch: char) -> String {
    let pattern = code39_pattern(ch).expect("code39 pattern exists");
    let mut bits = String::with_capacity(16);
    let mut dark = true;
    for element in 0..9 {
        let wide = (pattern >> (8 - element)) & 1 == 1;
        let width = if wide { 2 } else { 1 };
        for _ in 0..width {
            bits.push(if dark { '1' } else { '0' });
        }
        dark = !dark;
    }
    bits
}

fn code39(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "Code 39")?.to_ascii_uppercase();
    if text.is_empty() {
        return Err(Error::InvalidInput("empty Code 39 payload".into()));
    }
    if text.contains('*') {
        return Err(Error::InvalidInput(
            "Code 39 payload must not contain the '*' guard".into(),
        ));
    }
    let mut bits = String::new();
    for ch in std::iter::once('*')
        .chain(text.chars())
        .chain(std::iter::once('*'))
    {
        if code39_pattern(ch).is_none() {
            return Err(Error::InvalidInput(format!(
                "character {ch:?} is not in Code 39"
            )));
        }
        bits.push_str(&code39_char_bits(ch));
        bits.push('0'); // inter-character gap after every symbol, as zint emits it
    }
    Ok(linear(
        request,
        &bits,
        10,
        text.clone().into_bytes(),
        Some(text),
    ))
}

// -------------------------------------------------------------------------------------------
// Code 93
// -------------------------------------------------------------------------------------------

/// Code 93 symbol patterns by value (0-9, A-Z, - . space $ / + %, shift chars, then '*').
const CODE93_PATTERNS: [u16; 48] = [
    0x114, 0x148, 0x144, 0x142, 0x128, 0x124, 0x122, 0x150, 0x112, 0x10a, // 0-9
    0x1a8, 0x1a4, 0x1a2, 0x194, 0x192, 0x18a, 0x168, 0x164, 0x162, 0x134, // A-J
    0x11a, 0x158, 0x14c, 0x146, 0x12c, 0x116, 0x1b4, 0x1b2, 0x1ac, 0x1a6, // K-T
    0x196, 0x19a, 0x16c, 0x166, 0x136, 0x13a, // U-Z
    0x12e, 0x1d4, 0x1d2, 0x1ca, 0x16e, 0x176, 0x1ae, // - . space $ / + %
    0x126, 0x1da, 0x1d6, 0x132, // ($) (%) (/) (+)
    0x15e, // start/stop '*'
];

fn code93_value(ch: char) -> Option<u8> {
    Some(match ch {
        '0'..='9' => ch as u8 - b'0',
        'A'..='Z' => ch as u8 - b'A' + 10,
        '-' => 36,
        '.' => 37,
        ' ' => 38,
        '$' => 39,
        '/' => 40,
        '+' => 41,
        '%' => 42,
        _ => return None,
    })
}

fn code93_check(values: &[u8], max_weight: usize) -> u8 {
    let mut sum = 0u32;
    for (position, value) in values.iter().rev().enumerate() {
        let weight = position % max_weight + 1;
        sum += *value as u32 * weight as u32;
    }
    (sum % 47) as u8
}

fn code93_pattern_bits(pattern: u16) -> String {
    (0..9)
        .map(|element| {
            if (pattern >> (8 - element)) & 1 == 1 {
                '1'
            } else {
                '0'
            }
        })
        .collect()
}

fn code93(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "Code 93")?.to_ascii_uppercase();
    if text.is_empty() {
        return Err(Error::InvalidInput("empty Code 93 payload".into()));
    }
    let mut values = Vec::with_capacity(text.len());
    for ch in text.chars() {
        let value = code93_value(ch)
            .ok_or_else(|| Error::InvalidInput(format!("character {ch:?} is not in Code 93")))?;
        values.push(value);
    }
    let check_c = code93_check(&values, 20);
    let mut with_check_c = values.clone();
    with_check_c.push(check_c);
    let check_k = code93_check(&with_check_c, 15);

    let mut bits = String::with_capacity((values.len() + 4) * 9 + 1);
    bits.push_str(&code93_pattern_bits(CODE93_PATTERNS[47]));
    for value in &values {
        bits.push_str(&code93_pattern_bits(CODE93_PATTERNS[*value as usize]));
    }
    bits.push_str(&code93_pattern_bits(CODE93_PATTERNS[check_c as usize]));
    bits.push_str(&code93_pattern_bits(CODE93_PATTERNS[check_k as usize]));
    bits.push_str(&code93_pattern_bits(CODE93_PATTERNS[47]));
    bits.push('1'); // termination bar
    Ok(linear(
        request,
        &bits,
        10,
        text.clone().into_bytes(),
        Some(text),
    ))
}

// -------------------------------------------------------------------------------------------
// Interleaved 2 of 5 and ITF-14
// -------------------------------------------------------------------------------------------

/// Element widths per digit: 2 wide (3 modules) and 3 narrow (1 module) elements.
const ITF_PATTERNS: [[u8; 5]; 10] = [
    [1, 1, 3, 3, 1],
    [3, 1, 1, 1, 3],
    [1, 3, 1, 1, 3],
    [3, 3, 1, 1, 1],
    [1, 1, 3, 1, 3],
    [3, 1, 3, 1, 1],
    [1, 3, 3, 1, 1],
    [1, 1, 1, 3, 3],
    [3, 1, 1, 3, 1],
    [1, 3, 1, 3, 1],
];

fn itf_bits(values: &[u8]) -> Result<String> {
    if values.is_empty() || values.len() % 2 != 0 {
        return Err(Error::InvalidInput(
            "ITF needs a non-empty, even number of digits".into(),
        ));
    }
    let mut bits = String::with_capacity(4 + values.len() * 9 + 5);
    bits.push_str("1010"); // start
    for pair in values.chunks(2) {
        let bars = &ITF_PATTERNS[pair[0] as usize];
        let spaces = &ITF_PATTERNS[pair[1] as usize];
        for element in 0..5 {
            for _ in 0..bars[element] {
                bits.push('1');
            }
            for _ in 0..spaces[element] {
                bits.push('0');
            }
        }
    }
    bits.push_str("11101"); // stop: wide bar, narrow space, narrow bar
    Ok(bits)
}

fn itf(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "ITF")?;
    let values = digits(text, "ITF")?;
    let bits = itf_bits(&values)?;
    Ok(linear(
        request,
        &bits,
        10,
        text.as_bytes().to_vec(),
        Some(text.to_string()),
    ))
}

fn itf14(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "ITF-14")?;
    let mut values = digits(text, "ITF-14")?;
    match values.len() {
        13 => values.push(mod10_check_digit(&values)),
        14 => {
            let check = mod10_check_digit(&values[..13]);
            if values[13] != check {
                return Err(Error::InvalidInput(format!(
                    "ITF-14 check digit is {}, expected {check}",
                    values[13]
                )));
            }
        }
        count => {
            return Err(Error::InvalidInput(format!(
                "ITF-14 needs 13 or 14 digits, got {count}"
            )))
        }
    }
    let human = digits_string(&values);
    let bits = itf_bits(&values)?;
    Ok(linear(
        request,
        &bits,
        10,
        human.clone().into_bytes(),
        Some(human),
    ))
}

// -------------------------------------------------------------------------------------------
// EAN-13, EAN-8, UPC-A, UPC-E
// -------------------------------------------------------------------------------------------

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
    let text = ascii(request.data, "EAN-13")?;
    let mut values = digits(text, "EAN-13")?;
    match values.len() {
        12 => values.push(mod10_check_digit(&values)),
        13 => {
            let check = mod10_check_digit(&values[..12]);
            if values[12] != check {
                return Err(Error::InvalidInput(format!(
                    "EAN-13 check digit is {}, expected {check}",
                    values[12]
                )));
            }
        }
        count => {
            return Err(Error::InvalidInput(format!(
                "EAN-13 needs 12 or 13 digits, got {count}"
            )))
        }
    }

    let parity = EAN_PARITY[values[0] as usize];
    let mut bits = String::from("101");
    for (index, digit) in values[1..7].iter().enumerate() {
        if parity.as_bytes()[index] == b'L' {
            bits.push_str(EAN_L[*digit as usize]);
        } else {
            bits.push_str(EAN_G[*digit as usize]);
        }
    }
    bits.push_str("01010");
    for digit in &values[7..13] {
        bits.push_str(EAN_R[*digit as usize]);
    }
    bits.push_str("101");

    let human = digits_string(&values);
    Ok(linear(
        request,
        &bits,
        11,
        human.clone().into_bytes(),
        Some(human),
    ))
}

fn ean8(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "EAN-8")?;
    let mut values = digits(text, "EAN-8")?;
    match values.len() {
        7 => values.push(mod10_check_digit(&values)),
        8 => {
            let check = mod10_check_digit(&values[..7]);
            if values[7] != check {
                return Err(Error::InvalidInput(format!(
                    "EAN-8 check digit is {}, expected {check}",
                    values[7]
                )));
            }
        }
        count => {
            return Err(Error::InvalidInput(format!(
                "EAN-8 needs 7 or 8 digits, got {count}"
            )))
        }
    }

    let mut bits = String::from("101");
    for digit in &values[..4] {
        bits.push_str(EAN_L[*digit as usize]);
    }
    bits.push_str("01010");
    for digit in &values[4..] {
        bits.push_str(EAN_R[*digit as usize]);
    }
    bits.push_str("101");

    let human = digits_string(&values);
    Ok(linear(
        request,
        &bits,
        7,
        human.clone().into_bytes(),
        Some(human),
    ))
}

fn upc_a(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "UPC-A")?;
    let mut values = digits(text, "UPC-A")?;
    match values.len() {
        11 => values.push(mod10_check_digit(&values)),
        12 => {
            let check = mod10_check_digit(&values[..11]);
            if values[11] != check {
                return Err(Error::InvalidInput(format!(
                    "UPC-A check digit is {}, expected {check}",
                    values[11]
                )));
            }
        }
        count => {
            return Err(Error::InvalidInput(format!(
                "UPC-A needs 11 or 12 digits, got {count}"
            )))
        }
    }

    let mut bits = String::from("101");
    for digit in &values[..6] {
        bits.push_str(EAN_L[*digit as usize]);
    }
    bits.push_str("01010");
    for digit in &values[6..] {
        bits.push_str(EAN_R[*digit as usize]);
    }
    bits.push_str("101");

    let human = digits_string(&values);
    Ok(linear(
        request,
        &bits,
        9,
        human.clone().into_bytes(),
        Some(human),
    ))
}

fn upc_e_expand(number_system: u8, values: &[u8]) -> Vec<u8> {
    let d = values;
    let mut expanded = Vec::with_capacity(11);
    expanded.push(number_system);
    match d[5] {
        0..=2 => {
            expanded.extend_from_slice(&[d[0], d[1], d[5], 0, 0, 0, 0, d[2], d[3], d[4]]);
        }
        3 => {
            expanded.extend_from_slice(&[d[0], d[1], d[2], 0, 0, 0, 0, 0, d[3], d[4]]);
        }
        4 => {
            expanded.extend_from_slice(&[d[0], d[1], d[2], d[3], 0, 0, 0, 0, 0, d[4]]);
        }
        _ => {
            expanded.extend_from_slice(&[d[0], d[1], d[2], d[3], d[4], 0, 0, 0, 0, d[5]]);
        }
    }
    expanded
}

fn upc_e_parity(number_system: u8, check: u8) -> Vec<char> {
    let flip = |ch: char| if ch == 'L' { 'G' } else { 'L' };
    let mut parity: Vec<char> = if check == 0 {
        // The all-G pattern is reserved for the check digit: 0 uses a special table.
        "GGGLLL".chars().collect()
    } else {
        EAN_PARITY[check as usize].chars().map(flip).collect()
    };
    if number_system == 1 {
        parity = parity.into_iter().map(flip).collect();
    }
    parity
}

fn upc_e(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "UPC-E")?;
    let values = digits(text, "UPC-E")?;
    let (number_system, data, given_check) = match values.len() {
        6 => (0u8, values.clone(), None),
        7 => {
            if values[0] > 1 {
                return Err(Error::InvalidInput(
                    "UPC-E number system must be 0 or 1".into(),
                ));
            }
            (values[0], values[1..].to_vec(), None)
        }
        8 => {
            if values[0] > 1 {
                return Err(Error::InvalidInput(
                    "UPC-E number system must be 0 or 1".into(),
                ));
            }
            (values[0], values[1..7].to_vec(), Some(values[7]))
        }
        count => {
            return Err(Error::InvalidInput(format!(
                "UPC-E needs 6, 7 or 8 digits, got {count}"
            )))
        }
    };
    let expanded = upc_e_expand(number_system, &data);
    let check = mod10_check_digit(&expanded);
    if let Some(given) = given_check {
        if given != check {
            return Err(Error::InvalidInput(format!(
                "UPC-E check digit is {given}, expected {check}"
            )));
        }
    }

    let parity = upc_e_parity(number_system, check);
    let mut bits = String::from("101");
    for (digit, parity) in data.iter().zip(parity.iter()) {
        if *parity == 'L' {
            bits.push_str(EAN_L[*digit as usize]);
        } else {
            bits.push_str(EAN_G[*digit as usize]);
        }
    }
    bits.push_str("010101");

    let mut human = String::with_capacity(8);
    human.push((b'0' + number_system) as char);
    human.push_str(&digits_string(&data));
    human.push((b'0' + check) as char);
    Ok(linear(
        request,
        &bits,
        9,
        human.clone().into_bytes(),
        Some(human),
    ))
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

// -------------------------------------------------------------------------------------------
// Codabar
// -------------------------------------------------------------------------------------------

/// Codabar element widths: bit 6 is the first bar, 1 = wide (2 modules), 0 = narrow (1 module).
const CODABAR_PATTERNS: [(char, u8); 20] = [
    ('0', 0x003),
    ('1', 0x006),
    ('2', 0x009),
    ('3', 0x060),
    ('4', 0x012),
    ('5', 0x042),
    ('6', 0x021),
    ('7', 0x024),
    ('8', 0x030),
    ('9', 0x048),
    ('-', 0x00c),
    ('$', 0x018),
    (':', 0x045),
    ('/', 0x051),
    ('.', 0x054),
    ('+', 0x015),
    ('A', 0x01a),
    ('B', 0x029),
    ('C', 0x00b),
    ('D', 0x00e),
];

fn codabar_pattern(ch: char) -> Option<u8> {
    CODABAR_PATTERNS
        .iter()
        .find(|(candidate, _)| *candidate == ch)
        .map(|(_, pattern)| *pattern)
}

fn codabar_guard(ch: char) -> bool {
    matches!(ch, 'A'..='D')
}

fn codabar(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "Codabar")?.to_ascii_uppercase();
    if text.is_empty() {
        return Err(Error::InvalidInput("empty Codabar payload".into()));
    }
    let chars: Vec<char> = text.chars().collect();
    let first = chars[0];
    let last = *chars.last().expect("non-empty");
    if codabar_guard(first) != codabar_guard(last) {
        return Err(Error::InvalidInput(
            "Codabar needs both a start and a stop character, or neither".into(),
        ));
    }
    let encoded = if codabar_guard(first) {
        text
    } else {
        format!("A{text}A")
    };
    let encoded_chars: Vec<char> = encoded.chars().collect();
    if encoded_chars.len() < 3 {
        return Err(Error::InvalidInput(
            "Codabar needs at least one data character".into(),
        ));
    }
    let mut bits = String::new();
    for ch in encoded_chars {
        let pattern = codabar_pattern(ch)
            .ok_or_else(|| Error::InvalidInput(format!("character {ch:?} is not in Codabar")))?;
        let mut dark = true;
        for element in 0..7 {
            let wide = (pattern >> (6 - element)) & 1 == 1;
            let width = if wide { 2 } else { 1 };
            for _ in 0..width {
                bits.push(if dark { '1' } else { '0' });
            }
            dark = !dark;
        }
        bits.push('0'); // inter-character gap
    }
    Ok(linear(
        request,
        &bits,
        10,
        encoded.clone().into_bytes(),
        Some(encoded),
    ))
}

// -------------------------------------------------------------------------------------------
// MSI (Modified Plessey). Encoded for completeness; not J1-judged (no external decoder).
// -------------------------------------------------------------------------------------------

fn msi(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let text = ascii(request.data, "MSI")?;
    let values = digits(text, "MSI")?;
    if values.is_empty() {
        return Err(Error::InvalidInput("empty MSI payload".into()));
    }
    let mut bits = String::with_capacity(3 + values.len() * 12 + 4);
    bits.push_str("110"); // start
    for digit in &values {
        for bit in 0..4 {
            let set = (digit >> (3 - bit)) & 1 == 1;
            bits.push_str(if set { "110" } else { "100" });
        }
    }
    bits.push_str("1001"); // stop
    Ok(linear(
        request,
        &bits,
        10,
        text.as_bytes().to_vec(),
        Some(text.to_string()),
    ))
}

// -------------------------------------------------------------------------------------------
// Data Matrix ECC200 (ASCII mode; square single-block sizes 10x10 to 48x48)
// -------------------------------------------------------------------------------------------

/// Square ECC200 sizes with a single Reed-Solomon block: `(data codewords, error codewords,
/// data-region dimension including finder/clock, regions per axis)`.
///
/// Sizes with more than 255 total codewords need interleaved RS blocks; those are out of scope
/// and are rejected with `InvalidInput` rather than mis-encoded.
const DM_SYMBOLS: [(u8, u8, u8, u8); 14] = [
    (3, 5, 10, 1),
    (5, 7, 12, 1),
    (8, 10, 14, 1),
    (12, 12, 16, 1),
    (18, 14, 18, 1),
    (22, 18, 20, 1),
    (30, 20, 22, 1),
    (36, 24, 24, 1),
    (44, 28, 26, 1),
    (62, 36, 16, 2),
    (86, 42, 18, 2),
    (114, 48, 20, 2),
    (144, 56, 22, 2),
    (174, 68, 24, 2),
];

/// ECC200 ASCII-mode encoding (ISO/IEC 16022 mode 1), with digit-pair compaction.
fn dm_ascii(data: &[u8]) -> Vec<u8> {
    let mut codewords = Vec::with_capacity(data.len());
    let mut index = 0usize;
    while index < data.len() {
        let byte = data[index];
        if byte.is_ascii_digit() && index + 1 < data.len() && data[index + 1].is_ascii_digit() {
            let pair = (byte - b'0') as u16 * 10 + (data[index + 1] - b'0') as u16;
            codewords.push((130 + pair) as u8);
            index += 2;
        } else if byte <= 127 {
            codewords.push(byte + 1);
            index += 1;
        } else {
            codewords.push(235); // upper shift
            codewords.push(byte - 128 + 1);
            index += 1;
        }
    }
    codewords
}

/// GS1 Data Matrix: FNC1 (codeword 232) starts the symbol and separates variable-length
/// element fields. The 0x1D group separators produced by the GS1 layer map to that codeword.
fn gs1_dm_codewords(data: &[u8]) -> Vec<u8> {
    let mut codewords = Vec::with_capacity(data.len() + 1);
    codewords.push(232);
    let mut first = true;
    for field in data.split(|byte| *byte == 0x1d) {
        if !first {
            codewords.push(232);
        }
        codewords.extend(dm_ascii(field));
        first = false;
    }
    codewords
}

/// Pad to capacity with the 253-state randomising algorithm.
fn dm_pad(codewords: &mut Vec<u8>, capacity: usize) {
    if codewords.len() >= capacity {
        return;
    }
    codewords.push(129);
    while codewords.len() < capacity {
        let position = codewords.len() + 1;
        let value = ((149 * position) % 253) + 1;
        let mut pad = 129 + value;
        if pad > 254 {
            pad -= 254;
        }
        codewords.push(pad as u8);
    }
}

struct DmPlacement {
    rows: usize,
    cols: usize,
    cells: Vec<Option<bool>>,
}

impl DmPlacement {
    fn new(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            cells: vec![None; rows * cols],
        }
    }

    /// Place one bit; ECC200 wraps placements that fall outside the data area.
    fn set(&mut self, row: isize, col: isize, bit: bool) {
        let mut row = row;
        let mut col = col;
        if row < 0 {
            row += self.rows as isize;
            col += 4 - ((self.rows + 4) % 8) as isize;
        }
        if col < 0 {
            col += self.cols as isize;
            row += 4 - ((self.cols + 4) % 8) as isize;
        }
        debug_assert!(row >= 0 && col >= 0);
        let index = row as usize * self.cols + col as usize;
        self.cells[index] = Some(bit);
    }

    fn mark(&mut self, row: usize, col: usize, bit: bool) {
        self.cells[row * self.cols + col] = Some(bit);
    }

    fn is_empty(&self, row: usize, col: usize) -> bool {
        self.cells[row * self.cols + col].is_none()
    }

    fn bit(&self, row: usize, col: usize) -> bool {
        self.cells[row * self.cols + col].unwrap_or(false)
    }
}

struct DmBits<'a> {
    codewords: &'a [u8],
    offset: usize,
}

impl DmBits<'_> {
    fn next(&mut self) -> bool {
        let index = self.offset / 8;
        let bit = if index >= self.codewords.len() {
            false
        } else {
            (self.codewords[index] >> (7 - self.offset % 8)) & 1 == 1
        };
        self.offset += 1;
        bit
    }
}

fn dm_corner1(bits: &mut DmBits<'_>, placement: &mut DmPlacement) {
    let rows = placement.rows as isize;
    let cols = placement.cols as isize;
    for offset in 0..3 {
        let bit = bits.next();
        placement.set(rows - 1, offset, bit);
    }
    for offset in 0..2 {
        let bit = bits.next();
        placement.set(0, cols - 2 + offset, bit);
    }
    for offset in 0..3 {
        let bit = bits.next();
        placement.set(offset + 1, cols - 1, bit);
    }
}

fn dm_corner2(bits: &mut DmBits<'_>, placement: &mut DmPlacement) {
    let rows = placement.rows as isize;
    let cols = placement.cols as isize;
    for offset in 0..3 {
        let bit = bits.next();
        placement.set(rows - 3 + offset, 0, bit);
    }
    for offset in 0..4 {
        let bit = bits.next();
        placement.set(0, cols - 4 + offset, bit);
    }
    let bit = bits.next();
    placement.set(1, cols - 1, bit);
}

fn dm_corner3(bits: &mut DmBits<'_>, placement: &mut DmPlacement) {
    let rows = placement.rows as isize;
    let cols = placement.cols as isize;
    for offset in 0..3 {
        let bit = bits.next();
        placement.set(rows - 3 + offset, 0, bit);
    }
    for offset in 0..2 {
        let bit = bits.next();
        placement.set(0, cols - 2 + offset, bit);
    }
    for offset in 0..3 {
        let bit = bits.next();
        placement.set(offset + 1, cols - 1, bit);
    }
}

fn dm_corner4(bits: &mut DmBits<'_>, placement: &mut DmPlacement) {
    let rows = placement.rows as isize;
    let cols = placement.cols as isize;
    let bit = bits.next();
    placement.set(rows - 1, 0, bit);
    let bit = bits.next();
    placement.set(rows - 1, cols - 1, bit);
    for offset in 0..3 {
        let bit = bits.next();
        placement.set(0, cols - 3 + offset, bit);
    }
    for offset in 0..3 {
        let bit = bits.next();
        placement.set(1, cols - 3 + offset, bit);
    }
}

fn dm_utah(bits: &mut DmBits<'_>, placement: &mut DmPlacement, row: isize, col: isize) {
    for (offset_row, offset_col) in [
        (-2, -2),
        (-2, -1),
        (-1, -2),
        (-1, -1),
        (-1, 0),
        (0, -2),
        (0, -1),
        (0, 0),
    ] {
        let bit = bits.next();
        placement.set(row + offset_row, col + offset_col, bit);
    }
}

fn dm_place(placement: &mut DmPlacement, codewords: &[u8]) {
    let rows = placement.rows as isize;
    let cols = placement.cols as isize;
    let mut bits = DmBits {
        codewords,
        offset: 0,
    };
    let mut row: isize = 4;
    let mut col: isize = 0;
    loop {
        if row == rows && col == 0 {
            dm_corner1(&mut bits, placement);
        } else if row == rows - 2 && col == 0 && cols % 4 != 0 {
            dm_corner2(&mut bits, placement);
        } else if row == rows - 2 && col == 0 && cols % 8 == 4 {
            dm_corner3(&mut bits, placement);
        } else if row == rows + 4 && col == 2 && cols % 8 == 0 {
            dm_corner4(&mut bits, placement);
        }

        loop {
            if row < rows && col >= 0 && placement.is_empty(row as usize, col as usize) {
                dm_utah(&mut bits, placement, row, col);
            }
            row -= 2;
            col += 2;
            if row < 0 || col >= cols {
                break;
            }
        }
        row += 1;
        col += 3;

        loop {
            if row >= 0 && col < cols && placement.is_empty(row as usize, col as usize) {
                dm_utah(&mut bits, placement, row, col);
            }
            row += 2;
            col -= 2;
            if row >= rows || col < 0 {
                break;
            }
        }
        row += 3;
        col += 1;
        if row >= rows && col >= cols {
            break;
        }
    }

    // ECC200's fixed 2x2 corner pattern when the last codeword does not fill it.
    if placement.is_empty(placement.rows - 1, placement.cols - 1) {
        placement.mark(placement.rows - 1, placement.cols - 1, true);
        placement.mark(placement.rows - 2, placement.cols - 2, true);
    }
}

fn data_matrix(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let data = request.data;
    if data.is_empty() {
        return Err(Error::InvalidInput("empty Data Matrix payload".into()));
    }
    let mut codewords = if request.options.gs1 {
        gs1_dm_codewords(data)
    } else {
        dm_ascii(data)
    };
    let spec = DM_SYMBOLS
        .iter()
        .copied()
        .find(|(capacity, _, _, _)| codewords.len() <= *capacity as usize)
        .ok_or_else(|| {
            Error::InvalidInput(format!(
                "Data Matrix payload needs {} codewords; single-block ECC200 sizes hold at most 174",
                codewords.len()
            ))
        })?;
    let (data_capacity, ec_capacity, region_dim, regions) = spec;
    dm_pad(&mut codewords, data_capacity as usize);

    let gf = Gf::new(0x12d);
    let ec = rs_encode(&codewords, ec_capacity as usize, 2, &gf);
    let mut stream = codewords;
    stream.extend_from_slice(&ec);

    let data_dim = (region_dim as usize - 2) * regions as usize;
    let mut placement = DmPlacement::new(data_dim, data_dim);
    dm_place(&mut placement, &stream);

    let size = region_dim as usize * regions as usize;
    let mut grid = ModuleGrid::new(size as u16, size as u16);
    for region_row in 0..regions as usize {
        for region_col in 0..regions as usize {
            let origin_y = region_row * region_dim as usize;
            let origin_x = region_col * region_dim as usize;
            for y in 0..region_dim as usize {
                for x in 0..region_dim as usize {
                    let dark = if y == 0 {
                        x % 2 == 0
                    } else if y + 1 == region_dim as usize || x == 0 {
                        true
                    } else if x + 1 == region_dim as usize {
                        y % 2 == 1
                    } else {
                        false
                    };
                    if dark {
                        grid.set((origin_x + x) as u16, (origin_y + y) as u16, true);
                    }
                }
            }
            for y in 0..data_dim / regions as usize {
                for x in 0..data_dim / regions as usize {
                    let global_row = region_row * (data_dim / regions as usize) + y;
                    let global_col = region_col * (data_dim / regions as usize) + x;
                    if placement.bit(global_row, global_col) {
                        grid.set((origin_x + 1 + x) as u16, (origin_y + 1 + y) as u16, true);
                    }
                }
            }
        }
    }

    Ok(Symbol {
        symbology: request.symbology,
        grid,
        quiet_zone: quiet_zone(request, 1),
        payload: data.to_vec(),
        human_readable: Some(String::from_utf8_lossy(data).into_owned()),
    })
}

// -------------------------------------------------------------------------------------------
// QR Code (byte mode, versions 1-10, ECC L/M/Q/H)
// -------------------------------------------------------------------------------------------

/// `(EC codewords per block, group 1 blocks, group 1 data codewords, group 2 blocks,
/// group 2 data codewords)` for one version at one ECC level.
type QrBlockSpec = (u8, u8, u8, u8, u8);

/// Per version and ECC level. Order within a version is L, M, Q, H.
const QR_BLOCKS: [[QrBlockSpec; 4]; 10] = [
    [
        (7, 1, 19, 0, 0),
        (10, 1, 16, 0, 0),
        (13, 1, 13, 0, 0),
        (17, 1, 9, 0, 0),
    ],
    [
        (10, 1, 34, 0, 0),
        (16, 1, 28, 0, 0),
        (22, 1, 22, 0, 0),
        (28, 1, 16, 0, 0),
    ],
    [
        (15, 1, 55, 0, 0),
        (26, 1, 44, 0, 0),
        (18, 2, 17, 0, 0),
        (22, 2, 13, 0, 0),
    ],
    [
        (20, 1, 80, 0, 0),
        (18, 2, 32, 0, 0),
        (26, 2, 24, 0, 0),
        (16, 4, 9, 0, 0),
    ],
    [
        (26, 1, 108, 0, 0),
        (24, 2, 43, 0, 0),
        (18, 2, 15, 2, 16),
        (22, 2, 11, 2, 12),
    ],
    [
        (18, 2, 68, 0, 0),
        (16, 4, 27, 0, 0),
        (24, 4, 19, 0, 0),
        (28, 4, 15, 0, 0),
    ],
    [
        (20, 2, 78, 0, 0),
        (18, 4, 31, 0, 0),
        (18, 2, 14, 4, 15),
        (26, 4, 13, 1, 14),
    ],
    [
        (24, 2, 97, 0, 0),
        (22, 2, 38, 2, 39),
        (22, 4, 18, 2, 19),
        (26, 4, 14, 2, 15),
    ],
    [
        (30, 2, 116, 0, 0),
        (22, 3, 36, 2, 37),
        (20, 4, 16, 4, 17),
        (24, 4, 12, 4, 13),
    ],
    [
        (18, 2, 68, 2, 69),
        (26, 4, 43, 1, 44),
        (24, 6, 19, 2, 20),
        (28, 6, 15, 2, 16),
    ],
];

fn ecc_index(ecc: EccLevel) -> usize {
    match ecc {
        EccLevel::Low => 0,
        EccLevel::Medium => 1,
        EccLevel::Quartile => 2,
        EccLevel::High => 3,
    }
}

fn qr_data_capacity(version: usize, ecc: EccLevel) -> usize {
    let (_, group1_blocks, group1_data, group2_blocks, group2_data) =
        QR_BLOCKS[version - 1][ecc_index(ecc)];
    group1_blocks as usize * group1_data as usize + group2_blocks as usize * group2_data as usize
}

fn qr_choose_version(bytes: usize, ecc: EccLevel, extra_bits: usize) -> Result<(usize, usize)> {
    for version in 1..=10 {
        let capacity = qr_data_capacity(version, ecc);
        let count_bits = if version <= 9 { 8 } else { 16 };
        if extra_bits + 4 + count_bits + 8 * bytes <= capacity * 8 {
            return Ok((version, capacity));
        }
    }
    Err(Error::InvalidInput(format!(
        "QR payload of {bytes} bytes exceeds version 10 at {ecc:?} ECC"
    )))
}

fn push_bits(bits: &mut Vec<bool>, value: u32, count: u32) {
    for shift in (0..count).rev() {
        bits.push((value >> shift) & 1 == 1);
    }
}

struct Gf {
    exp: [u8; 256],
    log: [u8; 256],
}

impl Gf {
    /// Build the field for a primitive polynomial of degree 8 with generator x = 2.
    fn new(polynomial: u16) -> Self {
        let mut exp = [0u8; 256];
        let mut log = [0u8; 256];
        let mut value: u16 = 1;
        for (index, slot) in exp.iter_mut().enumerate().take(255) {
            *slot = value as u8;
            log[value as usize] = index as u8;
            value <<= 1;
            if value & 0x100 != 0 {
                value ^= polynomial;
            }
        }
        Self { exp, log }
    }

    fn multiply(&self, left: u8, right: u8) -> u8 {
        if left == 0 || right == 0 {
            return 0;
        }
        let sum = self.log[left as usize] as usize + self.log[right as usize] as usize;
        self.exp[if sum < 255 { sum } else { sum - 255 }]
    }
}

fn rs_generator(degree: usize, first_root: u8, gf: &Gf) -> Vec<u8> {
    let mut generator = vec![0u8; degree];
    generator[degree - 1] = 1;
    let mut root: u8 = first_root;
    for _ in 0..degree {
        for index in 0..degree {
            generator[index] = gf.multiply(generator[index], root);
            if index + 1 < degree {
                generator[index] ^= generator[index + 1];
            }
        }
        root = gf.multiply(root, 2);
    }
    generator
}

fn rs_encode(data: &[u8], ec_codewords: usize, first_root: u8, gf: &Gf) -> Vec<u8> {
    let generator = rs_generator(ec_codewords, first_root, gf);
    let mut remainder = vec![0u8; ec_codewords];
    for &byte in data {
        let factor = byte ^ remainder[0];
        remainder.copy_within(1.., 0);
        remainder[ec_codewords - 1] = 0;
        for (slot, coefficient) in remainder.iter_mut().zip(generator.iter()) {
            *slot ^= gf.multiply(*coefficient, factor);
        }
    }
    remainder
}

fn qr_interleaved_codewords(version: usize, ecc: EccLevel, data: &[u8]) -> Vec<u8> {
    let (ec_len, group1_blocks, group1_data, group2_blocks, group2_data) =
        QR_BLOCKS[version - 1][ecc_index(ecc)];
    let mut blocks: Vec<(Vec<u8>, Vec<u8>)> =
        Vec::with_capacity(group1_blocks as usize + group2_blocks as usize);
    let gf = Gf::new(0x11d);
    let mut offset = 0usize;
    for _ in 0..group1_blocks {
        let block = data[offset..offset + group1_data as usize].to_vec();
        offset += group1_data as usize;
        let ec = rs_encode(&block, ec_len as usize, 1, &gf);
        blocks.push((block, ec));
    }
    for _ in 0..group2_blocks {
        let block = data[offset..offset + group2_data as usize].to_vec();
        offset += group2_data as usize;
        let ec = rs_encode(&block, ec_len as usize, 1, &gf);
        blocks.push((block, ec));
    }

    let mut out = Vec::with_capacity(data.len() + blocks.len() * ec_len as usize);
    let max_data = group1_data.max(group2_data) as usize;
    for index in 0..max_data {
        for (block, _) in &blocks {
            if index < block.len() {
                out.push(block[index]);
            }
        }
    }
    for index in 0..ec_len as usize {
        for (_, ec) in &blocks {
            out.push(ec[index]);
        }
    }
    out
}

struct QrGrid {
    size: usize,
    modules: Vec<bool>,
    function: Vec<bool>,
}

impl QrGrid {
    fn new(size: usize) -> Self {
        Self {
            size,
            modules: vec![false; size * size],
            function: vec![false; size * size],
        }
    }

    fn set_function(&mut self, x: usize, y: usize, dark: bool) {
        if x < self.size && y < self.size {
            let index = y * self.size + x;
            self.modules[index] = dark;
            self.function[index] = true;
        }
    }
}

fn draw_finder(grid: &mut QrGrid, center_x: usize, center_y: usize) {
    for offset_y in -4i32..=4 {
        for offset_x in -4i32..=4 {
            let distance = offset_x.abs().max(offset_y.abs());
            let dark = distance != 2 && distance != 4;
            let x = center_x as i32 + offset_x;
            let y = center_y as i32 + offset_y;
            if x >= 0 && y >= 0 {
                grid.set_function(x as usize, y as usize, dark);
            }
        }
    }
}

fn draw_alignment(grid: &mut QrGrid, center_x: usize, center_y: usize) {
    for offset_y in -2i32..=2 {
        for offset_x in -2i32..=2 {
            let dark = offset_x.abs().max(offset_y.abs()) != 1;
            let x = center_x as i32 + offset_x;
            let y = center_y as i32 + offset_y;
            if x >= 0 && y >= 0 {
                grid.set_function(x as usize, y as usize, dark);
            }
        }
    }
}

fn alignment_positions(version: usize, size: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let count = version / 7 + 2;
    let step = (version * 4 + count * 2 + 1) / (count * 2 - 2) * 2;
    let mut positions = vec![0usize; count];
    positions[0] = 6;
    let mut position = size - 7;
    for index in (1..count).rev() {
        positions[index] = position;
        position -= step;
    }
    positions
}

fn format_bits(ecc: EccLevel, mask: u8) -> u32 {
    let ecc_bits: u32 = match ecc {
        EccLevel::Low => 1,
        EccLevel::Medium => 0,
        EccLevel::Quartile => 3,
        EccLevel::High => 2,
    };
    let data = (ecc_bits << 3) | mask as u32;
    let mut remainder = data;
    for _ in 0..10 {
        remainder = (remainder << 1) ^ (((remainder >> 9) & 1) * 0x537);
    }
    ((data << 10) | remainder) ^ 0x5412
}

fn version_bits(version: usize) -> u32 {
    let mut remainder = version as u32;
    for _ in 0..12 {
        remainder = (remainder << 1) ^ (((remainder >> 11) & 1) * 0x1f25);
    }
    ((version as u32) << 12) | remainder
}

fn format_positions(size: usize) -> Vec<(usize, usize, u32)> {
    let mut positions = Vec::with_capacity(30);
    for index in 0..6u32 {
        positions.push((8, index as usize, index));
    }
    positions.push((8, 7, 6));
    positions.push((8, 8, 7));
    positions.push((7, 8, 8));
    for index in 9..15u32 {
        positions.push((14 - index as usize, 8, index));
    }
    for index in 0..8u32 {
        positions.push((size - 1 - index as usize, 8, index));
    }
    for index in 8..15u32 {
        positions.push((8, size - 15 + index as usize, index));
    }
    positions
}

fn draw_format(grid: &mut QrGrid, ecc: EccLevel, mask: u8) {
    let bits = format_bits(ecc, mask);
    for (x, y, index) in format_positions(grid.size) {
        grid.set_function(x, y, (bits >> index) & 1 == 1);
    }
}

fn draw_format_modules(modules: &mut [bool], size: usize, ecc: EccLevel, mask: u8) {
    let bits = format_bits(ecc, mask);
    for (x, y, index) in format_positions(size) {
        modules[y * size + x] = (bits >> index) & 1 == 1;
    }
}

fn draw_version(grid: &mut QrGrid, version: usize) {
    let bits = version_bits(version);
    let size = grid.size;
    for index in 0..18u32 {
        let dark = (bits >> index) & 1 == 1;
        let a = size - 11 + (index % 3) as usize;
        let b = (index / 3) as usize;
        grid.set_function(a, b, dark);
        grid.set_function(b, a, dark);
    }
}

fn qr_skeleton(version: usize, size: usize, ecc: EccLevel) -> QrGrid {
    let mut grid = QrGrid::new(size);
    // Timing patterns; finder patterns are drawn afterwards and overwrite their ends.
    for index in 0..size {
        grid.set_function(index, 6, index % 2 == 0);
        grid.set_function(6, index, index % 2 == 0);
    }
    draw_finder(&mut grid, 3, 3);
    draw_finder(&mut grid, size - 4, 3);
    draw_finder(&mut grid, 3, size - 4);

    let positions = alignment_positions(version, size);
    let count = positions.len();
    for (row, &center_y) in positions.iter().enumerate() {
        for (column, &center_x) in positions.iter().enumerate() {
            let overlaps_finder = (row == 0 && column == 0)
                || (row == 0 && column + 1 == count)
                || (row + 1 == count && column == 0);
            if !overlaps_finder {
                draw_alignment(&mut grid, center_x, center_y);
            }
        }
    }

    grid.set_function(8, size - 8, true); // always-dark module
    draw_format(&mut grid, ecc, 0);
    if version >= 7 {
        draw_version(&mut grid, version);
    }
    grid
}

fn place_data(grid: &mut QrGrid, codewords: &[u8]) {
    let size = grid.size;
    let total_bits = codewords.len() * 8;
    let mut bit = 0usize;
    let mut right = size as isize - 1;
    while right >= 1 {
        if right == 6 {
            right = 5;
        }
        for vertical in 0..size {
            let upward = ((right + 1) & 2) == 0;
            let y = if upward {
                size - 1 - vertical
            } else {
                vertical
            };
            for column in 0..2 {
                let x = (right - column as isize) as usize;
                let index = y * size + x;
                if !grid.function[index] && bit < total_bits {
                    grid.modules[index] = (codewords[bit / 8] >> (7 - bit % 8)) & 1 == 1;
                    bit += 1;
                }
            }
        }
        right -= 2;
    }
}

fn mask_inverts(mask: u8, x: usize, y: usize) -> bool {
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => (x * y) % 2 + (x * y) % 3 == 0,
        6 => ((x * y) % 2 + (x * y) % 3) % 2 == 0,
        _ => ((x + y) % 2 + (x * y) % 3) % 2 == 0,
    }
}

fn apply_mask(modules: &mut [bool], function: &[bool], size: usize, mask: u8) {
    for y in 0..size {
        for x in 0..size {
            let index = y * size + x;
            if function[index] {
                continue;
            }
            if mask_inverts(mask, x, y) {
                modules[index] = !modules[index];
            }
        }
    }
}

const QR_FINDER_A: [bool; 11] = [
    true, false, true, true, true, false, true, false, false, false, false,
];
const QR_FINDER_B: [bool; 11] = [
    false, false, false, false, true, false, true, true, true, false, true,
];

fn finder_penalty(line: &[bool]) -> u32 {
    let mut count = 0;
    for window in line.windows(11) {
        if window == &QR_FINDER_A[..] || window == &QR_FINDER_B[..] {
            count += 1;
        }
    }
    count * 40
}

fn qr_penalty(modules: &[bool], size: usize) -> u32 {
    let mut penalty = 0u32;

    for y in 0..size {
        let mut run = 1usize;
        for x in 1..size {
            if modules[y * size + x] == modules[y * size + x - 1] {
                run += 1;
            } else {
                if run >= 5 {
                    penalty += 3 + (run as u32 - 5);
                }
                run = 1;
            }
        }
        if run >= 5 {
            penalty += 3 + (run as u32 - 5);
        }
    }
    for x in 0..size {
        let mut run = 1usize;
        for y in 1..size {
            if modules[y * size + x] == modules[(y - 1) * size + x] {
                run += 1;
            } else {
                if run >= 5 {
                    penalty += 3 + (run as u32 - 5);
                }
                run = 1;
            }
        }
        if run >= 5 {
            penalty += 3 + (run as u32 - 5);
        }
    }

    for y in 0..size - 1 {
        for x in 0..size - 1 {
            let dark = modules[y * size + x];
            if dark == modules[y * size + x + 1]
                && dark == modules[(y + 1) * size + x]
                && dark == modules[(y + 1) * size + x + 1]
            {
                penalty += 3;
            }
        }
    }

    let mut line = vec![false; size];
    for y in 0..size {
        line.copy_from_slice(&modules[y * size..y * size + size]);
        penalty += finder_penalty(&line);
    }
    for x in 0..size {
        for y in 0..size {
            line[y] = modules[y * size + x];
        }
        penalty += finder_penalty(&line);
    }

    let dark = modules.iter().filter(|module| **module).count();
    let total = size * size;
    let percent = dark * 100 / total;
    penalty += (percent.abs_diff(50) / 5) as u32 * 10;

    penalty
}

/// Build the QR data codewords for a byte-mode payload (versions 1-10).
///
/// With `gs1`, the payload is preceded by the FNC1-in-first-position mode indicator (0101)
/// and still uses byte mode; 0x1D bytes in `data` stay in the byte stream and are read as
/// GS1 field separators by conforming decoders.
fn qr_data_codewords(data: &[u8], ecc: EccLevel, gs1: bool) -> Result<(usize, Vec<u8>)> {
    let (version, capacity) = qr_choose_version(data.len(), ecc, if gs1 { 4 } else { 0 })?;
    let count_bits = if version <= 9 { 8 } else { 16 };

    let mut bits = Vec::with_capacity(capacity * 8);
    if gs1 {
        push_bits(&mut bits, 0b0101, 4); // FNC1 in first position
    }
    push_bits(&mut bits, 0b0100, 4); // byte mode
    push_bits(&mut bits, data.len() as u32, count_bits);
    for &byte in data {
        push_bits(&mut bits, byte as u32, 8);
    }
    let capacity_bits = capacity * 8;
    let terminator = (capacity_bits - bits.len()).min(4);
    bits.resize(bits.len() + terminator, false);
    let aligned = bits.len().div_ceil(8) * 8;
    bits.resize(aligned, false);
    let mut pad = 0xecu32;
    while bits.len() < capacity_bits {
        push_bits(&mut bits, pad, 8);
        pad = if pad == 0xec { 0x11 } else { 0xec };
    }
    let mut data_codewords = Vec::with_capacity(capacity);
    for chunk in bits.chunks(8) {
        let mut byte = 0u8;
        for &bit in chunk {
            byte = (byte << 1) | bit as u8;
        }
        data_codewords.push(byte);
    }
    Ok((version, data_codewords))
}

fn qr(request: &EncodeRequest<'_>) -> Result<Symbol> {
    let data = request.data;
    if data.is_empty() {
        return Err(Error::InvalidInput("empty QR payload".into()));
    }
    let ecc = request.options.ecc.unwrap_or(EccLevel::Low);
    let (version, data_codewords) = qr_data_codewords(data, ecc, request.options.gs1)?;

    let codewords = qr_interleaved_codewords(version, ecc, &data_codewords);
    let size = 21 + 4 * (version - 1);
    let mut base = qr_skeleton(version, size, ecc);
    place_data(&mut base, &codewords);

    let mut best: Option<(u32, u8, Vec<bool>)> = None;
    for mask in 0..8u8 {
        let mut modules = base.modules.clone();
        apply_mask(&mut modules, &base.function, size, mask);
        draw_format_modules(&mut modules, size, ecc, mask);
        let penalty = qr_penalty(&modules, size);
        if best
            .as_ref()
            .is_none_or(|(best_penalty, _, _)| penalty < *best_penalty)
        {
            best = Some((penalty, mask, modules));
        }
    }
    let (_, _, modules) = best.expect("at least one mask");

    let mut grid = ModuleGrid::new(size as u16, size as u16);
    for y in 0..size {
        for x in 0..size {
            if modules[y * size + x] {
                grid.set(x as u16, y as u16, true);
            }
        }
    }

    Ok(Symbol {
        symbology: request.symbology,
        grid,
        quiet_zone: quiet_zone(request, 4),
        payload: data.to_vec(),
        human_readable: Some(String::from_utf8_lossy(data).into_owned()),
    })
}

fn grid_from_bits(bits: &str) -> ModuleGrid {
    let mut grid = ModuleGrid::new(bits.len() as u16, 1);
    for (x, byte) in bits.bytes().enumerate() {
        grid.set(x as u16, 0, byte == b'1');
    }
    grid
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

    fn encode_with(symbology: Symbology, data: &[u8], options: EncodeOptions) -> Result<Symbol> {
        encode(&EncodeRequest {
            symbology,
            data,
            options,
        })
    }

    fn grid_bits(grid: &ModuleGrid) -> String {
        (0..grid.width as usize)
            .map(|x| if grid.get(x as u16, 0) { '1' } else { '0' })
            .collect()
    }

    fn grid_fingerprint(grid: &ModuleGrid) -> String {
        let mut bits = String::with_capacity(grid.width as usize * grid.height as usize);
        for y in 0..grid.height as usize {
            for x in 0..grid.width as usize {
                bits.push(if grid.get(x as u16, y as u16) {
                    '1'
                } else {
                    '0'
                });
            }
        }
        bits
    }

    #[test]
    fn non_gs1_qr_and_data_matrix_are_byte_identical() {
        let qr = request(Symbology::Qr, b"PLAIN-123");
        assert_eq!(
            grid_fingerprint(&qr.grid),
            "111111101011101111111100000100011001000001101110101101001011101101110101100101011101101110101001001011101100000100111101000001111111101010101111111000000000001100000000111100101111110011101101000001001100011000000100100111000001011101011011011010111010101001110100111100100000000001111001111011111111100011101011000100000100110000001110101110100100101111000101110101001001000110101110101100101101100100000101110010010001111111101000010100000"
        );
        let dm = request(Symbology::DataMatrix, b"PLAIN-123");
        assert_eq!(
            grid_fingerprint(&dm.grid),
            "1010101010101010101000110101100101010010101101001110000110001111100100111011111010011011011001110010110010000011110110001000101101110011100111110010111010100010101010011001010000011011111111111111"
        );
    }

    #[test]
    fn gs1_qr_uses_fnc1_first_position_mode() {
        let data = b"010950110153000310LOT-77A\x1d17270131";
        let (version, codewords) = qr_data_codewords(data, EccLevel::Low, true).expect("qr");
        assert_eq!(codewords[0] >> 4, 0b0101, "FNC1 first position");
        assert_eq!(codewords[0] & 0x0f, 0b0100, "byte mode follows FNC1");
        let symbol = encode_with(
            Symbology::Qr,
            data,
            EncodeOptions {
                gs1: true,
                ..EncodeOptions::default()
            },
        )
        .expect("encode");
        assert_eq!(symbol.payload, data);
        assert_eq!(symbol.symbology, Symbology::Qr);
        assert_eq!(symbol.grid.width, 21 + 4 * (version as u16 - 1));
    }

    #[test]
    fn gs1_data_matrix_starts_with_fnc1_and_separates_fields() {
        let data = b"010950110153000310LOT-77A\x1d17270131";
        let codewords = gs1_dm_codewords(data);
        assert_eq!(codewords[0], 232, "FNC1 in first position");
        assert_eq!(codewords[1], 131, "01 digit pair after FNC1");
        assert_eq!(
            codewords
                .iter()
                .filter(|codeword| **codeword == 232)
                .count(),
            2,
            "leading FNC1 plus the variable-length separator"
        );
        let symbol = encode_with(
            Symbology::DataMatrix,
            data,
            EncodeOptions {
                gs1: true,
                ..EncodeOptions::default()
            },
        )
        .expect("encode");
        assert_eq!(symbol.payload, data);
        assert_eq!(symbol.symbology, Symbology::DataMatrix);
    }

    #[test]
    fn code128_starts_with_start_b_and_stop() {
        let symbol = request(Symbology::Code128, b"ABC123");
        let bits = grid_bits(&symbol.grid);
        assert!(bits.starts_with(CODE128_PATTERNS[CODE128_START_B as usize]));
        assert!(bits.ends_with(CODE128_STOP));
    }

    #[test]
    fn code128_uses_code_c_for_even_digit_payloads() {
        let symbol = request(Symbology::Code128, b"0012345678901234");
        let bits = grid_bits(&symbol.grid);
        assert!(bits.starts_with(CODE128_PATTERNS[CODE128_START_C as usize]));
        // Start C + 8 pairs + check + stop.
        assert_eq!(symbol.grid.width, 11 * (1 + 8 + 1) + 13);
    }

    #[test]
    fn gs1_128_inserts_fnc1_after_the_start_character() {
        let symbol = request(Symbology::Gs1_128, b"[01]12345678901231");
        let bits = grid_bits(&symbol.grid);
        let expected = format!(
            "{}{}",
            CODE128_PATTERNS[CODE128_START_C as usize], CODE128_PATTERNS[CODE128_FNC1 as usize]
        );
        assert!(bits.starts_with(&expected), "{bits}");
        assert_eq!(symbol.payload, b"0112345678901231");
        assert_eq!(symbol.human_readable.as_deref(), Some("0112345678901231"));
    }

    #[test]
    fn gs1_128_rejects_bad_bracket_syntax() {
        assert!(encode_with(Symbology::Gs1_128, b"[0x]123", EncodeOptions::default()).is_err());
        assert!(encode_with(Symbology::Gs1_128, b"123[01]123", EncodeOptions::default()).is_err());
    }

    #[test]
    fn ean13_computes_and_verifies_check_digit() {
        let symbol = request(Symbology::Ean13, b"9781861972712");
        assert_eq!(symbol.grid.width, 95);
        assert_eq!(symbol.human_readable.as_deref(), Some("9781861972712"));
        assert!(encode_with(Symbology::Ean13, b"9781861972713", EncodeOptions::default()).is_err());
        let computed = request(Symbology::Ean13, b"978186197271");
        assert_eq!(computed.human_readable.as_deref(), Some("9781861972712"));
    }

    #[test]
    fn ean8_appends_and_validates_check_digit() {
        let symbol = request(Symbology::Ean8, b"9638507");
        assert_eq!(symbol.human_readable.as_deref(), Some("96385074"));
        assert_eq!(symbol.grid.width, 67);
        let mut expected = String::from("101");
        for digit in [9u8, 6, 3, 8] {
            expected.push_str(EAN_L[digit as usize]);
        }
        expected.push_str("01010");
        for digit in [5u8, 0, 7, 4] {
            expected.push_str(EAN_R[digit as usize]);
        }
        expected.push_str("101");
        assert_eq!(grid_bits(&symbol.grid), expected);
        assert!(encode_with(Symbology::Ean8, b"96385075", EncodeOptions::default()).is_err());
    }

    #[test]
    fn upc_a_appends_and_validates_check_digit() {
        let symbol = request(Symbology::UpcA, b"01234567890");
        assert_eq!(symbol.human_readable.as_deref(), Some("012345678905"));
        assert_eq!(symbol.grid.width, 95);
        assert!(encode_with(Symbology::UpcA, b"012345678906", EncodeOptions::default()).is_err());
    }

    #[test]
    fn upc_e_matches_the_reference_module_pattern() {
        // zint 2.15.0 `-b 37 --data 01234565 --dump`, exactly 51 modules.
        let symbol = request(Symbology::UpcE, b"01234565");
        assert_eq!(symbol.grid.width, 51);
        assert_eq!(
            grid_bits(&symbol.grid),
            "101011001100100110111101001110101110010101111010101"
        );
        assert_eq!(symbol.human_readable.as_deref(), Some("01234565"));
    }

    #[test]
    fn upc_e_computes_check_digit_from_the_expansion() {
        let symbol = request(Symbology::UpcE, b"0425261");
        assert_eq!(symbol.human_readable.as_deref(), Some("04252614"));
        assert!(encode_with(Symbology::UpcE, b"04252610", EncodeOptions::default()).is_err());
    }

    #[test]
    fn code39_wraps_with_guards_and_uses_wide_narrow_patterns() {
        let symbol = request(Symbology::Code39, b"lot123");
        assert_eq!(symbol.grid.width, 104);
        assert_eq!(symbol.human_readable.as_deref(), Some("LOT123"));
        let bits = grid_bits(&symbol.grid);
        assert!(bits.starts_with(&code39_char_bits('*')));
        assert!(bits.ends_with(&(code39_char_bits('*') + "0")));
        assert!(encode_with(Symbology::Code39, b"A*B", EncodeOptions::default()).is_err());
        assert!(encode_with(Symbology::Code39, b"A@B", EncodeOptions::default()).is_err());
    }

    #[test]
    fn code93_check_digits_match_the_reference() {
        let symbol = request(Symbology::Code93, b"LOT123");
        assert_eq!(symbol.grid.width, 91);
        assert_eq!(code93_check(&[21, 24, 29, 1, 2, 3], 20), 43);
        assert_eq!(code93_check(&[21, 24, 29, 1, 2, 3, 43], 15), 25);
        assert!(encode_with(Symbology::Code93, b"LOT_123", EncodeOptions::default()).is_err());
    }

    #[test]
    fn itf_requires_even_length_and_has_expected_width() {
        let symbol = request(Symbology::Itf, b"12345678");
        assert_eq!(symbol.grid.width, 4 + 4 * 18 + 5);
        assert!(encode_with(Symbology::Itf, b"1234567", EncodeOptions::default()).is_err());
        assert!(encode_with(Symbology::Itf, b"", EncodeOptions::default()).is_err());
    }

    #[test]
    fn itf14_appends_and_validates_the_check_digit() {
        let symbol = request(Symbology::Itf14, b"1234567890123");
        assert_eq!(symbol.human_readable.as_deref(), Some("12345678901231"));
        assert_eq!(symbol.grid.width, 4 + 7 * 18 + 5);
        assert!(encode_with(
            Symbology::Itf14,
            b"12345678901232",
            EncodeOptions::default()
        )
        .is_err());
    }

    #[test]
    fn codabar_wraps_guards_and_rejects_bad_characters() {
        let wrapped = request(Symbology::Codabar, b"123456");
        assert_eq!(wrapped.human_readable.as_deref(), Some("A123456A"));
        let explicit = request(Symbology::Codabar, b"A123456A");
        assert_eq!(grid_bits(&wrapped.grid), grid_bits(&explicit.grid));
        assert!(encode_with(Symbology::Codabar, b"A123", EncodeOptions::default()).is_err());
        assert!(encode_with(Symbology::Codabar, b"A1_2A", EncodeOptions::default()).is_err());
    }

    #[test]
    fn msi_matches_the_reference_module_pattern() {
        // zint 2.15.0 `-b 47 --data 1234567 --dump`, 91 modules.
        let symbol = request(Symbology::Msi, b"1234567");
        assert_eq!(symbol.grid.width, 91);
        assert_eq!(
            grid_bits(&symbol.grid),
            "1101001001001101001001101001001001101101001101001001001101001101001101101001001101101101001"
        );
    }

    #[test]
    fn data_matrix_ascii_mode_uses_the_smallest_fitting_size() {
        let hello = request(Symbology::DataMatrix, b"HELLO");
        assert_eq!(hello.grid.width, 12);
        assert_eq!(hello.grid.height, 12);
        assert_eq!(hello.human_readable.as_deref(), Some("HELLO"));
        // Sixteen digits compress to eight codewords, exactly filling 14x14.
        assert_eq!(
            request(Symbology::DataMatrix, b"0123456789012345")
                .grid
                .width,
            14
        );
        assert_eq!(request(Symbology::DataMatrix, &[b'a'; 30]).grid.width, 22);
        assert_eq!(request(Symbology::DataMatrix, &[b'a'; 31]).grid.width, 24);
        // 45 single-byte codewords need the first 2x2-region symbol.
        assert_eq!(request(Symbology::DataMatrix, &[b'a'; 45]).grid.width, 32);
        assert_eq!(request(Symbology::DataMatrix, &[b'a'; 100]).grid.width, 40);
        assert!(encode_with(Symbology::DataMatrix, b"", EncodeOptions::default()).is_err());
        assert!(encode_with(
            Symbology::DataMatrix,
            &[b'a'; 175],
            EncodeOptions::default()
        )
        .is_err());
    }

    #[test]
    fn data_matrix_size_selection_covers_all_single_block_sizes() {
        let cases = [
            (3usize, 10u16),
            (5, 12),
            (8, 14),
            (12, 16),
            (18, 18),
            (22, 20),
            (30, 22),
            (36, 24),
            (44, 26),
            (62, 32),
            (86, 36),
            (114, 40),
            (144, 44),
            (174, 48),
        ];
        for (capacity, size) in cases {
            let symbol = request(Symbology::DataMatrix, &vec![b'a'; capacity]);
            assert_eq!(symbol.grid.width, size, "capacity {capacity}");
            assert_eq!(symbol.grid.height, size, "capacity {capacity}");
        }
    }

    #[test]
    fn data_matrix_matches_the_zint_reference() {
        // zint 2.15.0 `-b 71 --data hello --square --dump`, 12x12.
        const REFERENCE: [&str; 12] = [
            "101010101010",
            "101101101011",
            "110001101100",
            "111011001001",
            "110100000000",
            "111110010111",
            "111110100110",
            "100101101111",
            "101100010110",
            "101011010101",
            "110101100010",
            "111111111111",
        ];
        let symbol = request(Symbology::DataMatrix, b"hello");
        for (y, expected) in REFERENCE.iter().enumerate() {
            let row: String = (0..12u16)
                .map(|x| {
                    if symbol.grid.get(x, y as u16) {
                        '1'
                    } else {
                        '0'
                    }
                })
                .collect();
            assert_eq!(&row, expected, "row {y}");
        }
    }

    #[test]
    fn data_matrix_encodes_extended_bytes() {
        let symbol = request(Symbology::DataMatrix, &[0xff, 0x00, 0x80]);
        // 0xff and 0x80 each take an upper-shift pair, so five codewords fit 12x12.
        assert_eq!(symbol.grid.width, 12);
        assert_eq!(symbol.payload, vec![0xff, 0x00, 0x80]);
    }

    #[test]
    fn data_matrix_finders_and_clock_tracks_are_drawn() {
        let symbol = request(Symbology::DataMatrix, b"HELLO");
        // Left column and bottom row are solid dark; the top row and right column alternate.
        for y in 0..12 {
            assert!(symbol.grid.get(0, y), "left finder at {y}");
        }
        for x in 0..12 {
            assert!(symbol.grid.get(x, 11), "bottom finder at {x}");
        }
        for x in 0..12 {
            assert_eq!(symbol.grid.get(x, 0), x % 2 == 0, "top clock at {x}");
        }
        for y in 0..12 {
            assert_eq!(symbol.grid.get(11, y), y % 2 == 1, "right clock at {y}");
        }
    }

    #[test]
    fn qr_version_selection_follows_byte_capacity() {
        let cases = [
            (17usize, 21u16),
            (18, 25),
            (32, 25),
            (33, 29),
            (53, 29),
            (54, 33),
            (230, 53),
            (231, 57),
        ];
        for (bytes, size) in cases {
            let data = vec![b'a'; bytes];
            let symbol = encode_with(Symbology::Qr, &data, EncodeOptions::default()).unwrap();
            assert_eq!(symbol.grid.width, size, "{bytes} bytes");
            assert_eq!(symbol.grid.height, size, "{bytes} bytes");
        }
        let too_long = vec![b'a'; 272];
        assert!(encode_with(Symbology::Qr, &too_long, EncodeOptions::default()).is_err());
    }

    #[test]
    fn qr_supports_all_ecc_levels() {
        for ecc in [
            EccLevel::Low,
            EccLevel::Medium,
            EccLevel::Quartile,
            EccLevel::High,
        ] {
            let options = EncodeOptions {
                ecc: Some(ecc),
                ..EncodeOptions::default()
            };
            let symbol = encode_with(Symbology::Qr, b"HELLO", options).unwrap();
            assert_eq!(symbol.grid.width, 21);
            // Finder patterns: dark outer ring and centre, light ring, light separators.
            assert!(symbol.grid.get(0, 0));
            assert!(symbol.grid.get(6, 6));
            assert!(!symbol.grid.get(7, 7));
            assert!(symbol.grid.get(17, 3));
            assert!(symbol.grid.get(3, 17));
            assert!(!symbol.grid.get(7, 0));
        }
    }

    #[test]
    fn qr_default_ecc_is_low() {
        // 70 bytes fits version 4 at ECC L (33 modules) but needs version 5 at ECC M (37).
        let data = vec![b'z'; 70];
        let symbol = encode_with(Symbology::Qr, &data, EncodeOptions::default()).unwrap();
        assert_eq!(symbol.grid.width, 33);
    }

    #[test]
    fn gs1_128_separates_fields_with_fnc1() {
        let symbol = request(Symbology::Gs1_128, b"[01]12345678901231[10]ABC123");
        assert_eq!(symbol.payload, b"0112345678901231\x1d10ABC123");
    }

    #[test]
    fn qr_mask_choice_is_deterministic_and_stable() {
        let first = request(Symbology::Qr, b"Batchmark QR");
        let second = request(Symbology::Qr, b"Batchmark QR");
        assert_eq!(first.grid, second.grid);
    }

    #[test]
    fn empty_payloads_are_invalid_input_not_panics() {
        for symbology in SUPPORTED {
            let result = encode_with(*symbology, b"", EncodeOptions::default());
            assert!(
                matches!(result, Err(Error::InvalidInput(_))),
                "{}: {result:?}",
                symbology.name()
            );
        }
    }

    #[test]
    fn supported_list_is_unique_and_non_empty() {
        let mut seen = Vec::new();
        for symbology in SUPPORTED {
            assert!(!seen.contains(symbology), "duplicate {}", symbology.name());
            seen.push(*symbology);
        }
        assert!(!seen.is_empty());
    }

    #[test]
    fn unimplemented_symbologies_are_unsupported() {
        for symbology in [Symbology::Pdf417, Symbology::Aztec, Symbology::MaxiCode] {
            let result = encode_with(symbology, b"x", EncodeOptions::default());
            assert!(
                matches!(result, Err(Error::Unsupported(_))),
                "{}",
                symbology.name()
            );
        }
    }

    #[test]
    fn mod10_known_values() {
        assert_eq!(
            mod10_check_digit(&[0, 9, 5, 0, 1, 1, 0, 1, 5, 3, 0, 0, 0]),
            3
        );
        assert_eq!(mod10_check_digit(&[4, 0, 0, 6, 3, 8, 1, 3, 3, 3, 9, 3]), 1);
    }

    #[test]
    fn qr_rows_have_timing_and_dark_module() {
        let symbol = request(Symbology::Qr, b"HELLO");
        assert!(symbol.grid.get(8, symbol.grid.height - 8));
        for x in 8..13u16 {
            assert_eq!(symbol.grid.get(x, 6), x % 2 == 0, "timing at {x}");
        }
        for y in 8..13u16 {
            assert_eq!(symbol.grid.get(6, y), y % 2 == 0, "timing at {y}");
        }
    }
}
