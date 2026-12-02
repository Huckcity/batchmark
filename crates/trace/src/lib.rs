//! Serial allocation, aggregation and EPCIS 2.0 JSON.
//!
//! Scope is SSCC/SGTIN and EPCIS only; no UDI, EU-FMD or GxP claims.

use batchmark_contracts::trace::{
    Action, Aggregation, AggregationEvent, AssociationEvent, Batch, EpcisDocument, Event,
    ObjectEvent, Sgtin, TraceOptions, TransactionEvent, TransformationEvent,
};
use batchmark_contracts::{Error, Result, TraceEngine};
use serde_json::{json, Map, Value};

const OFFSET: &str = "+00:00";
const EVENT_TIME: &str = "2026-12-02T00:00:00.000Z";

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
        event_time: EVENT_TIME.into(),
        record_time: EVENT_TIME.into(),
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

/// A `TransactionEvent` linking the given serials to one business transaction.
///
/// `biz_transaction` is the transaction identifier (the `bizTransaction` value);
/// the official schema also requires a business transaction type, which we fix
/// to the EPCIS default `desadv` (despatch advice).
pub fn transaction_event(serials: &[Sgtin], biz_transaction: &str, action: Action) -> Event {
    Event::Transaction(TransactionEvent {
        event_time: EVENT_TIME.into(),
        record_time: EVENT_TIME.into(),
        event_id: "urn:uuid:00000000-0000-4000-8000-000000000005".into(),
        action,
        biz_step: Some("shipping".into()),
        disposition: Some("in_transit".into()),
        parent: None,
        children: serials
            .iter()
            .map(|serial| sgtin_urn(&serial.gtin.0, &serial.serial))
            .collect(),
        biz_transaction: Some(biz_transaction.into()),
    })
}

/// A `TransformationEvent` consuming `inputs` and producing `outputs`.
pub fn transformation_event(inputs: &[Sgtin], outputs: &[Sgtin], transformation_id: &str) -> Event {
    let epcs = |serials: &[Sgtin]| {
        serials
            .iter()
            .map(|serial| sgtin_urn(&serial.gtin.0, &serial.serial))
            .collect::<Vec<_>>()
    };
    Event::Transformation(TransformationEvent {
        event_time: EVENT_TIME.into(),
        record_time: EVENT_TIME.into(),
        event_id: "urn:uuid:00000000-0000-4000-8000-000000000003".into(),
        biz_step: Some("commissioning".into()),
        disposition: Some("in_progress".into()),
        input_epcs: epcs(inputs),
        output_epcs: epcs(outputs),
        transformation_id: Some(transformation_id.into()),
        read_point: None,
        biz_location: None,
    })
}

