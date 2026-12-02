//! `batchmark-svg` — write a label document's SVG export. The main CLI is owned by the
//! orchestrator; judges and design previews use this small binary instead.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use batchmark_contracts::label::Document;
use batchmark_contracts::render::RenderOptions;
use batchmark_contracts::units::Dpi;
use batchmark_contracts::{Error, Result};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let doc = flag(&args, "--doc")?;
    let out = flag(&args, "--out")?;
    let dpi: u16 = match optional(&args, "--dpi") {
        Some(value) => value
            .parse()
            .map_err(|_| Error::InvalidInput(format!("bad --dpi {value:?}")))?,
        None => 203,
    };
    let bytes = fs::read(doc).map_err(|error| Error::Io(error.to_string()))?;
    let document: Document =
        serde_json::from_slice(&bytes).map_err(|error| Error::InvalidInput(error.to_string()))?;
    let svg = batchmark_labeldoc::export_svg(
        &document,
        &RenderOptions {
            dpi: Dpi(dpi),
            ..RenderOptions::default()
        },
    )?;
    if let Some(parent) = Path::new(out).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|error| Error::Io(error.to_string()))?;
        }
    }
    fs::write(out, svg).map_err(|error| Error::Io(error.to_string()))?;
    println!("{out}");
    Ok(())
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
