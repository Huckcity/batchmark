//! GS1 application-identifier layer, driven by a table generated from the official GS1 Barcode
//! Syntax Dictionary (`tools/gen_aitable.py`).
//!
//! Implemented linters in this wave: check digit, dates, yes/no, hh/mi/ss/hhmi, nonzero,
//! no-zero-prefix, zero, hyphen. AIs that use any other linter are reported as uncovered by the
//! judge and are accepted here rather than falsely rejected; see `docs/STATUS.md`.

mod aitable;

use batchmark_contracts::gs1::{
    AiCode, DigitalLink, ElementString, Gs1Message, ValidationIssue, ValidationReport,
};
use batchmark_contracts::{Error, Gs1Engine, Result, Severity};

pub const L_CSUM: u32 = 1 << 0;
pub const L_YYMMDD: u32 = 1 << 1;
pub const L_YYMMD0: u32 = 1 << 2;
pub const L_YYYYMMDD: u32 = 1 << 3;
pub const L_YYYYMMD0: u32 = 1 << 4;
pub const L_YESNO: u32 = 1 << 10;
pub const L_HH: u32 = 1 << 11;
pub const L_MI: u32 = 1 << 12;
pub const L_SS: u32 = 1 << 13;
pub const L_HHMI: u32 = 1 << 14;
pub const L_NONZERO: u32 = 1 << 15;
pub const L_NOZEROPREFIX: u32 = 1 << 16;
pub const L_ZERO: u32 = 1 << 17;
pub const L_HYPHEN: u32 = 1 << 18;

#[derive(Debug, Clone, Copy)]
pub struct ComponentSpec {
    /// 0 = digits (N), 1 = character set 82 (X), 2 = character set 39 (Y), 3 = character set 64 (Z).
    pub kind: u8,
    /// Minimum length when the component is present.
    pub min: u8,
    pub max: u8,
    /// Optional components may be omitted; when present they still need `min` characters.
    pub optional: bool,
    pub linters: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct AiSpec {
    pub ai: &'static str,
    pub fnc1: bool,
    pub components: &'static [ComponentSpec],
}

impl AiSpec {
    pub fn min_len(&self) -> usize {
        self.components
            .iter()
            .filter(|component| !component.optional)
            .map(|component| component.min as usize)
            .sum()
    }

    pub fn max_len(&self) -> usize {
        self.components.iter().map(|c| c.max as usize).sum()
    }

    /// True when any component is variable-length, so an FNC1 separator is needed when this
    /// element is followed by another.
    pub fn variable(&self) -> bool {
        self.components
            .iter()
            .any(|component| component.optional || component.min != component.max)
    }
}

pub fn spec_for(ai: &str) -> Option<&'static AiSpec> {
    aitable::AIS
        .binary_search_by(|spec| spec.ai.cmp(ai))
        .ok()
        .map(|index| &aitable::AIS[index])
}

pub fn ai_count() -> usize {
    aitable::AIS.len()
}

pub struct Engine;

impl Gs1Engine for Engine {
    fn parse(&self, element_string: &str) -> Result<Gs1Message> {
        parse(element_string)
    }

    fn validate(&self, message: &Gs1Message) -> ValidationReport {
        validate(message)
    }

    fn to_element_string(&self, message: &Gs1Message) -> Result<String> {
        to_element_string(message)
    }

    fn digital_link(&self, message: &Gs1Message, base_url: &str) -> Result<DigitalLink> {
        digital_link(message, base_url)
    }
}

pub fn parse(input: &str) -> Result<Gs1Message> {
    let elements = if input.contains('(') {
        parse_bracketed(input)?
    } else {
        parse_raw(input)?
    };
    if elements.is_empty() {
        return Err(Error::InvalidInput("no GS1 application identifiers".into()));
    }
    let fnc1 = elements
        .iter()
        .any(|(ai, _)| spec_for(ai).map(|spec| spec.fnc1).unwrap_or(false));
    Ok(Gs1Message {
        elements: elements
            .into_iter()
            .map(|(ai, value)| ElementString {
                ai: AiCode::new(ai),
                value,
            })
            .collect(),
        fnc1,
    })
}

