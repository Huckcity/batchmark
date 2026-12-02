//! GS1 application-identifier layer. Skeleton scope: the AIs needed by the walking skeleton,
//! check digits, date sanity, element-string canonicalisation and a basic Digital Link.

use batchmark_contracts::gs1::{
    AiCode, DigitalLink, ElementString, Gs1Message, ValidationIssue, ValidationReport,
};
use batchmark_contracts::Gs1Engine;
use batchmark_contracts::{Error, Result, Severity};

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

pub struct AiSpec {
    pub ai: &'static str,
    pub fixed: Option<usize>,
    pub max: usize,
    pub numeric: bool,
    pub check_digit: bool,
}

pub const AIS: &[AiSpec] = &[
    AiSpec {
        ai: "00",
        fixed: Some(18),
        max: 18,
        numeric: true,
        check_digit: true,
    },
    AiSpec {
        ai: "01",
        fixed: Some(14),
        max: 14,
        numeric: true,
        check_digit: true,
    },
    AiSpec {
        ai: "02",
        fixed: Some(14),
        max: 14,
        numeric: true,
        check_digit: true,
    },
    AiSpec {
        ai: "10",
        fixed: None,
        max: 20,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "11",
        fixed: Some(6),
        max: 6,
        numeric: true,
        check_digit: false,
    },
    AiSpec {
        ai: "13",
        fixed: Some(6),
        max: 6,
        numeric: true,
        check_digit: false,
    },
    AiSpec {
        ai: "15",
        fixed: Some(6),
        max: 6,
        numeric: true,
        check_digit: false,
    },
    AiSpec {
        ai: "17",
        fixed: Some(6),
        max: 6,
        numeric: true,
        check_digit: false,
    },
    AiSpec {
        ai: "20",
        fixed: Some(2),
        max: 2,
        numeric: true,
        check_digit: false,
    },
    AiSpec {
        ai: "21",
        fixed: None,
        max: 20,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "30",
        fixed: None,
        max: 8,
        numeric: true,
        check_digit: false,
    },
    AiSpec {
        ai: "37",
        fixed: None,
        max: 8,
        numeric: true,
        check_digit: false,
    },
    AiSpec {
        ai: "400",
        fixed: None,
        max: 30,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "410",
        fixed: Some(13),
        max: 13,
        numeric: true,
        check_digit: true,
    },
    AiSpec {
        ai: "414",
        fixed: Some(13),
        max: 13,
        numeric: true,
        check_digit: true,
    },
    AiSpec {
        ai: "8003",
        fixed: None,
        max: 30,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "8006",
        fixed: Some(18),
        max: 18,
        numeric: true,
        check_digit: true,
    },
    AiSpec {
        ai: "8018",
        fixed: Some(18),
        max: 18,
        numeric: true,
        check_digit: true,
    },
    AiSpec {
        ai: "91",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "92",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "93",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "94",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "95",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "96",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "97",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "98",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
    AiSpec {
        ai: "99",
        fixed: None,
        max: 90,
        numeric: false,
        check_digit: false,
    },
];

pub fn spec_for(ai: &str) -> Option<&'static AiSpec> {
    AIS.iter().find(|spec| spec.ai == ai)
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
    let fnc1 = elements.iter().any(|(ai, _)| {
        spec_for(ai)
            .map(|spec| spec.fixed.is_none())
            .unwrap_or(false)
    });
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
        let value = if let Some(fixed) = spec.fixed {
            if index + fixed > bytes.len() {
                return Err(Error::InvalidInput(format!(
                    "truncated value for AI {}",
                    spec.ai
                )));
            }
            let value = input[index..index + fixed].to_string();
            index += fixed;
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
                &format!("AI ({ai}) is not in the skeleton table"),
                Some(&element.ai),
            ));
            continue;
        };
        let value = &element.value;
        if let Some(fixed) = spec.fixed {
            if value.len() != fixed {
                issues.push(issue(
                    "gs1.length",
                    &format!("AI ({ai}) needs {fixed} characters, got {}", value.len()),
                    Some(&element.ai),
                ));
                continue;
            }
        } else if value.is_empty() || value.len() > spec.max {
            issues.push(issue(
                "gs1.length",
                &format!(
                    "AI ({ai}) needs 1..={} characters, got {}",
                    spec.max,
                    value.len()
                ),
                Some(&element.ai),
            ));
            continue;
        }
        if spec.numeric && !value.bytes().all(|b| b.is_ascii_digit()) {
            issues.push(issue(
                "gs1.numeric",
                &format!("AI ({ai}) must be numeric"),
                Some(&element.ai),
            ));
            continue;
        }
        if spec.check_digit && !check_digit_ok(value) {
            issues.push(issue(
                "gs1.check_digit",
                &format!("AI ({ai}) has a bad check digit"),
                Some(&element.ai),
            ));
        }
        if matches!(ai, "11" | "13" | "15" | "17") && !date_ok(value) {
            issues.push(issue(
                "gs1.date",
                &format!("AI ({ai}) is not a valid YYMMDD date: {value}"),
                Some(&element.ai),
            ));
        }
    }
    ValidationReport { issues }
}

fn issue(code: &str, message: &str, ai: Option<&AiCode>) -> ValidationIssue {
    ValidationIssue {
        severity: Severity::Error,
        code: code.to_string(),
        message: message.to_string(),
        ai: ai.cloned(),
    }
}

pub fn check_digit_ok(value: &str) -> bool {
    let digits: Vec<u8> = value.bytes().map(|b| b - b'0').collect();
    if digits.is_empty() {
        return false;
    }
    let body = &digits[..digits.len() - 1];
    let expected = batchmark_symbology::mod10_check_digit(body);
    digits[digits.len() - 1] == expected
}

fn date_ok(value: &str) -> bool {
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let month: u32 = value[2..4].parse().unwrap_or(0);
    let day: u32 = value[4..6].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

pub fn to_element_string(message: &Gs1Message) -> Result<String> {
    let mut out = String::new();
    for element in &message.elements {
        let spec = spec_for(element.ai.as_str())
            .ok_or_else(|| Error::InvalidInput(format!("unknown AI ({})", element.ai.0)))?;
        out.push_str(&element.ai.0);
        out.push_str(&element.value);
        if spec.fixed.is_none() {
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
        Error::Validation("a Digital Link requires a primary (01) GTIN in the skeleton".into())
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
    fn bracketed_round_trip() {
        let parsed = parse("(01)09501101530003(10)LOT123").expect("parse");
        let report = validate(&parsed);
        assert!(report.ok(), "{:?}", report.issues);
        assert_eq!(
            to_element_string(&parsed).unwrap(),
            "010950110153000310LOT123"
        );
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
    }

    #[test]
    fn digital_link_shape() {
        let parsed = parse("(01)09501101530003(10)LOT123").expect("parse");
        let link = digital_link(&parsed, "https://id.example.com/").expect("link");
        assert_eq!(link.path, vec!["01", "09501101530003"]);
        assert_eq!(link.query, vec![("10".to_string(), "LOT123".to_string())]);
    }
}
