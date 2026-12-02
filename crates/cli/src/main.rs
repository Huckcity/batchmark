//! Batchmark CLI: the walking skeleton's single entry point.

use std::fs;
use std::path::Path;

use batchmark_contracts::label::{Color, Document};
use batchmark_contracts::printer::{EmitOptions, InterpretOptions};
use batchmark_contracts::render::{LayoutOptions, PixelFormat, RenderOptions};
use batchmark_contracts::symbology::Symbology;
use batchmark_contracts::trace::Batch;
use batchmark_contracts::units::{Dpi, Microns};
use batchmark_contracts::{Error, Gs1Engine, Result, TraceEngine, Verifier};
use serde::de::DeserializeOwned;
use serde_json::json;

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str).unwrap_or("") {
        "render" => cmd_render(&args),
        "layout" => cmd_layout(&args),
        "encode" => cmd_encode(&args),
        "zpl-emit" => cmd_zpl_emit(&args),
        "zpl-render" => cmd_zpl_render(&args),
        "gs1-check" => cmd_gs1_check(&args),
        "trace" => cmd_trace(&args),
        "verify" => cmd_verify(&args),
        "" | "version" => {
            println!(
                "{}",
                json!({
                    "name": "batchmark",
                    "version": env!("CARGO_PKG_VERSION"),
                    "schema": batchmark_contracts::SCHEMA_VERSION
                })
            );
            Ok(())
        }
        other => Err(Error::InvalidInput(format!("unknown command {other:?}"))),
    }
}

fn flag<'a>(args: &'a [String], name: &str) -> Result<&'a str> {
    args.iter()
        .position(|argument| argument == name)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
        .ok_or_else(|| Error::InvalidInput(format!("missing {name}")))
}

fn optional<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|argument| argument == name)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
}

fn read_json<T: DeserializeOwned>(path: &str) -> Result<T> {
    let bytes = fs::read(path).map_err(io_error)?;
    serde_json::from_slice(&bytes).map_err(|error| Error::InvalidInput(error.to_string()))
}

fn write(path: &str, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(io_error)?;
        }
    }
    fs::write(path, bytes).map_err(io_error)
}

fn io_error(error: std::io::Error) -> Error {
    Error::Io(error.to_string())
}

fn parse_dpi(args: &[String], default: u16) -> Result<u16> {
    match optional(args, "--dpi") {
        Some(value) => value
            .parse()
            .map_err(|_| Error::InvalidInput(format!("bad --dpi {value:?}"))),
        None => Ok(default),
    }
}

fn render_options(dpi: Dpi) -> RenderOptions {
    RenderOptions {
        dpi,
        format: PixelFormat::Gray8,
        monochrome: true,
        background: Color::WHITE,
        max_labels: None,
    }
}

fn cmd_render(args: &[String]) -> Result<()> {
    let document: Document = read_json(flag(args, "--doc")?)?;
    let out = flag(args, "--out")?;
    let dpi = Dpi(parse_dpi(args, document.label.dpi.0)?);
    let raster = batchmark_labeldoc::render_one(&document, &render_options(dpi))?;
    let png = batchmark_labeldoc::pngio::encode(&raster)?;
    write(out, &png)?;
    println!(
        "{}",
        json!({ "ok": true, "out": out, "width": raster.width, "height": raster.height, "dpi": dpi.0 })
    );
    Ok(())
}

fn parse_symbology(value: &str) -> Result<Symbology> {
    match value {
        "code128" => Ok(Symbology::Code128),
        "gs1-128" => Ok(Symbology::Gs1_128),
        "ean13" | "ean-13" => Ok(Symbology::Ean13),
        "code39" => Ok(Symbology::Code39),
        other => Err(Error::InvalidInput(format!("unknown symbology {other}"))),
    }
}

fn cmd_encode(args: &[String]) -> Result<()> {
    let symbology = parse_symbology(flag(args, "--symbology")?)?;
    let data = flag(args, "--data")?;
    let out = flag(args, "--out")?;
    let dpi = Dpi(parse_dpi(args, 203)?);
    let module_px: i64 = optional(args, "--module-px")
        .map(|value| value.parse().unwrap_or(2))
        .unwrap_or(2);
    let height_px: i64 = optional(args, "--height-px")
        .map(|value| value.parse().unwrap_or(100))
        .unwrap_or(100);
    let module = Microns((module_px * 25_400 + dpi.0 as i64 - 1) / dpi.0 as i64);
    let height = Microns((height_px * 25_400 + dpi.0 as i64 - 1) / dpi.0 as i64);
    let document =
        batchmark_labeldoc::single_barcode_document(symbology, data, module, height, dpi);
    let raster = batchmark_labeldoc::render_one(&document, &render_options(dpi))?;
    write(out, &batchmark_labeldoc::pngio::encode(&raster)?)?;
    println!(
        "{}",
        json!({ "ok": true, "out": out, "width": raster.width, "height": raster.height, "symbology": symbology.name() })
    );
    Ok(())
}