fn parse_bracketed(input: &str) -> Result<Vec<(String, String)>> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'(' {
            return Err(Error::InvalidInput(format!(
                "expected '(' at byte {index} of bracketed AI data"
            )));
        }
        let close = input[index..]
            .find(')')
            .map(|offset| index + offset)
            .ok_or_else(|| Error::InvalidInput("unterminated AI".into()))?;
        let ai = &input[index + 1..close];
        if !(2..=4).contains(&ai.len()) || !ai.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::InvalidInput(format!("bad AI ({ai})")));
        }
        let start = close + 1;
        let end = input[start..]
            .find('(')
            .map(|offset| start + offset)
            .unwrap_or(input.len());
        out.push((ai.to_string(), input[start..end].to_string()));
        index = end;
    }
    Ok(out)
}

fn parse_raw(input: &str) -> Result<Vec<(String, String)>> {
    if let Some(stray) = input.chars().find(|c| !c.is_ascii()) {
        return Err(Error::InvalidInput(format!(
            "{stray:?} is not allowed in GS1 data"
        )));
    }
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == 0x1d {
            index += 1;
            continue;
        }
        let mut matched = None;
        for width in [4usize, 3, 2] {
            if index + width <= bytes.len() {
                let candidate = &input[index..index + width];
                if let Some(spec) = spec_for(candidate) {
                    matched = Some(spec);
                    break;
                }
            }
        }
        let spec = matched.ok_or_else(|| {
            Error::InvalidInput(format!("unknown AI at byte {index}: {:?}", &input[index..]))
        })?;
        index += spec.ai.len();
        let fixed_total = spec
            .components
            .iter()
            .all(|component| !component.optional && component.min == component.max);
        let value = if fixed_total {
            let length = spec.max_len();
            if index + length > bytes.len() {
                return Err(Error::InvalidInput(format!(
                    "truncated value for AI {}",
                    spec.ai
                )));
            }
            let value = input[index..index + length].to_string();
            index += length;
            value
        } else {
            let start = index;
            while index < bytes.len() && bytes[index] != 0x1d {
                index += 1;
            }
            input[start..index].to_string()
        };
        out.push((spec.ai.to_string(), value));
    }
    Ok(out)
}

fn issue(code: &str, message: &str, ai: Option<&AiCode>) -> ValidationIssue {
    ValidationIssue {
        severity: Severity::Error,
        code: code.to_string(),
        message: message.to_string(),
        ai: ai.cloned(),
    }
}

pub fn validate(message: &Gs1Message) -> ValidationReport {
    let mut issues = Vec::new();
    if message.elements.is_empty() {
        issues.push(issue("gs1.empty", "no element strings", None));
    }
    for element in &message.elements {
        let ai = element.ai.as_str();
        let Some(spec) = spec_for(ai) else {
            issues.push(issue(
                "gs1.unknown_ai",
                &format!("AI ({ai}) is not in the GS1 syntax dictionary"),
                Some(&element.ai),
            ));
            continue;
        };
        let value = element.value.as_str();
        if value.is_empty() {
            issues.push(issue(
                "gs1.length",
                &format!("AI ({ai}) has no value"),
                Some(&element.ai),
            ));
            continue;
        }
        if let Some(stray) = value.chars().find(|c| !c.is_ascii()) {
            issues.push(issue(
                "gs1.charset",
                &format!("AI ({ai}) has {stray:?}, which no GS1 character set contains"),
                Some(&element.ai),
            ));
            continue;
        }
        if value.len() < spec.min_len() || value.len() > spec.max_len() {
            issues.push(issue(
                "gs1.length",
                &format!(
                    "AI ({ai}) needs {}..={} characters, got {}",
                    spec.min_len(),
                    spec.max_len(),
                    value.len()
                ),
                Some(&element.ai),
            ));
            continue;
        }
        for problem in validate_components(spec, value) {
            issues.push(issue(problem.0, &problem.1, Some(&element.ai)));
        }
    }
    ValidationReport { issues }
}

