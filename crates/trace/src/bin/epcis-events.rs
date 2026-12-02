//! Emit one EPCIS 2.0 document containing every supported event kind.
//!
//! Used by `bench/judges/trace/run.py` to validate the engine's JSON for
//! object, aggregation, transaction, transformation and association events
//! against the official GS1 schemas.

use batchmark_contracts::trace::{Action, Aggregation, Batch, BatchId, Gtin, Sscc, TraceOptions};
use batchmark_contracts::TraceEngine;
use batchmark_trace::{
    allocate, association_event, epcis_json, object_event, transaction_event, transformation_event,
    Engine,
};
use std::error::Error;

const EVENT_TIME: &str = "2026-12-02T00:00:00.000Z";

fn demo_batch() -> Batch {
    Batch {
        id: BatchId("BATCH-2026-1202".into()),
        gtin: Gtin("09501101530003".into()),
        lot: "LOT123".into(),
        expiry: Some("2027-06-30".into()),
        quantity: 4,
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let batch = demo_batch();
    let serials = allocate(&batch, 4)?;

    let mut events = vec![object_event(&batch, &serials[..1])];
    events.extend(Engine.aggregate(&Aggregation {
        parent: Sscc("urn:epc:id:sscc:950110.0000000001".into()),
        children: serials[..2].to_vec(),
        event_time: EVENT_TIME.into(),
    })?);
    events.push(transaction_event(
        &serials[..1],
        "urn:epc:id:gdti:950110.1.400",
        Action::Add,
    ));
    events.push(transformation_event(
        &serials[..1],
        &serials[1..2],
        "urn:epc:id:gdti:950110.1.400",
    ));
    events.push(association_event(
        "urn:epc:id:grai:950110.1.987",
        &serials[..2],
        Action::Add,
    ));

    let document = Engine.epcis(&events, &TraceOptions::default())?;
    println!("{}", serde_json::to_string(&epcis_json(&document))?);
    Ok(())
}
