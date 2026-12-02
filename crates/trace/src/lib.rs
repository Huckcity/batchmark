//! Serial allocation, aggregation and EPCIS 2.0 JSON.
//!
//! Scope is SSCC/SGTIN and EPCIS only; no UDI, EU-FMD or GxP claims.

use batchmark_contracts::trace::{
    Action, Aggregation, AggregationEvent, Batch, EpcisDocument, Event, ObjectEvent, Sgtin,
    TraceOptions,
};
use batchmark_contracts::{Error, Result, TraceEngine};
use serde_json::{json, Map, Value};

const OFFSET: &str = "+00:00";

pub struct Engine;

impl TraceEngine for Engine {
    fn allocate(&self, batch: &Batch, count: u32) -> Result<Vec<Sgtin>> {
        allocate(batch, count)
    }

    fn aggregate(&self, aggregation: &Aggregation) -> Result<Vec<Event>> {
        Ok(vec![Event::Aggregation(AggregationEvent {
            event_time: aggregation.event_time.clone(),
            record_time: aggregation.event_time.clone(),
            event_id: "urn:uuid:00000000-0000-4000-8000-000000000001".into(),
            action: Action::Add,
            biz_step: Some("packing".into()),
            disposition: Some("in_progress".into()),
            parent: aggregation.parent.0.clone(),
            children: aggregation
                .children
                .iter()
                .map(|child| sgtin_urn(&child.gtin.0, &child.serial))
                .collect(),
            read_point: None,
            biz_location: None,
        })])
    }

    fn epcis(&self, events: &[Event], _options: &TraceOptions) -> Result<EpcisDocument> {
        Ok(EpcisDocument {
            context: vec!["https://ref.gs1.org/standards/epcis/2.0.0/epcis-context.jsonld".into()],
            events: events.to_vec(),
        })
    }
}

pub fn allocate(batch: &Batch, count: u32) -> Result<Vec<Sgtin>> {
    if batch.gtin.0.len() < 14 {
        return Err(Error::InvalidInput(format!(
            "GTIN {:?} is too short",
            batch.gtin.0
        )));
    }
    if count > 1_000_000 {
        return Err(Error::InvalidInput(
            "refusing to allocate >1M serials".into(),
        ));
    }
    Ok((0..count)
        .map(|index| Sgtin {
            gtin: batch.gtin.clone(),
            serial: format!("{}{:06}", batch.lot, index + 1),
        })
        .collect())
}

pub fn sgtin_urn(gtin: &str, serial: &str) -> String {
    let digits: Vec<char> = gtin.chars().collect();
    if digits.len() >= 14 {
        let prefix: String = digits[1..7].iter().collect();
        let item: String = digits[7..14].iter().collect();
        format!("urn:epc:id:sgtin:{prefix}.{item}.{serial}")
    } else {
        format!("urn:epc:id:sgtin:{gtin}.0.{serial}")
    }
}

pub fn object_event(_batch: &Batch, serials: &[Sgtin]) -> Event {
    Event::Object(ObjectEvent {
        event_time: "2026-12-02T00:00:00.000Z".into(),
        record_time: "2026-12-02T00:00:00.000Z".into(),
        event_id: "urn:uuid:00000000-0000-4000-8000-000000000000".into(),
        action: Action::Add,
        biz_step: Some("commissioning".into()),
        disposition: Some("active".into()),
        epcs: serials
            .iter()
            .map(|serial| sgtin_urn(&serial.gtin.0, &serial.serial))
            .collect(),
        read_point: None,
        biz_location: None,
    })
}

fn action_str(action: Action) -> &'static str {
    match action {
        Action::Add => "ADD",
        Action::Observe => "OBSERVE",
        Action::Delete => "DELETE",
    }
}

fn header(
    map: &mut Map<String, Value>,
    kind: &str,
    event_time: &str,
    record_time: &str,
    event_id: &str,
    action: Action,
) {
    map.insert("type".into(), json!(kind));
    map.insert("eventTime".into(), json!(event_time));
    map.insert("recordTime".into(), json!(record_time));
    map.insert("eventTimeZoneOffset".into(), json!(OFFSET));
    map.insert("eventID".into(), json!(event_id));
    map.insert("action".into(), json!(action_str(action)));
}

