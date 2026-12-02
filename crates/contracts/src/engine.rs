//! The public API of each component, as traits. Implementations live in their own crates; the
//! wiring factories at the bottom are the orchestrator's spine step and are intentionally
//! unimplemented until then.

use crate::diagnostic::Result;
use crate::gs1::{DigitalLink, Gs1Message, ValidationReport};
use crate::label::Document;
use crate::printer::{CommandStream, Dialect, EmitOptions, InterpretOptions, InterpretedJob};
use crate::render::{Layout, LayoutOptions, Raster, RenderOptions};
use crate::symbology::{DecodeOptions, Decoded, EncodeRequest, Symbol, Symbology};
use crate::trace::{Aggregation, Batch, EpcisDocument, Event, Sgtin, TraceOptions};
use crate::verify::GradeReport;

pub trait SymbologyEngine: Send + Sync {
    fn supported(&self) -> &'static [Symbology];
    fn encode(&self, request: &EncodeRequest<'_>) -> Result<Symbol>;
    fn decode(&self, raster: &Raster, options: &DecodeOptions) -> Result<Vec<Decoded>>;
}

pub trait Gs1Engine: Send + Sync {
    /// Parse an element string (with `\x1d`/FNC1 separators) into AIs and values.
    fn parse(&self, element_string: &str) -> Result<Gs1Message>;
    fn validate(&self, message: &Gs1Message) -> ValidationReport;
    /// Canonical element string, FNC1 separators included.
    fn to_element_string(&self, message: &Gs1Message) -> Result<String>;
    fn digital_link(&self, message: &Gs1Message, base_url: &str) -> Result<DigitalLink>;
}

pub trait LayoutEngine: Send + Sync {
    fn layout(&self, document: &Document, options: &LayoutOptions) -> Result<Layout>;
    fn render(&self, document: &Document, options: &RenderOptions) -> Result<Vec<Raster>>;
    fn export_svg(&self, document: &Document, options: &RenderOptions) -> Result<String>;
}

pub trait PrinterDialectEngine: Send + Sync {
    fn dialect(&self) -> Dialect;
    fn emit(&self, document: &Document, options: &EmitOptions) -> Result<CommandStream>;
    fn interpret(&self, source: &[u8], options: &InterpretOptions) -> Result<InterpretedJob>;
}

/// Advisory only: J5 is unjudged (see [`crate::verify`]).
pub trait Verifier: Send + Sync {
    fn verify(&self, raster: &Raster, symbology: Symbology) -> Result<GradeReport>;
}

pub trait TraceEngine: Send + Sync {
    fn allocate(&self, batch: &Batch, count: u32) -> Result<Vec<Sgtin>>;
    fn aggregate(&self, aggregation: &Aggregation) -> Result<Vec<Event>>;
    fn epcis(&self, events: &[Event], options: &TraceOptions) -> Result<EpcisDocument>;
}

// ---------------------------------------------------------------------------------------------
// Wiring points. The spine (checkpoint 3) returns real implementations from these; until then
// they panic so no component accidentally builds against a stub.
// ---------------------------------------------------------------------------------------------

pub fn symbology_engine() -> Box<dyn SymbologyEngine> {
    todo!("wired in spine step 3")
}

pub fn gs1_engine() -> Box<dyn Gs1Engine> {
    todo!("wired in spine step 3")
}

pub fn layout_engine() -> Box<dyn LayoutEngine> {
    todo!("wired in spine step 3")
}

pub fn printer_dialect(dialect: Dialect) -> Box<dyn PrinterDialectEngine> {
    let _ = dialect;
    todo!("wired in spine step 3")
}

pub fn verifier() -> Box<dyn Verifier> {
    todo!("wired in spine step 3")
}

pub fn trace_engine() -> Box<dyn TraceEngine> {
    todo!("wired in spine step 3")
}