fn validate_components(spec: &AiSpec, value: &str) -> Vec<(&'static str, String)> {
    let mut problems = Vec::new();
    let mut at = 0usize;
    let bytes = value.as_bytes();
    for (index, component) in spec.components.iter().enumerate() {
        let rest_min: usize = spec.components[index + 1..]
            .iter()
            .filter(|next| !next.optional)
            .map(|next| next.min as usize)
            .sum();
        let remaining = bytes.len().saturating_sub(at);
        if remaining == 0 && component.optional {
            // Omitted trailing optional component: nothing to lint.
            continue;
        }
        let take = if component.min == component.max {
            component.min as usize
        } else {
            remaining
                .saturating_sub(rest_min)
                .min(component.max as usize)
        };
        if at + take > bytes.len() {
            problems.push(("gs1.component", format!("component {index} is too short")));
            return problems;
        }
        let slice = &value[at..at + take];
        at += take;
        if component.kind == 0 && !slice.bytes().all(|b| b.is_ascii_digit()) {
            problems.push((
                "gs1.numeric",
                format!("component {index} ({slice:?}) must be numeric"),
            ));
            continue;
        }
        if let Some((name, stray)) = outside_charset(component.kind, slice) {
            problems.push((
                "gs1.charset",
                format!("component {index} ({slice:?}) has {stray:?}, which is outside {name}"),
            ));
            continue;
        }
        if let Some(problem) = lint(component.linters, slice) {
            problems.push(problem);
        }
    }
    if at != bytes.len() {
        problems.push((
            "gs1.length",
            format!("unconsumed {} characters", bytes.len() - at),
        ));
    }
    problems
}

/// The first character a text component may not carry, with the name of the set it breaks.
///
/// The three sets are figures 7.11-1 to 7.11-3 of the GS1 General Specifications. None of them
/// contains a space, and set 82 does contain lower case letters.
fn outside_charset(kind: u8, value: &str) -> Option<(&'static str, char)> {
    let (name, extra, lower) = match kind {
        1 => ("CSET 82", "!\"%&'()*+,-./:;<=>?_", true),
        2 => ("CSET 39", "#-/", false),
        3 => ("CSET 64", "-_", true),
        _ => return None,
    };
    // Set 64 is base64: up to two `=` may pad the end of a value whose length divides by three.
    let value = match value.len() - value.trim_end_matches('=').len() {
        pads @ 1..=2 if kind == 3 && value.len() % 3 == 0 => &value[..value.len() - pads],
        _ => value,
    };
    value
        .chars()
        .find(|c| {
            !(c.is_ascii_uppercase()
                || c.is_ascii_digit()
                || (lower && c.is_ascii_lowercase())
                || extra.contains(*c))
        })
        .map(|stray| (name, stray))
}