fn put_optional(map: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    if let Some(value) = value {
        map.insert(key.to_string(), Value::String(value.clone()));
    }
}

pub fn event_json(event: &Event) -> Value {
    match event {
        Event::Object(object) => {
            let mut map = Map::new();
            header(
                &mut map,
                "ObjectEvent",
                &object.event_time,
                &object.record_time,
                &object.event_id,
                object.action,
            );
            put_optional(&mut map, "bizStep", &object.biz_step);
            put_optional(&mut map, "disposition", &object.disposition);
            map.insert("epcList".into(), json!(object.epcs));
            if let Some(point) = &object.read_point {
                map.insert("readPoint".into(), json!({ "id": point }));
            }
            if let Some(location) = &object.biz_location {
                map.insert("bizLocation".into(), json!({ "id": location }));
            }
            Value::Object(map)
        }
        Event::Aggregation(aggregation) => {
            let mut map = Map::new();
            header(
                &mut map,
                "AggregationEvent",
                &aggregation.event_time,
                &aggregation.record_time,
                &aggregation.event_id,
                aggregation.action,
            );
            put_optional(&mut map, "bizStep", &aggregation.biz_step);
            put_optional(&mut map, "disposition", &aggregation.disposition);
            map.insert("parentID".into(), json!(aggregation.parent));
            map.insert("childEPCs".into(), json!(aggregation.children));
            if let Some(point) = &aggregation.read_point {
                map.insert("readPoint".into(), json!({ "id": point }));
            }
            if let Some(location) = &aggregation.biz_location {
                map.insert("bizLocation".into(), json!({ "id": location }));
            }
            Value::Object(map)
        }
        Event::Transaction(transaction) => {
            let mut map = Map::new();
            header(
                &mut map,
                "TransactionEvent",
                &transaction.event_time,
                &transaction.record_time,
                &transaction.event_id,
                transaction.action,
            );
            put_optional(&mut map, "bizStep", &transaction.biz_step);
            put_optional(&mut map, "disposition", &transaction.disposition);
            if let Some(parent) = &transaction.parent {
                map.insert("parentID".into(), json!(parent));
            }
            map.insert("childEPCs".into(), json!(transaction.children));
            if let Some(biz) = &transaction.biz_transaction {
                map.insert(
                    "bizTransactionList".into(),
                    json!([{ "type": "desadv", "bizTransaction": biz }]),
                );
            }
            Value::Object(map)
        }
    }
}

pub fn epcis_json(document: &EpcisDocument) -> Value {
    let events: Vec<Value> = document.events.iter().map(event_json).collect();
    json!({
        "@context": document.context,
        "type": "EPCISDocument",
        "schemaVersion": "2.0",
        "creationDate": "2026-12-02T00:00:00.000Z",
        "epcisBody": { "eventList": events }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use batchmark_contracts::trace::{BatchId, Gtin};

    fn batch() -> Batch {
        Batch {
            id: BatchId("B1".into()),
            gtin: Gtin("09501101530003".into()),
            lot: "LOT123".into(),
            expiry: None,
            quantity: 10,
        }
    }

    #[test]
    fn allocation_is_deterministic_and_serialised() {
        let serials = allocate(&batch(), 3).unwrap();
        assert_eq!(serials.len(), 3);
        assert_eq!(serials[0].serial, "LOT123000001");
        assert_eq!(
            sgtin_urn(&serials[0].gtin.0, &serials[0].serial),
            "urn:epc:id:sgtin:950110.1530003.LOT123000001"
        );
    }

    #[test]
    fn epcis_document_has_required_shape() {
        let serials = allocate(&batch(), 2).unwrap();
        let engine = Engine;
        let document = engine
            .epcis(
                &[object_event(&batch(), &serials)],
                &TraceOptions::default(),
            )
            .unwrap();
        let value = epcis_json(&document);
        assert_eq!(value["type"], "EPCISDocument");
        assert_eq!(value["schemaVersion"], "2.0");
        let event = &value["epcisBody"]["eventList"][0];
        assert_eq!(event["eventTimeZoneOffset"], "+00:00");
        assert!(value["epcisBody"]["eventList"].as_array().unwrap().len() == 1);
    }
}
