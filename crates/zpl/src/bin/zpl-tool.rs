//! Development helper for the ZPL interpreter: print the generated compatibility table or the
//! diagnostics a set of jobs produce. The judge uses `diagnostics` for its unsupported-command
//! histogram; the table is what `crates/zpl/COMPATIBILITY.md` is generated from.

use std::fs;
use std::process::ExitCode;

use batchmark_contracts::printer::InterpretOptions;
use batchmark_contracts::Diagnostic;
use batchmark_zpl::{compat, interpret};
use serde_json::json;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("compat") => {
            print!("{}", compat::markdown());
            ExitCode::SUCCESS
        }
        Some("diagnostics") => match diagnostics(&args[1..]) {
            Ok(report) => {
                println!("{report}");
                ExitCode::SUCCESS
            }
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: zpl-tool <compat|diagnostics> [file ...]");
            ExitCode::FAILURE
        }
    }
}

fn diagnostics(paths: &[String]) -> Result<String, String> {
    let mut files = Vec::with_capacity(paths.len());
    for path in paths {
        let source = fs::read(path).map_err(|error| format!("{path}: {error}"))?;
        let job = interpret(&source, &InterpretOptions::default())
            .map_err(|error| format!("{path}: {error}"))?;
        files.push(json!({
            "path": path,
            "diagnostics": job.diagnostics.iter().map(diagnostic_json).collect::<Vec<_>>(),
        }));
    }
    serde_json::to_string(&json!({ "files": files })).map_err(|error| error.to_string())
}

fn diagnostic_json(diagnostic: &Diagnostic) -> serde_json::Value {
    json!({
        "severity": format!("{:?}", diagnostic.severity),
        "code": diagnostic.code,
        "message": diagnostic.message,
    })
}
