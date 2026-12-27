//! WASM surface for the Batchmark M1 label designer.
//!
//! The browser owns the form state and builds a `LabelDoc` as JSON; this crate is a thin,
//! adapter over `labeldoc`, `symbology`, `gs1`, `licence` and `batch`. No filesystem, no network.
//! Every fallible entry point returns `Err(JsValue)` or a JSON object that says what is wrong, so
//! the page can show an error state instead of dying on a panic.

use batchmark_batch::{Format, Run};
use batchmark_contracts::gs1::{AiCode, ElementString, Gs1Message};
use batchmark_contracts::label::Document;
use batchmark_contracts::render::{LayoutOptions, RenderOptions};
use batchmark_contracts::symbology::{EncodeOptions, EncodeRequest, Symbology};
use batchmark_contracts::units::{Dpi, Microns};
use batchmark_labeldoc::face;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

fn js_error(message: impl Into<String>) -> JsValue {
    JsValue::from_str(&message.into())
}

fn parse_document(doc_json: &str) -> Result<Document, JsValue> {
    serde_json::from_str(doc_json)
        .map_err(|error| js_error(format!("invalid label document: {error}")))
}

fn dpi(value: u32) -> Dpi {
    Dpi(value.clamp(1, 1200) as u16)
}

fn render_options(value: u32) -> RenderOptions {
    RenderOptions {
        dpi: dpi(value),
        ..RenderOptions::default()
    }
}

/// Render the first label page to a PNG (8-bit grayscale, monochrome source).
#[wasm_bindgen]
pub fn render_png(doc_json: &str, dpi_value: u32) -> Result<Vec<u8>, JsValue> {
    let document = parse_document(doc_json)?;
    let raster = batchmark_labeldoc::render_one(&document, &render_options(dpi_value))
        .map_err(|error| js_error(error.to_string()))?;
    batchmark_labeldoc::pngio::encode(&raster).map_err(|error| js_error(error.to_string()))
}

/// Render the first label page to SVG.
#[wasm_bindgen]
pub fn render_svg(doc_json: &str, dpi_value: u32) -> Result<String, JsValue> {
    let document = parse_document(doc_json)?;
    batchmark_labeldoc::export_svg(&document, &render_options(dpi_value))
        .map_err(|error| js_error(error.to_string()))
}

/// Whole dots in a length, the way the renderer rounds it.
fn dots(microns: f64, dpi_value: u32) -> u32 {
    Microns(microns.round() as i64)
        .dots(dpi(dpi_value))
        .0
        .max(1) as u32
}

/// Width in millimetres of a line of label text.
#[wasm_bindgen]
pub fn text_width_mm(text: &str, size_microns: f64, dpi_value: u32) -> f64 {
    let (width, _) = face::extent(text, dots(size_microns, dpi_value).max(7));
    f64::from(width) * 25.4 / f64::from(dpi(dpi_value).0)
}

/// Characters in `text` that the label font has no shape for.
#[wasm_bindgen]
pub fn missing_characters(text: &str) -> String {
    face::missing(text).into_iter().collect()
}

/// The label as a ZPL file, printed `copies` times. The printer draws exactly the dots in the
/// preview, so the barcode does not depend on the printer's own fonts or encoder.
#[wasm_bindgen]
pub fn emit_zpl(doc_json: &str, copies: u32) -> Result<String, JsValue> {
    let document = parse_document(doc_json)?;
    let raster = batchmark_labeldoc::render_one(
        &document,
        &RenderOptions {
            dpi: document.label.dpi,
            ..RenderOptions::default()
        },
    )
    .map_err(|error| js_error(error.to_string()))?;
    Ok(batchmark_zpl::graphic::label(&raster, copies))
}

/// Parse, validate and canonicalise a GS1 element string. Always returns JSON:
/// `{ ok, canonical, elements, issues }`.
#[wasm_bindgen]
pub fn gs1_check(text: &str) -> String {
    match batchmark_gs1::parse(text) {
        Ok(message) => gs1_report(&message),
        Err(error) => json!({
            "ok": false,
            "canonical": "",
            "elements": [],
            "issues": [{
                "severity": "Error",
                "code": "gs1.parse",
                "message": error.to_string(),
                "ai": null,
            }],
        })
        .to_string(),
    }
}

/// The same check for values that are already separate, as `[["01", "..."], ["10", "..."]]`. A
/// lot number may contain brackets, which a written element string cannot tell from the start of
/// the next field.
#[wasm_bindgen]
pub fn gs1_check_elements(elements_json: &str) -> Result<String, JsValue> {
    let elements: Vec<(String, String)> =
        serde_json::from_str(elements_json).map_err(|error| js_error(error.to_string()))?;
    Ok(gs1_report(&Gs1Message {
        elements: elements
            .into_iter()
            .map(|(ai, value)| ElementString {
                ai: AiCode::new(ai),
                value,
            })
            .collect(),
        fnc1: true,
    }))
}