/// An `AssociationEvent` attaching `children` to a parent GRAI/SSCC/SGIN.
pub fn association_event(parent: &str, children: &[Sgtin], action: Action) -> Event {
    Event::Association(AssociationEvent {
        event_time: EVENT_TIME.into(),
        record_time: EVENT_TIME.into(),
        event_id: "urn:uuid:00000000-0000-4000-8000-000000000004".into(),
        action,
        biz_step: Some("assembling".into()),
        disposition: Some("in_progress".into()),
        parent: parent.into(),
        children: children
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
) {
    map.insert("type".into(), json!(kind));
    map.insert("eventTime".into(), json!(event_time));
    map.insert("recordTime".into(), json!(record_time));
    map.insert("eventTimeZoneOffset".into(), json!(OFFSET));
    map.insert("eventID".into(), json!(event_id));
}

fn put_optional(map: &mut Map<String, Value>, key: &str, value: &Option<String>) {
    if let Some(value) = value {
        map.insert(key.to_string(), Value::String(value.clone()));
    }
}

fn put_location(map: &mut Map<String, Value>, point: &Option<String>, location: &Option<String>) {
    if let Some(value) = point {
        map.insert("readPoint".into(), json!({ "id": value }));
    }
    if let Some(value) = location {
        map.insert("bizLocation".into(), json!({ "id": value }));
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
            );
            map.insert("action".into(), json!(action_str(object.action)));
            put_optional(&mut map, "bizStep", &object.biz_step);
            put_optional(&mut map, "disposition", &object.disposition);
            map.insert("epcList".into(), json!(object.epcs));
            put_location(&mut map, &object.read_point, &object.biz_location);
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
            );
            map.insert("action".into(), json!(action_str(aggregation.action)));
            put_optional(&mut map, "bizStep", &aggregation.biz_step);
            put_optional(&mut map, "disposition", &aggregation.disposition);
            map.insert("parentID".into(), json!(aggregation.parent));
            map.insert("childEPCs".into(), json!(aggregation.children));
            put_location(&mut map, &aggregation.read_point, &aggregation.biz_location);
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
            );
            map.insert("action".into(), json!(action_str(transaction.action)));
            put_optional(&mut map, "bizStep", &transaction.biz_step);
            put_optional(&mut map, "disposition", &transaction.disposition);
            if let Some(parent) = &transaction.parent {
                map.insert("parentID".into(), json!(parent));
            }
            map.insert("epcList".into(), json!(transaction.children));
            if let Some(biz) = &transaction.biz_transaction {
                map.insert(
                    "bizTransactionList".into(),
                    json!([{ "type": "desadv", "bizTransaction": biz }]),
                );
            }
            Value::Object(map)
        }
        Event::Transformation(transformation) => {
            let mut map = Map::new();
            header(
                &mut map,
                "TransformationEvent",
                &transformation.event_time,
                &transformation.record_time,
                &transformation.event_id,
            );
            put_optional(&mut map, "bizStep", &transformation.biz_step);
            put_optional(&mut map, "disposition", &transformation.disposition);
            map.insert("inputEPCList".into(), json!(transformation.input_epcs));
            map.insert("outputEPCList".into(), json!(transformation.output_epcs));
            put_optional(
                &mut map,
                "transformationID",
                &transformation.transformation_id,
            );
            put_location(
                &mut map,
                &transformation.read_point,
                &transformation.biz_location,
            );
            Value::Object(map)
        }
        Event::Association(association) => {
            let mut map = Map::new();
            header(
                &mut map,
                "AssociationEvent",
                &association.event_time,
                &association.record_time,
                &association.event_id,
            );
            map.insert("action".into(), json!(action_str(association.action)));
            put_optional(&mut map, "bizStep", &association.biz_step);
            put_optional(&mut map, "disposition", &association.disposition);
            map.insert("parentID".into(), json!(association.parent));
            map.insert("childEPCs".into(), json!(association.children));
            put_location(&mut map, &association.read_point, &association.biz_location);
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
    use batchmark_contracts::trace::{BatchId, Gtin, Sscc};
    use std::collections::HashSet;

    fn batch() -> Batch {
        Batch {
            id: BatchId("B1".into()),
            gtin: Gtin("09501101530003".into()),
            lot: "LOT123".into(),
            expiry: None,
            quantity: 10,
        }
    }

    fn aggregation_event(serials: &[Sgtin]) -> Event {
        Engine
            .aggregate(&Aggregation {
                parent: Sscc("urn:epc:id:sscc:950110.0000000001".into()),
                children: serials.to_vec(),
                event_time: EVENT_TIME.into(),
            })
            .unwrap()
            .remove(0)
    }

    fn generated_events() -> Vec<Event> {
        let batch = batch();
        let serials = allocate(&batch, 3).unwrap();
        vec![
            object_event(&batch, &serials[..1]),
            aggregation_event(&serials[..2]),
            transaction_event(&serials[..1], "urn:epc:id:gdti:950110.1.400", Action::Add),
            transformation_event(
                &serials[..1],
                &serials[1..2],
                "urn:epc:id:gdti:950110.1.400",
            ),
            association_event("urn:epc:id:grai:950110.1.987", &serials[..2], Action::Add),
        ]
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
    fn all_event_kinds_have_required_fields() {
        let document = Engine
            .epcis(&generated_events(), &TraceOptions::default())
            .unwrap();
        let value = epcis_json(&document);
        assert_eq!(value["type"], "EPCISDocument");
        let list = value["epcisBody"]["eventList"].as_array().unwrap();
        let kinds: Vec<&str> = list
            .iter()
            .map(|event| event["type"].as_str().unwrap())
            .collect();
        assert_eq!(
            kinds,
            vec![
                "ObjectEvent",
                "AggregationEvent",
                "TransactionEvent",
                "TransformationEvent",
                "AssociationEvent"
            ]
        );

        let mut ids = HashSet::new();
        for event in list {
            for key in [
                "type",
                "eventTime",
                "recordTime",
                "eventTimeZoneOffset",
                "eventID",
            ] {
                assert!(event.get(key).is_some(), "missing common field {key}");
            }
            assert_eq!(event["eventTime"], EVENT_TIME);
            assert_eq!(event["eventTimeZoneOffset"], OFFSET);
            assert!(
                ids.insert(event["eventID"].as_str().unwrap().to_string()),
                "duplicate eventID"
            );
            let required: &[&str] = match event["type"].as_str().unwrap() {
                "ObjectEvent" => &["action", "epcList"],
                "AggregationEvent" => &["action", "parentID", "childEPCs"],
                "TransactionEvent" => &["action", "bizTransactionList", "epcList"],
                "TransformationEvent" => &["inputEPCList", "outputEPCList", "transformationID"],
                "AssociationEvent" => &["action", "parentID", "childEPCs"],
                other => panic!("unexpected event type {other}"),
            };
            for key in required {
                assert!(event.get(*key).is_some(), "missing event field {key}");
            }
        }
    }

    #[test]
    fn transaction_event_matches_official_shape() {
        let serials = allocate(&batch(), 2).unwrap();
        let value = event_json(&transaction_event(
            &serials,
            "urn:epc:id:gdti:950110.1.400",
            Action::Observe,
        ));
        assert_eq!(value["type"], "TransactionEvent");
        assert_eq!(value["action"], "OBSERVE");
        assert_eq!(value["epcList"].as_array().unwrap().len(), 2);
        assert!(value.get("childEPCs").is_none());
        assert!(value.get("parentID").is_none());
        let list = value["bizTransactionList"].as_array().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["type"], "desadv");
        assert_eq!(list[0]["bizTransaction"], "urn:epc:id:gdti:950110.1.400");
    }

    #[test]
    fn transformation_event_matches_official_shape() {
        let serials = allocate(&batch(), 2).unwrap();
        let value = event_json(&transformation_event(
            &serials[..1],
            &serials[1..2],
            "urn:epc:id:gdti:950110.1.400",
        ));
        assert_eq!(value["type"], "TransformationEvent");
        assert!(value.get("action").is_none());
        let input = sgtin_urn(&serials[0].gtin.0, &serials[0].serial);
        let output = sgtin_urn(&serials[1].gtin.0, &serials[1].serial);
        assert_eq!(value["inputEPCList"][0].as_str(), Some(input.as_str()));
        assert_eq!(value["outputEPCList"][0].as_str(), Some(output.as_str()));
        assert_eq!(value["transformationID"], "urn:epc:id:gdti:950110.1.400");
    }

    #[test]
    fn association_event_matches_official_shape() {
        let serials = allocate(&batch(), 2).unwrap();
        let value = event_json(&association_event(
            "urn:epc:id:grai:950110.1.987",
            &serials,
            Action::Delete,
        ));
        assert_eq!(value["type"], "AssociationEvent");
        assert_eq!(value["action"], "DELETE");
        assert_eq!(value["parentID"], "urn:epc:id:grai:950110.1.987");
        assert_eq!(value["childEPCs"].as_array().unwrap().len(), 2);
        assert!(value.get("epcList").is_none());
    }

    #[test]
    fn aggregation_event_matches_official_shape() {
        let serials = allocate(&batch(), 2).unwrap();
        let value = event_json(&aggregation_event(&serials));
        assert_eq!(value["type"], "AggregationEvent");
        assert_eq!(value["action"], "ADD");
        assert_eq!(value["parentID"], "urn:epc:id:sscc:950110.0000000001");
        assert_eq!(value["childEPCs"].as_array().unwrap().len(), 2);
        assert!(value.get("epcList").is_none());
    }
}