fn lint(mask: u32, value: &str) -> Option<(&'static str, String)> {
    if mask & L_CSUM != 0 && !check_digit_ok(value) {
        return Some(("gs1.check_digit", format!("bad check digit in {value:?}")));
    }
    if mask & (L_YYMMDD | L_YYMMD0) != 0 {
        let allow_zero_day = mask & L_YYMMD0 != 0;
        if !date_ok(value, 6, allow_zero_day, false) {
            return Some(("gs1.date", format!("invalid YYMMDD date {value:?}")));
        }
    }
    if mask & (L_YYYYMMDD | L_YYYYMMD0) != 0 {
        let allow_zero_day = mask & L_YYYYMMD0 != 0;
        if !date_ok(value, 8, allow_zero_day, true) {
            return Some(("gs1.date", format!("invalid YYYYMMDD date {value:?}")));
        }
    }
    if mask & L_YESNO != 0 && !matches!(value, "0" | "1") {
        return Some(("gs1.yesno", format!("{value:?} is not 0 or 1")));
    }
    if mask & (L_HH | L_HHMI) != 0 {
        let hours = value.get(0..2).and_then(|part| part.parse::<u32>().ok());
        if hours.is_none_or(|hours| hours > 23) {
            return Some(("gs1.time", format!("invalid hour in {value:?}")));
        }
    }
    if mask & L_HHMI != 0 {
        let minutes = value.get(2..4).and_then(|part| part.parse::<u32>().ok());
        if minutes.is_none_or(|minutes| minutes > 59) {
            return Some(("gs1.time", format!("invalid minute in {value:?}")));
        }
    }
    if mask & L_MI != 0 {
        let minutes = value.parse::<u32>().ok();
        if minutes.is_none_or(|minutes| minutes > 59) {
            return Some(("gs1.time", format!("invalid minute {value:?}")));
        }
    }
    if mask & L_SS != 0 {
        let seconds = value.parse::<u32>().ok();
        if seconds.is_none_or(|seconds| seconds > 59) {
            return Some(("gs1.time", format!("invalid second {value:?}")));
        }
    }
    if mask & L_NONZERO != 0 && value.bytes().all(|b| b == b'0') {
        return Some(("gs1.nonzero", format!("{value:?} must be non-zero")));
    }
    if mask & L_NOZEROPREFIX != 0 && value.starts_with('0') {
        return Some((
            "gs1.nozeroprefix",
            format!("{value:?} must not start with 0"),
        ));
    }
    if mask & L_ZERO != 0 && !value.bytes().all(|b| b == b'0') {
        return Some(("gs1.zero", format!("{value:?} must be zero")));
    }
    if mask & L_HYPHEN != 0 && !value.bytes().all(|b| b == b'-') {
        return Some(("gs1.hyphen", format!("{value:?} must be hyphens")));
    }
    None
}

pub fn check_digit_ok(value: &str) -> bool {
    if !value.bytes().all(|b| b.is_ascii_digit()) || value.is_empty() {
        return false;
    }
    let digits: Vec<u8> = value.bytes().map(|b| b - b'0').collect();
    let body = &digits[..digits.len() - 1];
    digits[digits.len() - 1] == batchmark_symbology::mod10_check_digit(body)
}

fn date_ok(value: &str, width: usize, allow_zero_day: bool, long_year: bool) -> bool {
    if value.len() != width || !value.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    // GS1 two-digit years are 20YY; four-digit dates carry the year verbatim.
    let (year_width, month_index) = if long_year { (4, 4) } else { (2, 2) };
    let year: u32 = value[..year_width].parse().unwrap_or(0);
    let year = if long_year { year } else { 2000 + year };
    let month: u32 = value[month_index..month_index + 2].parse().unwrap_or(0);
    let day: u32 = value[month_index + 2..month_index + 4].parse().unwrap_or(0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year(year) => 29,
        2 => 28,
        _ => return false,
    };
    day <= days_in_month && (day > 0 || allow_zero_day)
}

