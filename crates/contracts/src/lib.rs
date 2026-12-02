//! Frozen contracts for Batchmark.
//!
//! This crate is the shared data model (`LabelDoc`, `Batch`, `Event`) and the public API of every
//! component. **Only the orchestrator edits it.** A workstream that needs a change proposes it in
//! `docs/WORKSTREAMS.md`; the orchestrator applies it and announces the version bump.
//!
//! Rules:
//! - No component-specific implementation lives here beyond trivial helpers.
//! - Serialized shapes are versioned by [`SCHEMA_VERSION`]; changing them requires a migration
//!   note in `docs/CHARTER.md`.
//! - Every geometry value is exact integer micrometres or device dots. No floats in the IR.

pub const SCHEMA_VERSION: u32 = 3;

pub mod diagnostic;
pub mod engine;
pub mod gs1;
pub mod label;
pub mod printer;
pub mod render;
pub mod symbology;
pub mod trace;
pub mod units;
pub mod verify;

pub use diagnostic::{Diagnostic, Error, Result, Severity, Span};
pub use engine::{
    Gs1Engine, LayoutEngine, PrinterDialectEngine, SymbologyEngine, TraceEngine, Verifier,
};
pub use gs1::{AiCode, DigitalLink, ElementString, Gs1Message, ValidationIssue, ValidationReport};
pub use label::{
    Align, BarcodeNode, BuiltinFont, Color, Document, Expr, FontRef, HriOptions, HriPosition,
    ImageFit, ImageNode, ImageSource, LabelSpec, Node, NodeId, NodeKind, Orientation, Overflow,
    Rotation, Shape, ShapeNode, Stroke, TableNode, TextNode, TextStyle, Transform, Value,
    ValueKind, Variable, VerticalAlign, WrapMode,
};
pub use printer::{CommandStream, Dialect, EmitOptions, InterpretOptions, InterpretedJob};
pub use render::{
    LaidOutItem, Layout, LayoutOptions, LayoutPage, PixelFormat, PixelPoint, PixelRect, Raster,
    RenderOptions, ShapePlacement, SymbolPlacement, TextRun,
};
pub use symbology::{
    DecodeOptions, Decoded, EccLevel, EncodeOptions, EncodeRequest, ModuleGrid, QuietZone, Symbol,
    Symbology,
};
pub use trace::{
    Action, Aggregation, AggregationEvent, AssociationEvent, Batch, BatchId, EpcisDocument, Event,
    Gtin, ObjectEvent, Sgtin, Sscc, TraceOptions, TransactionEvent, TransformationEvent,
};
pub use units::{Dots, Dpi, Margin, Microns, Point, Rect, Size};
pub use verify::{
    Defect, DefectKind, Grade, GradeMetric, GradeReport, GradeScore, MetricName, ADVISORY_ONLY,
};