fn cmd_layout(args: &[String]) -> Result<()> {
    let document: Document = read_json(flag(args, "--doc")?)?;
    let dpi = Dpi(parse_dpi(args, document.label.dpi.0)?);
    let laid_out = batchmark_labeldoc::layout(
        &document,
        &LayoutOptions {
            dpi,
            data_row: None,
        },
    )?;
    let value =
        serde_json::to_value(&laid_out).map_err(|error| Error::Internal(error.to_string()))?;
    match optional(args, "--out") {
        Some(path) => {
            let bytes = serde_json::to_vec_pretty(&value)
                .map_err(|error| Error::Internal(error.to_string()))?;
            write(path, &bytes)?;
            println!("{}", json!({ "ok": true, "out": path }));
        }
        None => println!("{}", value),
    }
    Ok(())
}

fn cmd_zpl_emit(args: &[String]) -> Result<()> {
    let document: Document = read_json(flag(args, "--doc")?)?;
    let out = flag(args, "--out")?;
    let dpi = Dpi(parse_dpi(args, document.label.dpi.0)?);
    let stream = batchmark_zpl::emit(
        &document,
        &EmitOptions {
            dpi,
            ..EmitOptions::default()
        },
    )?;
    write(out, &stream.bytes)?;
    println!(
        "{}",
        json!({ "ok": true, "out": out, "bytes": stream.bytes.len(), "dpi": dpi.0 })
    );
    Ok(())
}

fn cmd_zpl_render(args: &[String]) -> Result<()> {
    let source = fs::read(flag(args, "--zpl")?).map_err(io_error)?;
    let out = flag(args, "--out")?;
    let dpi = Dpi(parse_dpi(args, 203)?);
    let width_inches = optional(args, "--width-in")
        .map(|value| value.parse::<f64>().unwrap_or(4.0))
        .unwrap_or(4.0);
    let height_inches = optional(args, "--height-in")
        .map(|value| value.parse::<f64>().unwrap_or(6.0))
        .unwrap_or(6.0);
    let job = batchmark_zpl::interpret(
        &source,
        &InterpretOptions {
            dpi,
            width: Microns::inches_milli((width_inches * 1000.0) as i64),
            height: Microns::inches_milli((height_inches * 1000.0) as i64),
            max_labels: 64,
        },
    )?;
    let first = job
        .labels
        .first()
        .ok_or_else(|| Error::Internal("no labels interpreted".into()))?;
    write(out, &batchmark_labeldoc::pngio::encode(first)?)?;
    println!(
        "{}",
        json!({
            "ok": true,
            "out": out,
            "labels": job.labels.len(),
            "diagnostics": job.diagnostics.len(),
            "width": first.width,
            "height": first.height
        })
    );
    Ok(())
}

fn cmd_gs1_check(args: &[String]) -> Result<()> {
    let data = flag(args, "--data")?;
    let engine = batchmark_gs1::Engine;
    match engine.parse(data) {
        Ok(message) => {
            let report = engine.validate(&message);
            let canonical = engine.to_element_string(&message).unwrap_or_default();
            let link = engine.digital_link(&message, "https://id.gs1.org").ok();
            println!(
                "{}",
                json!({
                    "ok": report.ok(),
                    "canonical": canonical,
                    "elements": message.elements.len(),
                    "issues": report.issues,
                    "digital_link": link
                })
            );
        }
        Err(error) => {
            println!(
                "{}",
                json!({
                    "ok": false,
                    "canonical": "",
                    "elements": 0,
                    "issues": [{ "severity": "Error", "code": "gs1.parse", "message": error.to_string(), "ai": null }],
                    "digital_link": null
                })
            );
        }
    }
    Ok(())
}

fn cmd_trace(args: &[String]) -> Result<()> {
    let batch: Batch = read_json(flag(args, "--batch")?)?;
    let out = flag(args, "--out")?;
    let count: u32 = optional(args, "--count")
        .map(|value| value.parse().unwrap_or(batch.quantity))
        .unwrap_or(batch.quantity);
    let engine = batchmark_trace::Engine;
    let serials = engine.allocate(&batch, count)?;
    let event = batchmark_trace::object_event(&batch, &serials);
    let document = engine.epcis(
        &[event],
        &batchmark_contracts::trace::TraceOptions::default(),
    )?;
    let value = batchmark_trace::epcis_json(&document);
    let bytes =
        serde_json::to_vec_pretty(&value).map_err(|error| Error::Internal(error.to_string()))?;
    write(out, &bytes)?;
    println!(
        "{}",
        json!({ "ok": true, "out": out, "serials": serials.len(), "events": document.events.len() })
    );
    Ok(())
}

fn cmd_verify(args: &[String]) -> Result<()> {
    let bytes = fs::read(flag(args, "--png")?).map_err(io_error)?;
    let raster = batchmark_labeldoc::pngio::decode(&bytes)?;
    let symbology = parse_symbology(optional(args, "--symbology").unwrap_or("code128"))?;
    let report = batchmark_verify::Engine.verify(&raster, symbology)?;
    println!(
        "{}",
        serde_json::to_string(&report).map_err(|error| Error::Internal(error.to_string()))?
    );
    Ok(())
}