fn leap_year(year: u32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn to_element_string(message: &Gs1Message) -> Result<String> {
    let mut out = String::new();
    for element in &message.elements {
        let spec = spec_for(element.ai.as_str())
            .ok_or_else(|| Error::InvalidInput(format!("unknown AI ({})", element.ai.0)))?;
        out.push_str(&element.ai.0);
        out.push_str(&element.value);
        if spec.variable() {
            out.push('\u{1d}');
        }
    }
    while out.ends_with('\u{1d}') {
        out.pop();
    }
    Ok(out)
}

pub fn digital_link(message: &Gs1Message, base_url: &str) -> Result<DigitalLink> {
    let base = base_url.trim_end_matches('/');
    let (primary, rest): (Vec<&ElementString>, Vec<&ElementString>) = message
        .elements
        .iter()
        .partition(|element| element.ai.as_str() == "01");
    let primary = primary.first().ok_or_else(|| {
        Error::Validation("a Digital Link requires a primary (01) GTIN in this release".into())
    })?;
    Ok(DigitalLink {
        domain: base.to_string(),
        path: vec![primary.ai.0.clone(), primary.value.clone()],
        query: rest
            .into_iter()
            .map(|element| (element.ai.0.clone(), element.value.clone()))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_covers_the_dictionary() {
        assert!(ai_count() > 500);
        let spec = spec_for("01").expect("AI 01");
        assert_eq!(spec.min_len(), 14);
        assert_eq!(spec.max_len(), 14);
    }

    #[test]
    fn bracketed_round_trip() {
        let parsed = parse("(01)09501101530003(10)LOT123").expect("parse");
        let report = validate(&parsed);
        assert!(report.ok(), "{:?}", report.issues);
        assert_eq!(
            to_element_string(&parsed).unwrap(),
            "010950110153000310LOT123"
        );
        assert!(parsed.fnc1);
    }

    #[test]
    fn bad_check_digit_is_an_error() {
        let parsed = parse("(01)09501101530004").expect("parse");
        let report = validate(&parsed);
        assert!(!report.ok());
        assert_eq!(report.errors().next().unwrap().code, "gs1.check_digit");
    }

    #[test]
    fn date_is_checked() {
        let parsed = parse("(01)09501101530003(17)261332").expect("parse");
        let report = validate(&parsed);
        assert!(!report.ok());
        assert_eq!(report.errors().next().unwrap().code, "gs1.date");
    }

    #[test]
    fn calendar_days_are_checked() {
        let ok = parse("(01)09501101530003(11)240229").expect("parse");
        assert!(validate(&ok).ok(), "{:?}", validate(&ok).issues);
        for bad in [
            "(01)09501101530003(11)240230",
            "(01)09501101530003(11)240431",
        ] {
            let parsed = parse(bad).expect("parse");
            assert!(!validate(&parsed).ok(), "{bad}");
        }
    }

    #[test]
    fn lot_codes_follow_character_set_82() {
        for good in ["LOT-24", "lot24", "A_1", "B/2+C", "x&y", "\"q\"", "50%"] {
            let parsed = parse(&format!("(01)09501101530003(10){good}")).expect("parse");
            assert!(validate(&parsed).ok(), "{good}");
        }
        for bad in ["LOT 24", "A#1", "A@B", "caf\u{e9}", "A$1", "A[1]"] {
            let parsed = parse(&format!("(01)09501101530003(10){bad}")).expect("parse");
            let report = validate(&parsed);
            assert_eq!(
                report.errors().next().expect(bad).code,
                "gs1.charset",
                "{bad}"
            );
        }
    }

    #[test]
    fn accented_letters_are_reported_without_a_panic() {
        assert!(parse("0109501101530003\u{e9}\u{e9}").is_err());
        let parsed = parse("(7003)26113012\u{e9}0").expect("parse");
        assert!(!validate(&parsed).ok());
    }

    #[test]
    fn empty_value_is_rejected() {
        let parsed = parse("(01)09501101530003(10)").expect("parse");
        let report = validate(&parsed);
        assert!(!report.ok());
        assert_eq!(report.errors().next().unwrap().code, "gs1.length");
    }

    #[test]
    fn omitted_optional_component_is_valid() {
        for data in [
            "(01)09501101530003(8003)09501101530003",
            "(7007)261130",
            "(7011)261130",
            "(8008)26113012",
        ] {
            let parsed = parse(data).expect("parse");
            let report = validate(&parsed);
            assert!(report.ok(), "{data}: {:?}", report.issues);
        }
    }

    #[test]
    fn unknown_ai_is_rejected() {
        let parsed = parse("(49)123").expect("parse");
        assert!(!validate(&parsed).ok());
    }

    #[test]
    fn digital_link_shape() {
        let parsed = parse("(01)09501101530003(10)LOT123").expect("parse");
        let link = digital_link(&parsed, "https://id.example.com/").expect("link");
        assert_eq!(link.path, vec!["01", "09501101530003"]);
        assert_eq!(link.query, vec![("10".to_string(), "LOT123".to_string())]);
    }
}
