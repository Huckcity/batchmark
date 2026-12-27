//! Reads the rows out of an Excel or LibreOffice workbook.
//!
//! The reader keeps what the label checks need and a plain CSV loses: which row a value came from,
//! whether a cell held a date, and whether Excel left an error in it.

use std::io::Cursor;

use calamine::{open_workbook_auto_from_rs, Data, Reader};
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// Rows past this point are not read; the caller is told through [`Sheet::truncated`].
pub const MAX_ROWS: usize = 20_000;

#[derive(Debug, thiserror::Error)]
pub enum SheetError {
    #[error("This file could not be read as a spreadsheet. If it has a password, save a copy without one.")]
    Unreadable,
    #[error("This spreadsheet has no rows in it.")]
    Empty,
}

/// What a cell held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Text,
    Number,
    Date,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cell {
    pub kind: Kind,
    /// Dates are `YYYY-MM-DD`; whole numbers have no decimal point.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    /// The row number the spreadsheet shows, counting from 1.
    pub number: usize,
    pub cells: Vec<Cell>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sheet {
    pub name: String,
    pub rows: Vec<Row>,
    pub truncated: bool,
}

/// Every sheet that has something in it, in workbook order.
pub fn read(bytes: &[u8]) -> Result<Vec<Sheet>, SheetError> {
    let mut book =
        open_workbook_auto_from_rs(Cursor::new(bytes)).map_err(|_| SheetError::Unreadable)?;
    let mut sheets = Vec::new();
    for name in book.sheet_names() {
        // A chart sheet has no cells to read, so a failure here only skips that sheet.
        let Ok(range) = book.worksheet_range(&name) else {
            continue;
        };
        let (first_row, first_column) = range.start().unwrap_or((0, 0));
        let mut rows = Vec::new();
        let mut truncated = false;
        for (index, cells) in range.rows().enumerate() {
            if cells
                .iter()
                .all(|cell| cell_text(cell).text.trim().is_empty())
            {
                continue;
            }
            if rows.len() == MAX_ROWS {
                truncated = true;
                break;
            }
            let blank = Cell {
                kind: Kind::Text,
                text: String::new(),
            };
            let mut out = vec![blank; first_column as usize];
            out.extend(cells.iter().map(cell_text));
            rows.push(Row {
                number: first_row as usize + index + 1,
                cells: out,
            });
        }
        if !rows.is_empty() {
            sheets.push(Sheet {
                name,
                rows,
                truncated,
            });
        }
    }
    if sheets.is_empty() {
        return Err(SheetError::Empty);
    }
    Ok(sheets)
}

fn number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

fn cell_text(cell: &Data) -> Cell {
    let (kind, text) = match cell {
        Data::Empty => (Kind::Text, String::new()),
        Data::String(text) => (Kind::Text, text.clone()),
        Data::Float(value) => (Kind::Number, number(*value)),
        Data::Int(value) => (Kind::Number, value.to_string()),
        Data::Bool(value) => (Kind::Text, value.to_string().to_uppercase()),
        Data::DateTime(value) if value.is_datetime() => {
            let (year, month, day, ..) = value.to_ymd_hms_milli();
            (Kind::Date, format!("{year:04}-{month:02}-{day:02}"))
        }
        Data::DateTime(value) => (Kind::Number, number(value.as_f64())),
        Data::DateTimeIso(text) => (Kind::Date, text.chars().take(10).collect()),
        Data::DurationIso(text) => (Kind::Text, text.clone()),
        Data::Error(error) => (Kind::Error, error.to_string()),
    };
    Cell { kind, text }
}

/// Browser entry point: the sheets as JSON, or a sentence saying what is wrong with the file.
#[wasm_bindgen]
pub fn read_workbook(bytes: &[u8]) -> Result<String, JsValue> {
    let sheets = read(bytes).map_err(|error| JsValue::from_str(&error.to_string()))?;
    serde_json::to_string(&sheets).map_err(|error| JsValue::from_str(&error.to_string()))
}
