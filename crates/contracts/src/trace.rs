//! Traceability contract: identifiers, batches, aggregation and EPCIS 2.0 events.
//!
//! Scope is SSCC/SGTIN and EPCIS only. No UDI, EU-FMD or GxP claims.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Gtin(pub String);

impl Gtin {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Sscc(pub String);

impl Sscc {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sgtin {
    pub gtin: Gtin,
    pub serial: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BatchId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    pub id: BatchId,
    pub gtin: Gtin,
    pub lot: String,
    /// ISO 8601 date, `YYYY-MM-DD`.
    pub expiry: Option<String>,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aggregation {
    pub parent: Sscc,
    pub children: Vec<Sgtin>,
    pub event_time: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Add,
    Observe,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectEvent {
    pub event_time: String,
    pub record_time: String,
    pub event_id: String,
    pub action: Action,
    pub biz_step: Option<String>,
    pub disposition: Option<String>,
    pub epcs: Vec<String>,
    pub read_point: Option<String>,
    pub biz_location: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AggregationEvent {
    pub event_time: String,
    pub record_time: String,
    pub event_id: String,
    pub action: Action,
    pub biz_step: Option<String>,
    pub disposition: Option<String>,
    pub parent: String,
    pub children: Vec<String>,
    pub read_point: Option<String>,
    pub biz_location: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransactionEvent {
    pub event_time: String,
    pub record_time: String,
    pub event_id: String,
    pub action: Action,
    pub biz_step: Option<String>,
    pub disposition: Option<String>,
    pub parent: Option<String>,
    pub children: Vec<String>,
    /// GS1 business transaction type, e.g. `urn:epcglobal:cbv:btt:desadv`.
    pub biz_transaction: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransformationEvent {
    pub event_time: String,
    pub record_time: String,
    pub event_id: String,
    pub biz_step: Option<String>,
    pub disposition: Option<String>,
    pub input_epcs: Vec<String>,
    pub output_epcs: Vec<String>,
    pub transformation_id: Option<String>,
    pub read_point: Option<String>,
    pub biz_location: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssociationEvent {
    pub event_time: String,
    pub record_time: String,
    pub event_id: String,
    pub action: Action,
    pub biz_step: Option<String>,
    pub disposition: Option<String>,
    pub parent: String,
    pub children: Vec<String>,
    pub read_point: Option<String>,
    pub biz_location: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Object(ObjectEvent),
    Aggregation(AggregationEvent),
    Transaction(TransactionEvent),
    Transformation(TransformationEvent),
    Association(AssociationEvent),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpcisDocument {
    pub context: Vec<String>,
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TraceOptions {
    pub biz_step: Option<String>,
    pub disposition: Option<String>,
    pub biz_location: Option<String>,
    pub read_point: Option<String>,
}