fn gs1_report(message: &Gs1Message) -> String {
    let report = batchmark_gs1::validate(message);
    let elements: Vec<Value> = message
        .elements
        .iter()
        .map(|element| {
            json!({
                "ai": element.ai.as_str(),
                "value": element.value,
            })
        })
        .collect();
    json!({
        "ok": report.ok(),
        "canonical": batchmark_gs1::to_element_string(message).unwrap_or_default(),
        "elements": elements,
        "issues": report.issues,
    })
    .to_string()
}

/// Encoded geometry for a payload, used by the designer to size a symbol to the stock.
/// `symbology` is a contract name, such as `code128` or `ean-13`.
#[wasm_bindgen]
pub fn symbol_info(symbology_name: &str, data: &str, gs1: bool) -> String {
    let Some(symbology) = Symbology::from_name(symbology_name) else {
        return json!({
            "ok": false,
            "error": format!("unknown symbology {symbology_name:?}"),
        })
        .to_string();
    };
    let request = EncodeRequest {
        symbology,
        data: data.as_bytes(),
        options: EncodeOptions {
            gs1,
            ..EncodeOptions::default()
        },
    };
    match batchmark_symbology::encode(&request) {
        Ok(symbol) => json!({
            "ok": true,
            "name": symbology.name(),
            "modules_x": symbol.grid.width,
            "modules_y": symbol.grid.height,
            "quiet_zone": symbol.quiet_zone.modules,
            "human_readable": symbol.human_readable,
            "payload_len": symbol.payload.len(),
        })
        .to_string(),
        Err(error) => json!({
            "ok": false,
            "error": error.to_string(),
        })
        .to_string(),
    }
}

/// Laid-out items and diagnostics, for the designer's status strip. Coordinates are device
/// pixels at `dpi_value`.
#[wasm_bindgen]
pub fn layout_json(doc_json: &str, dpi_value: u32) -> Result<String, JsValue> {
    let document = parse_document(doc_json)?;
    let layout = batchmark_labeldoc::layout(
        &document,
        &LayoutOptions {
            dpi: dpi(dpi_value),
            data_row: None,
        },
    )
    .map_err(|error| js_error(error.to_string()))?;
    serde_json::to_string(&layout).map_err(|error| js_error(error.to_string()))
}

/// The key that signed licences are checked against.
#[cfg(not(feature = "test-key"))]
const LICENCE_PUBLIC_KEY: &str = batchmark_licence::PUBLIC_KEY;

/// The public half of the test seed, thirty-two bytes of 7.
#[cfg(feature = "test-key")]
const LICENCE_PUBLIC_KEY: &str = "6kpsY-KcUgq-9VB7Ey7F-ZVHdq6-vnuSQh7qaRRG0iw";

fn licence(key: &str) -> batchmark_licence::Result<batchmark_licence::Claims> {
    let now = (js_sys::Date::now() / 1_000.0) as u64;
    batchmark_licence::verify_at(key, LICENCE_PUBLIC_KEY, now)
}

/// Check a Pro licence key on this machine: `{ ok, email, expires }` or `{ ok, message }`.
#[wasm_bindgen]
pub fn licence_check(key: &str) -> String {
    match licence(key) {
        Ok(claims) => json!({
            "ok": true,
            "email": claims.email,
            "expires": claims.exp.map(batchmark_licence::format_date),
        }),
        Err(error) => json!({ "ok": false, "message": error.to_string() }),
    }
    .to_string()
}

/// Why a label must not be printed, or an empty string when it may be.
#[wasm_bindgen]
pub fn label_problem(doc_json: &str) -> Result<String, JsValue> {
    let document = parse_document(doc_json)?;
    Ok(batchmark_batch::check(&document)
        .err()
        .map(|problem| problem.to_string())
        .unwrap_or_default())
}

/// How many labels one print run may hold without a licence key.
#[wasm_bindgen]
pub fn free_labels() -> u32 {
    batchmark_batch::FREE_LABELS
}

/// How many pages one PDF may hold.
#[wasm_bindgen]
pub fn max_pdf_pages() -> u32 {
    batchmark_batch::MAX_PDF_PAGES
}

/// A print run: many labels in, one PDF or ZPL file out. The licence limits are applied in
/// `batchmark_batch`, not by the page.
#[wasm_bindgen]
pub struct PrintRun(Run);

#[wasm_bindgen]
impl PrintRun {
    /// `format` is `pdf` or `zpl`. A key that does not check out gives an unlicensed run.
    #[wasm_bindgen(constructor)]
    pub fn new(format: &str, key: &str) -> Result<PrintRun, JsValue> {
        let format = match format {
            "pdf" => Format::Pdf,
            "zpl" => Format::Zpl,
            other => return Err(js_error(format!("unknown file type {other:?}"))),
        };
        Ok(Self(Run::new(format, licence(key).ok().as_ref())))
    }

    pub fn add(&mut self, doc_json: &str, copies: u32) -> Result<(), JsValue> {
        let document = parse_document(doc_json)?;
        self.0
            .add(&document, copies)
            .map_err(|error| js_error(error.to_string()))
    }

    pub fn labels(&self) -> u32 {
        self.0.labels()
    }

    pub fn finish(&self) -> Vec<u8> {
        self.0.finish()
    }
}
