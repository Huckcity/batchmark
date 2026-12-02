//! GS1 data contract: application identifiers, element strings, validation, Digital Link.
//!
//! `crates/gs1` implements the rules; this module only fixes the shapes so every other component
//! can depend on them.

use crate::diagnostic::Severity;
use serde::{Deserialize, Serialize};

/// A GS1 application identifier, stored as its digits (`"01"`, `"10"`, `"8003"`, `"710"`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct AiCode(pub String);

impl AiCode {
    pub fn new(code: impl Into<String>) -> Self {
        Self(code.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementString {
    pub ai: AiCode,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Gs1Message {
    pub elements: Vec<ElementString>,
    /// True when the message was parsed from / must be encoded as a GS1 element string (FNC1).
    pub fnc1: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub ai: Option<AiCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ValidationReport {
    pub issues: Vec<ValidationIssue>,
}

impl ValidationReport {
    pub fn ok(&self) -> bool {
        !self
            .issues
            .iter()
            .any(|issue| issue.severity == Severity::Error)
    }

    pub fn errors(&self) -> impl Iterator<Item = &ValidationIssue> {
        self.issues
            .iter()
            .filter(|issue| issue.severity == Severity::Error)
    }
}

/// A GS1 Digital Link (ISO/IEC 18975), separate from the element string it compresses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigitalLink {
    pub domain: String,
    pub path: Vec<String>,
    pub query: Vec<(String, String)>,
}
