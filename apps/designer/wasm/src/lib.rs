//! WASM surface for the Batchmark M1 label designer.
//!
//! The browser owns the form state and builds a `LabelDoc` as JSON; this crate is a thin,
//! stateless adapter over `labeldoc`, `symbology`, `gs1` and `zpl`. No filesystem, no network.
//! Every fallible entry point returns `Err(JsValue)` (or a JSON error object for `gs1_check`),
//! so the page can show an error state instead of dying on a panic.

use batchmark_contracts::label::Document;
use batchmark_contracts::printer::{Dialect, EmitOptions};
use batchmark_contracts::render::{LayoutOptions, RenderOptions};
use batchmark_contracts::symbology::{EncodeOptions, EncodeRequest, Symbology};
use batchmark_contracts::units::Dpi;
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

/// Emit the label as a ZPL II command stream at the document's DPI.
#[wasm_bindgen]
pub fn emit_zpl(doc_json: &str) -> Result<String, JsValue> {
    let document = parse_document(doc_json)?;
    let options = EmitOptions {
        dialect: Dialect::Zpl,
        dpi: document.label.dpi,
        copies: document.label.copies.max(1),
        darkness: None,
        speed: None,
    };
    let stream = batchmark_zpl::emit(&document, &options)
        .map_err(|error| js_error(error.to_string()))?;
    Ok(String::from_utf8_lossy(&stream.bytes).into_owned())
}

/// Parse, validate and canonicalise a GS1 element string. Always returns JSON:
/// `{ ok, canonical, elements, issues, digital_link, fnc1 }`.
#[wasm_bindgen]
pub fn gs1_check(text: &str) -> String {
    match batchmark_gs1::parse(text) {
        Ok(message) => {
            let report = batchmark_gs1::validate(&message);
            let canonical = batchmark_gs1::to_element_string(&message).unwrap_or_default();
            let link = batchmark_gs1::digital_link(&message, "https://id.gs1.org")
                .ok()
                .map(|link| {
                    json!({
                        "domain": link.domain,
                        "path": link.path,
                        "query": link.query,
                    })
                });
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
                "canonical": canonical,
                "elements": elements,
                "issues": report.issues,
                "digital_link": link,
                "fnc1": message.fnc1,
            })
            .to_string()
        }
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
            "digital_link": null,
            "fnc1": false,
        })
        .to_string(),
    }
}

/// Encoded geometry for a payload, used by the designer to size a symbol to the stock.
/// `symbology` is a contract name: `code128`, `gs1-128`, `qr`, `data-matrix`.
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

/// Contract revision and package version, shown in the page footer.
#[wasm_bindgen]
pub fn engine_version() -> String {
    format!(
        "v{} · contract schema {}",
        env!("CARGO_PKG_VERSION"),
        batchmark_contracts::SCHEMA_VERSION
    )
}
