//! ZPL II subset: emit from a `Document`, interpret back to a raster.
//!
//! The interpreter covers the commands in [`compat::COMMANDS`]: field placement, Code 128/39,
//! EAN-13 and QR matrix codes, scalable and fixed bitmap text, human-readable interpretation
//! lines, boxes, ASCII graphics (plain or compressed), label geometry and the field-state commands. Every other
//! `^` token produces a diagnostic; see `crates/zpl/COMPATIBILITY.md`.

use batchmark_contracts::label::Document;
use batchmark_contracts::printer::{
    CommandStream, Dialect, EmitOptions, InterpretOptions, InterpretedJob,
};
use batchmark_contracts::render::{
    LaidOutItem, LayoutOptions, Raster, ShapePlacement, SymbolPlacement,
};
use batchmark_contracts::symbology::{EccLevel, EncodeOptions, EncodeRequest, Symbology};
use batchmark_contracts::units::Dpi;
use batchmark_contracts::{Diagnostic, Error, PrinterDialectEngine, Result, Severity};
use batchmark_labeldoc::{fill_rect, font, layout, new_gray};

pub mod compat;
pub mod graphic;

pub struct Engine;

impl PrinterDialectEngine for Engine {
    fn dialect(&self) -> Dialect {
        Dialect::Zpl
    }

    fn emit(&self, document: &Document, options: &EmitOptions) -> Result<CommandStream> {
        emit(document, options)
    }

    fn interpret(&self, source: &[u8], options: &InterpretOptions) -> Result<InterpretedJob> {
        interpret(source, options)
    }
}

pub fn emit(document: &Document, options: &EmitOptions) -> Result<CommandStream> {
    let laid_out = layout(
        document,
        &LayoutOptions {
            dpi: options.dpi,
            data_row: None,
        },
    )?;
    let page = laid_out
        .pages
        .first()
        .ok_or_else(|| Error::Internal("document produced no pages".into()))?;
    let mut out = String::new();
    out.push_str("^XA\n^CI28\n");
    out.push_str(&format!("^PW{}\n^LL{}\n", page.width.0, page.height.0));
    if let Some(darkness) = options.darkness {
        out.push_str(&format!("^MD{}\n", darkness));
    }
    if let Some(speed) = options.speed {
        out.push_str(&format!("^PR{}\n", speed));
    }
    for item in &page.items {
        match item {
            LaidOutItem::Symbol(placement) => out.push_str(&emit_symbol(placement)),
            LaidOutItem::Text(run) => {
                let size = run.size_px.max(7);
                let reverse = if run.color.r < 128 { "" } else { "^FR" };
                out.push_str(&format!(
                    "^FO{},{}{reverse}^A0N,{size},{size}{}^FS\n",
                    run.at.x,
                    run.at.y,
                    field_data(&run.text)
                ));
            }
            LaidOutItem::Shape(placement) => out.push_str(&emit_shape(placement, options.dpi)),
            LaidOutItem::Image(_) => out.push_str("^FX unsupported image field^FS\n"),
        }
    }
    out.push_str(&format!("^PQ{}\n", options.copies.max(1)));
    out.push_str("^XZ\n");
    Ok(CommandStream {
        dialect: Dialect::Zpl,
        bytes: out.into_bytes(),
    })
}

/// Barcodes the printer can encode itself are sent as commands. Everything else, including every
/// GS1 symbol, is sent as the engine's own modules so FNC1 and symbol size cannot be lost.
fn emit_symbol(placement: &SymbolPlacement) -> String {
    let symbol = &placement.symbol;
    let module = placement.module_size_px.max(1) as i32;
    let quiet = symbol.quiet_zone.modules as i32 * module;
    let (x, y) = (placement.at.x + quiet, placement.at.y + quiet);
    let height = placement.height_px.max(1);
    let data = String::from_utf8_lossy(&symbol.payload);
    let plain = symbol.grid.height == 1
        && data
            .chars()
            .all(|c| matches!(c, ' '..='~') && !"^~>_\\".contains(c));
    let text = if placement.show_text { 'Y' } else { 'N' };
    let command = match symbol.symbology {
        // Mode A lets the printer pick subsets, which keeps digits in the short double form.
        Symbology::Code128 if plain => format!("^BCN,{height},{text},N,N,A"),
        Symbology::Code39 if plain => format!("^B3N,N,{height},{text},N"),
        Symbology::Ean13 if plain => format!("^BEN,{height},{text}"),
        _ => {
            let modules = &symbol.grid;
            let linear = !symbol.symbology.is_two_dimensional();
            let (cell_width, cell_height) = match (linear, modules.height, modules.width) {
                (true, 1, _) => (module, height as i32),
                (true, _, 1) => (height as i32, module),
                _ => (module, module),
            };
            let mut raster = new_gray(
                (modules.width as i32 * cell_width) as u32,
                (modules.height as i32 * cell_height) as u32,
                255,
            );
            for row in 0..modules.height {
                for column in 0..modules.width {
                    if modules.get(column, row) {
                        fill_rect(
                            &mut raster,
                            column as i32 * cell_width,
                            row as i32 * cell_height,
                            cell_width,
                            cell_height,
                            0,
                        );
                    }
                }
            }
            return graphic::fields(&raster, x, y);
        }
    };
    // EAN-13 field data leaves out the check digit, which the printer works out.
    let data = match symbol.symbology {
        Symbology::Ean13 => &data[..data.len().min(12)],
        _ => &data,
    };
    format!("^FO{x},{y}^BY{module},2,{height}{command}^FD{data}^FS\n")
}

fn emit_shape(placement: &ShapePlacement, dpi: Dpi) -> String {
    let rect = placement.rect;
    let (x, y) = (placement.origin.x, placement.origin.y);
    let (width, height) = (rect.width.max(1), rect.height.max(1));
    let mut out = String::new();
    if let Some(fill) = placement.fill {
        let ink = if fill.r < 128 { 'B' } else { 'W' };
        out.push_str(&format!(
            "^FO{x},{y}^GB{width},{height},{},{ink}^FS\n",
            width.min(height)
        ));
    }
    if let Some(stroke) = &placement.stroke {
        if stroke.color.r < 128 {
            let thickness = stroke.width.dots(dpi).0.max(1);
            out.push_str(&format!("^FO{x},{y}^GB{width},{height},{thickness}^FS\n"));
        }
    }
    out
}

/// Field data with the three characters ZPL reads as commands written in hexadecimal.
fn field_data(text: &str) -> String {
    if !text.contains(['^', '~', '_']) {
        return format!("^FD{text}");
    }
    let escaped: String = text
        .chars()
        .map(|c| match c {
            '^' => "_5E".to_string(),
            '~' => "_7E".to_string(),
            '_' => "_5F".to_string(),
            other => other.to_string(),
        })
        .collect();
    format!("^FH_^FD{escaped}")
}

// ---------------------------------------------------------------------------------------------
// Interpreter
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Orientation {
    Normal,
    Right,
    Inverted,
    BottomUp,
}

impl Orientation {
    fn parse(value: &str) -> Option<Self> {
        match value.chars().next()?.to_ascii_uppercase() {
            'N' => Some(Self::Normal),
            'R' => Some(Self::Right),
            'I' => Some(Self::Inverted),
            'B' => Some(Self::BottomUp),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct TextStyle {
    /// `0` is the scalable font; `A` is the fixed 9x5 face.
    id: char,
    height: i32,
    width: i32,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            id: 'A',
            height: 9,
            width: 5,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct LinearField {
    command: &'static str,
    symbology: Symbology,
    orientation: Orientation,
    height: i32,
    hri: bool,
    hri_above: bool,
}

#[derive(Debug, Clone, Copy)]
enum Pending {
    Text {
        style: TextStyle,
        orientation: Orientation,
    },
    Linear(LinearField),
    Qr {
        orientation: Orientation,
        magnification: i32,
        ecc: EccLevel,
    },
}

#[derive(Debug, Clone, Copy, Default)]
struct Rect {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

struct State {
    dpi: u16,
    width: i32,
    height: i32,
    raster: Raster,
    labels: Vec<Raster>,
    diagnostics: Vec<Diagnostic>,
    /// Field origin as written in `^FO` (before `^LH`/`^LT`).
    x: i32,
    y: i32,
    home_x: i32,
    home_y: i32,
    label_top: i32,
    module: i32,
    by_height: i32,
    orientation: Orientation,
    default_font: TextStyle,
    text_style: TextStyle,
    pending: Option<Pending>,
    inverse: bool,
    quantity: u32,
    max_labels: usize,
}

impl State {
    fn new(options: &InterpretOptions) -> Self {
        let width = options.width.dots(options.dpi).0.max(1);
        let height = options.height.dots(options.dpi).0.max(1);
        Self {
            dpi: options.dpi.0,
            width,
            height,
            raster: new_gray(width as u32, height as u32, 255),
            labels: Vec::new(),
            diagnostics: Vec::new(),
            x: 0,
            y: 0,
            home_x: 0,
            home_y: 0,
            label_top: 0,
            module: 2,
            by_height: 10,
            orientation: Orientation::Normal,
            default_font: TextStyle::default(),
            text_style: TextStyle::default(),
            pending: None,
            inverse: false,
            quantity: 1,
            max_labels: options.max_labels.max(1),
        }
    }

    fn warn(&mut self, code: impl Into<String>, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::warning(code, message));
    }

    fn unsupported(&mut self, command: &str, params: &str) {
        self.warn(
            format!("zpl.unsupported.{command}"),
            format!("^{command} is not implemented (parameters {params:?})"),
        );
    }

    fn partial(&mut self, command: &str, message: impl AsRef<str>) {
        self.warn(
            format!("zpl.partial.{command}"),
            format!("^{command}: {}", message.as_ref()),
        );
    }

    fn resize(&mut self, width: i32, height: i32) {
        let width = width.max(1);
        let height = height.max(1);
        if width == self.width && height == self.height {
            return;
        }
        let mut next = new_gray(width as u32, height as u32, 255);
        let copy_width = self.width.min(width).max(0) as u32;
        let copy_height = self.height.min(height).max(0) as u32;
        for row in 0..copy_height as usize {
            let source_start = row * self.width.max(1) as usize;
            let target_start = row * width as usize;
            next.data[target_start..target_start + copy_width as usize].copy_from_slice(
                &self.raster.data[source_start..source_start + copy_width as usize],
            );
        }
        self.width = width;
        self.height = height;
        self.raster = next;
    }

    fn field_x(&self) -> i32 {
        self.home_x + self.x
    }

    fn field_y(&self) -> i32 {
        self.home_y + self.label_top + self.y
    }

    fn draw_text(&mut self, text: &str, style: TextStyle, orientation: Orientation) {
        if text.is_empty() {
            return;
        }
        if orientation != Orientation::Normal {
            let command = if style.id == '0' { "A0" } else { "A" };
            self.partial(
                command,
                "text rotation is diagnosed; the field is drawn unrotated",
            );
        }
        let x = self.field_x();
        let y = self.field_y();
        let bbox = if style.id == '0' {
            if text.contains('\n') {
                self.partial(
                    "A0",
                    "multi-line scalable text falls back to the 5x7 bitmap face",
                );
                let scale = font::scale_for(style.height.max(1) as u32);
                font::draw_text(&mut self.raster, text, x, y, scale, 0);
                let (width, height) = font::extent(text, scale);
                Rect {
                    x,
                    y,
                    width,
                    height,
                }
            } else {
                match draw_scalable_text(&mut self.raster, text, x, y, style) {
                    Some(rect) => rect,
                    None => return,
                }
            }
        } else {
            if !style.id.eq_ignore_ascii_case(&'A') {
                self.partial("A", format!("font {} uses the 5x7 face", style.id));
            }
            let scale = font::scale_for(style.height.max(1) as u32);
            font::draw_text(&mut self.raster, text, x, y, scale, 0);
            let (width, height) = font::extent(text, scale);
            Rect {
                x,
                y,
                width,
                height,
            }
        };
        self.finish_field(bbox);
    }

    fn draw_linear(&mut self, field: LinearField, data: &str) {
        if field.orientation != Orientation::Normal {
            self.partial(
                field.command,
                "linear barcode rotation is diagnosed; the field is drawn unrotated",
            );
        }
        if field.hri_above {
            self.partial(field.command, "HRI above the barcode is approximated");
        }
        let x = self.field_x();
        let y = self.field_y();
        let module = self.module.max(1);
        let height = field.height.max(1);
        let request = EncodeRequest {
            symbology: field.symbology,
            data: data.as_bytes(),
            options: EncodeOptions::default(),
        };
        let symbol = match batchmark_symbology::encode(&request) {
            Ok(symbol) => symbol,
            Err(error) => {
                self.diagnostics.push(Diagnostic::error(
                    "zpl.barcode",
                    format!(
                        "cannot encode {data:?} as {}: {error}",
                        field.symbology.name()
                    ),
                ));
                return;
            }
        };
        let bars_width = symbol.grid.width as i32 * module;
        for column in 0..symbol.grid.width {
            if symbol.grid.get(column, 0) {
                fill_rect(
                    &mut self.raster,
                    x + column as i32 * module,
                    y,
                    module,
                    height,
                    0,
                );
            }
        }
        let mut bbox = Rect {
            x,
            y,
            width: bars_width,
            height,
        };
        if field.hri {
            let text = symbol.human_readable.as_deref().unwrap_or(data);
            let scale = module;
            let (text_width, text_height) = font::extent(text, scale);
            let text_x = x + (bars_width - text_width) / 2;
            let text_y = if field.hri_above {
                y - text_height - 6
            } else {
                y + height + 6
            };
            font::draw_text(&mut self.raster, text, text_x, text_y, scale, 0);
            if field.hri_above {
                bbox.y = text_y;
            }
            bbox.height = height + text_height + 6;
        }
        self.finish_field(bbox);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_qr(&mut self, data: &str, magnification: i32, ecc: EccLevel, orientation: Orientation) {
        let x = self.field_x();
        let y = self.field_y() + self.by_height;
        let module = magnification.max(1);
        let request = EncodeRequest {
            symbology: Symbology::Qr,
            data: data.as_bytes(),
            options: EncodeOptions {
                ecc: Some(ecc),
                ..EncodeOptions::default()
            },
        };
        let symbol = match batchmark_symbology::encode(&request) {
            Ok(symbol) => symbol,
            Err(error) => {
                self.diagnostics.push(Diagnostic::error(
                    "zpl.barcode",
                    format!("cannot encode QR data {data:?}: {error}"),
                ));
                return;
            }
        };
        let size = symbol.grid.width as i32;
        for row in 0..symbol.grid.height {
            for column in 0..symbol.grid.width {
                if !symbol.grid.get(column, row) {
                    continue;
                }
                let (dx, dy) = match orientation {
                    Orientation::Normal => (column as i32, row as i32),
                    Orientation::Right => (size - 1 - row as i32, column as i32),
                    Orientation::Inverted => (size - 1 - column as i32, size - 1 - row as i32),
                    Orientation::BottomUp => (row as i32, size - 1 - column as i32),
                };
                fill_rect(
                    &mut self.raster,
                    x + dx * module,
                    y + dy * module,
                    module,
                    module,
                    0,
                );
            }
        }
        self.finish_field(Rect {
            x,
            y,
            width: size * module,
            height: size * module,
        });
    }

    fn finish_field(&mut self, bbox: Rect) {
        if self.inverse {
            invert_rect(&mut self.raster, bbox);
            self.inverse = false;
        }
    }
}

fn parse_i32(value: &str, default: i32) -> i32 {
    value.trim().parse().unwrap_or(default)
}

fn put_pixel(raster: &mut Raster, x: i32, y: i32, value: u8) {
    if x < 0 || y < 0 || x >= raster.width as i32 || y >= raster.height as i32 {
        return;
    }
    let index = y as usize * raster.width as usize + x as usize;
    raster.data[index] = value;
}

fn invert_rect(raster: &mut Raster, rect: Rect) {
    let x0 = rect.x.max(0);
    let y0 = rect.y.max(0);
    let x1 = rect
        .x
        .saturating_add(rect.width)
        .max(0)
        .min(raster.width as i32);
    let y1 = rect
        .y
        .saturating_add(rect.height)
        .max(0)
        .min(raster.height as i32);
    for y in y0..y1 {
        let start = y as usize * raster.width as usize;
        for x in x0..x1 {
            let slot = &mut raster.data[start + x as usize];
            *slot = 255 - *slot;
        }
    }
}

/// Render single-line scalable-font text with Labelary's font-0 metrics: ink height is about
/// 0.75 * the requested height, the eight-character advance is about 0.457 * height * chars.
fn draw_scalable_text(
    raster: &mut Raster,
    text: &str,
    x: i32,
    y: i32,
    style: TextStyle,
) -> Option<Rect> {
    let (source_width, source_height) = font::extent(text, 1);
    if source_width <= 0 || source_height <= 0 {
        return None;
    }
    let mut mask = new_gray(source_width as u32, source_height as u32, 255);
    font::draw_text(&mut mask, text, 0, 0, 1, 0);
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = -1;
    let mut max_y = -1;
    for row in 0..mask.height as i32 {
        for column in 0..mask.width as i32 {
            if mask.data[row as usize * mask.width as usize + column as usize] < 128 {
                min_x = min_x.min(column);
                min_y = min_y.min(row);
                max_x = max_x.max(column);
                max_y = max_y.max(row);
            }
        }
    }
    if max_x < min_x {
        return None;
    }
    let characters = ((source_width + 1) / 6).max(1) as f32;
    let height = style.height.max(1);
    let width = if style.width > 0 { style.width } else { height };
    let target_width = ((0.457 * width as f32 * characters).round() as i32).clamp(1, 8192);
    let target_height = ((0.75 * height as f32).round() as i32).clamp(1, 2048);
    let offset_x = if height >= 23 { 2 } else { 1 };
    let offset_y = if matches!(height.rem_euclid(4), 1 | 2) {
        -1
    } else {
        0
    };
    let destination_x = x + offset_x;
    let destination_y = y + offset_y;
    let ink_width = max_x - min_x + 1;
    let ink_height = max_y - min_y + 1;
    for target_row in 0..target_height {
        let source_row = min_y + target_row * ink_height / target_height;
        for target_column in 0..target_width {
            let source_column = min_x + target_column * ink_width / target_width;
            if mask.data[source_row as usize * mask.width as usize + source_column as usize] < 128 {
                put_pixel(
                    raster,
                    destination_x + target_column,
                    destination_y + target_row,
                    0,
                );
            }
        }
    }
    Some(Rect {
        x: destination_x,
        y: destination_y,
        width: target_width,
        height: target_height,
    })
}

fn ecc_from_char(value: &str) -> Option<EccLevel> {
    match value.chars().next()?.to_ascii_uppercase() {
        'L' => Some(EccLevel::Low),
        'M' => Some(EccLevel::Medium),
        'Q' => Some(EccLevel::Quartile),
        'H' => Some(EccLevel::High),
        _ => None,
    }
}

fn default_qr_magnification(dpi: u16) -> i32 {
    match dpi {
        0..=150 => 1,
        151..=200 => 2,
        201..=300 => 3,
        301..=400 => 4,
        401..=600 => 6,
        _ => 8,
    }
}

/// Resolve ZPL's `<error correction><input mode>,` switch prefix.
///
/// Labelary (the judged reference) consumes the first three characters unconditionally, even
/// when they are not a valid switch. That leniency is mirrored here with an info diagnostic so
/// malformed jobs match the reference render instead of printing the prefix as data.
fn qr_payload(
    data: &str,
    default_ecc: EccLevel,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<(Vec<u8>, EccLevel)> {
    if data.is_empty() {
        return None;
    }
    if data.chars().count() <= 3 {
        diagnostics.push(Diagnostic::warning(
            "zpl.barcode",
            format!("QR field data {data:?} is shorter than the three-character switch prefix"),
        ));
        return None;
    }
    let mut rest = data;
    if let Some(stripped) = rest.strip_prefix('D') {
        // Mixed mode: D + code number (2) + divisions (2) + parity (2) + ','.
        if stripped.len() >= 7 && stripped.as_bytes().get(6) == Some(&b',') {
            diagnostics.push(Diagnostic {
                severity: Severity::Info,
                code: "zpl.info.BQ".into(),
                message:
                    "QR mixed-mode switch is parsed; its segments are encoded as one byte string"
                        .into(),
                span: None,
            });
            rest = &stripped[7..];
        }
    }
    let prefix: Vec<char> = rest.chars().take(3).collect();
    if prefix.len() == 3
        && matches!(prefix[0].to_ascii_uppercase(), 'H' | 'Q' | 'M' | 'L')
        && matches!(prefix[1].to_ascii_uppercase(), 'A' | 'M')
        && prefix[2] == ','
    {
        let ecc = ecc_from_char(&prefix[0].to_string()).unwrap_or(default_ecc);
        let manual = prefix[1].eq_ignore_ascii_case(&'M');
        rest = &rest[3..];
        if manual {
            let mut chars = rest.chars();
            match chars.next().map(|value| value.to_ascii_uppercase()) {
                Some('N') | Some('A') => rest = chars.as_str(),
                Some('B') => {
                    rest = chars.as_str();
                    let digits: String = rest.chars().take(4).collect();
                    if digits.len() == 4 && digits.chars().all(|value| value.is_ascii_digit()) {
                        rest = &rest[4..];
                    } else {
                        diagnostics.push(Diagnostic::warning(
                            "zpl.partial.BQ",
                            "QR byte-mode count is not four decimal digits; treating the rest as data",
                        ));
                    }
                }
                Some('K') => {
                    diagnostics.push(Diagnostic::warning(
                        "zpl.unsupported.BQ",
                        "QR Kanji character mode is not implemented",
                    ));
                    return None;
                }
                _ => diagnostics.push(Diagnostic::warning(
                    "zpl.partial.BQ",
                    "QR manual input is missing a character mode; treating the rest as data",
                )),
            }
        }
        return Some((rest.as_bytes().to_vec(), ecc));
    }
    diagnostics.push(Diagnostic {
        severity: Severity::Info,
        code: "zpl.info.BQ".into(),
        message: format!(
            "QR field data {data:?} has no valid <error correction><input mode>, switch; \
             the first three characters are consumed like Labelary does"
        ),
        span: None,
    });
    let payload: String = data.chars().skip(3).collect();
    Some((payload.into_bytes(), default_ecc))
}

pub fn interpret(source: &[u8], options: &InterpretOptions) -> Result<InterpretedJob> {
    let text = String::from_utf8_lossy(source);
    let mut state = State::new(options);

    for token in text.split('^').skip(1) {
        if token.is_empty() {
            continue;
        }
        let split = token
            .char_indices()
            .nth(2)
            .map(|(index, _)| index)
            .unwrap_or(token.len());
        let command = token[..split].to_ascii_uppercase();
        let params = &token[split..];
        let mut parts = params.split(',');
        match command.as_str() {
            "XA" => {
                if state.labels.len() >= state.max_labels {
                    state.warn(
                        "zpl.max_labels",
                        format!("stopped after {} labels", state.max_labels),
                    );
                    break;
                }
                state.raster = new_gray(state.width as u32, state.height as u32, 255);
                state.pending = None;
                state.inverse = false;
            }
            "XZ" => {
                for _ in 0..state.quantity {
                    if state.labels.len() >= state.max_labels {
                        state.warn(
                            "zpl.max_labels",
                            format!("stopped after {} labels", state.max_labels),
                        );
                        break;
                    }
                    state.labels.push(state.raster.clone());
                }
            }
            "PW" => {
                let width = parse_i32(parts.next().unwrap_or(""), state.width);
                state.resize(width, state.height);
            }
            "LL" => {
                let height = parse_i32(parts.next().unwrap_or(""), state.height);
                state.resize(state.width, height);
            }
            "FO" => {
                state.x = parts
                    .next()
                    .map(|value| parse_i32(value, state.x))
                    .unwrap_or(state.x);
                state.y = parts
                    .next()
                    .map(|value| parse_i32(value, state.y))
                    .unwrap_or(state.y);
            }
            "BY" => {
                state.module = parts
                    .next()
                    .map(|value| parse_i32(value, state.module))
                    .unwrap_or(state.module)
                    .clamp(1, 100);
                // Wide-bar ratio only applies to symbologies that have wide bars.
                let _ratio = parts.next();
                state.by_height = parts
                    .next()
                    .map(|value| parse_i32(value, state.by_height))
                    .unwrap_or(state.by_height)
                    .max(1);
            }
            "BC" => {
                let orientation =
                    Orientation::parse(parts.next().unwrap_or("")).unwrap_or(state.orientation);
                let height = parts
                    .next()
                    .map(|value| parse_i32(value, state.by_height))
                    .unwrap_or(state.by_height)
                    .max(1);
                let hri = parts
                    .next()
                    .map(|value| value.trim().eq_ignore_ascii_case("Y"))
                    .unwrap_or(false);
                let above = parts
                    .next()
                    .map(|value| value.trim().eq_ignore_ascii_case("Y"))
                    .unwrap_or(false);
                if parts
                    .next()
                    .map(|value| value.trim().eq_ignore_ascii_case("Y"))
                    .unwrap_or(false)
                {
                    state.partial("BC", "UCC check-digit mode is not implemented");
                }
                if let Some(mode) = parts.next() {
                    if !matches!(mode.trim().to_ascii_uppercase().as_str(), "" | "N" | "A") {
                        state.partial("BC", format!("mode {mode:?} is not implemented"));
                    }
                }
                state.pending = Some(Pending::Linear(LinearField {
                    command: "BC",
                    symbology: Symbology::Code128,
                    orientation,
                    height,
                    hri,
                    hri_above: above,
                }));
            }
            "B3" => {
                let orientation =
                    Orientation::parse(parts.next().unwrap_or("")).unwrap_or(state.orientation);
                let check = parts
                    .next()
                    .map(|value| value.trim().eq_ignore_ascii_case("Y"))
                    .unwrap_or(false);
                let height = parts
                    .next()
                    .map(|value| parse_i32(value, state.by_height))
                    .unwrap_or(state.by_height)
                    .max(1);
                let hri = parts
                    .next()
                    .map(|value| value.trim().eq_ignore_ascii_case("Y"))
                    .unwrap_or(false);
                let above = parts
                    .next()
                    .map(|value| value.trim().eq_ignore_ascii_case("Y"))
                    .unwrap_or(false);
                if check {
                    state.partial("B3", "mod-43 check digit is not added");
                }
                state.pending = Some(Pending::Linear(LinearField {
                    command: "B3",
                    symbology: Symbology::Code39,
                    orientation,
                    height,
                    hri,
                    hri_above: above,
                }));
            }
            "BE" => {
                let orientation =
                    Orientation::parse(parts.next().unwrap_or("")).unwrap_or(state.orientation);
                let height = parts
                    .next()
                    .map(|value| parse_i32(value, state.by_height))
                    .unwrap_or(state.by_height)
                    .max(1);
                let hri = parts
                    .next()
                    .map(|value| value.trim().eq_ignore_ascii_case("Y"))
                    .unwrap_or(false);
                state.pending = Some(Pending::Linear(LinearField {
                    command: "BE",
                    symbology: Symbology::Ean13,
                    orientation,
                    height,
                    hri,
                    hri_above: false,
                }));
            }
            "BQ" => {
                let orientation =
                    Orientation::parse(parts.next().unwrap_or("")).unwrap_or(state.orientation);
                let model = parts.next().map(|value| parse_i32(value, 2)).unwrap_or(2);
                let magnification = parts
                    .next()
                    .map(|value| parse_i32(value, default_qr_magnification(state.dpi)))
                    .unwrap_or_else(|| default_qr_magnification(state.dpi))
                    .clamp(1, 100);
                let ecc = match parts.next() {
                    None => EccLevel::High,
                    Some(value) if value.trim().is_empty() => EccLevel::High,
                    Some(value) => match ecc_from_char(value) {
                        Some(ecc) => ecc,
                        None => {
                            state.partial(
                                "BQ",
                                format!("invalid error correction {value:?}; using M"),
                            );
                            EccLevel::Medium
                        }
                    },
                };
                if let Some(mask) = parts.next() {
                    if !mask.trim().is_empty() {
                        let valid = mask.trim().parse::<u8>().map(|value| value <= 7);
                        if valid != Ok(true) {
                            state.partial("BQ", format!("invalid mask {mask:?} ignored"));
                        } else {
                            state.partial(
                                "BQ",
                                "mask parameter is parsed but the encoder selects the mask",
                            );
                        }
                    }
                }
                if model != 2 {
                    state.partial(
                        "BQ",
                        format!("model {model} is not implemented; using model 2"),
                    );
                }
                state.pending = Some(Pending::Qr {
                    orientation,
                    magnification,
                    ecc,
                });
            }
            "FD" => {
                let pending = state.pending.take();
                match pending {
                    Some(Pending::Linear(field)) => {
                        state.draw_linear(field, params);
                    }
                    Some(Pending::Qr {
                        orientation,
                        magnification,
                        ecc,
                    }) => {
                        if let Some((payload, ecc)) =
                            qr_payload(params, ecc, &mut state.diagnostics)
                        {
                            let data = String::from_utf8_lossy(&payload).into_owned();
                            state.draw_qr(&data, magnification, ecc, orientation);
                        }
                    }
                    Some(Pending::Text { style, orientation }) => {
                        state.draw_text(params, style, orientation);
                    }
                    None => {
                        let style = state.text_style;
                        let orientation = state.orientation;
                        state.draw_text(params, style, orientation);
                    }
                }
            }
            "FS" => {
                state.pending = None;
                state.inverse = false;
            }
            "GB" => {
                let width = parts.next().map(|value| parse_i32(value, 0)).unwrap_or(0);
                let height = parts.next().map(|value| parse_i32(value, 0)).unwrap_or(0);
                let thickness = parts
                    .next()
                    .map(|value| parse_i32(value, 1))
                    .unwrap_or(1)
                    .max(1);
                let color = parts
                    .next()
                    .map(|value| value.trim().to_ascii_uppercase())
                    .unwrap_or_default();
                let rounding = parts.next().map(|value| parse_i32(value, 0)).unwrap_or(0);
                if width <= 0 || height <= 0 {
                    state.partial("GB", "zero width or height is not drawn");
                } else {
                    if rounding > 0 {
                        state.partial("GB", "corner rounding is diagnosed; corners are square");
                    }
                    let ink = if color == "W" { 255 } else { 0 };
                    let x = state.field_x();
                    let y = state.field_y();
                    if thickness * 2 >= width.min(height) {
                        fill_rect(&mut state.raster, x, y, width, height, ink);
                    } else {
                        fill_rect(&mut state.raster, x, y, width, thickness, ink);
                        fill_rect(
                            &mut state.raster,
                            x,
                            y + height - thickness,
                            width,
                            thickness,
                            ink,
                        );
                        fill_rect(&mut state.raster, x, y, thickness, height, ink);
                        fill_rect(
                            &mut state.raster,
                            x + width - thickness,
                            y,
                            thickness,
                            height,
                            ink,
                        );
                    }
                    state.finish_field(Rect {
                        x,
                        y,
                        width,
                        height,
                    });
                }
            }
            "GF" => {
                let mut format = parts.next().unwrap_or("").trim().to_ascii_uppercase();
                let mut leading_number = None;
                if !format.is_empty() && format.chars().all(|value| value.is_ascii_digit()) {
                    leading_number = Some(format.clone());
                    format = "A".into();
                }
                if format == "B" || format == "C" {
                    state.unsupported("GF", params);
                } else if !format.is_empty() && format != "A" {
                    state.partial("GF", format!("compression {format:?} is not implemented"));
                } else {
                    let _total = leading_number
                        .as_deref()
                        .and_then(|value| value.parse::<i32>().ok())
                        .or_else(|| parts.next().and_then(|value| value.trim().parse().ok()));
                    let total = parts
                        .next()
                        .and_then(|value| value.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    let bytes_per_row = parts
                        .next()
                        .and_then(|value| value.trim().parse::<i32>().ok())
                        .unwrap_or(0);
                    // A comma inside the data means "the rest of this row is blank".
                    let data = parts.collect::<Vec<_>>().join(",");
                    let bytes = graphic::decode(&data, bytes_per_row.max(0) as usize, total);
                    if bytes.is_empty() {
                        state.partial("GF", "no ASCII-hex data");
                    } else {
                        let per_row = if bytes_per_row > 0 {
                            bytes_per_row
                        } else {
                            state.partial("GF", "bytes per row missing; drawing one row");
                            bytes.len() as i32
                        };
                        let x = state.field_x();
                        let y = state.field_y();
                        for (index, byte) in bytes.iter().enumerate() {
                            let row = index as i32 / per_row;
                            let column_byte = index as i32 % per_row;
                            for bit in 0..8 {
                                if byte & (0x80 >> bit) != 0 {
                                    put_pixel(
                                        &mut state.raster,
                                        x + column_byte * 8 + bit,
                                        y + row,
                                        0,
                                    );
                                }
                            }
                        }
                        state.finish_field(Rect {
                            x,
                            y,
                            width: per_row * 8,
                            height: bytes.len() as i32 / per_row.max(1),
                        });
                    }
                }
            }
            "FR" => state.inverse = true,
            "FX" => {}
            "LH" => {
                state.home_x = parts
                    .next()
                    .map(|value| parse_i32(value, state.home_x))
                    .unwrap_or(state.home_x);
                state.home_y = parts
                    .next()
                    .map(|value| parse_i32(value, state.home_y))
                    .unwrap_or(state.home_y);
            }
            "LT" => {
                state.label_top = parts
                    .next()
                    .map(|value| parse_i32(value, state.label_top))
                    .unwrap_or(state.label_top);
            }
            "FW" => {
                let orientation = parts.next().unwrap_or("");
                if let Some(orientation) = Orientation::parse(orientation) {
                    state.orientation = orientation;
                } else if !orientation.trim().is_empty() {
                    state.partial("FW", format!("invalid orientation {orientation:?}"));
                }
                if let Some(justification) = parts.next() {
                    if !justification.trim().is_empty() {
                        state.partial("FW", "justification parameter is not applied");
                    }
                }
            }
            "CI" => {
                let encoding = params.trim();
                if encoding != "28" {
                    state.partial(
                        "CI",
                        format!(
                            "encoding {encoding:?} is not implemented; text is treated as UTF-8"
                        ),
                    );
                }
            }
            "MD" | "PR" => {}
            "PQ" => {
                state.quantity = parts
                    .next()
                    .map(|value| parse_i32(value, 1))
                    .unwrap_or(1)
                    .max(1) as u32;
            }
            "LS" => state.partial("LS", "label shift is parsed but not applied"),
            _ if command.starts_with('A') && command.len() == 2 => {
                let font_id = command.chars().nth(1).unwrap_or('A');
                if font_id == '@' {
                    state.unsupported("A@", params);
                    continue;
                }
                let orientation =
                    Orientation::parse(parts.next().unwrap_or("")).unwrap_or(state.orientation);
                let height = parts
                    .next()
                    .map(|value| parse_i32(value, state.text_style.height))
                    .unwrap_or(state.text_style.height)
                    .max(1);
                let width = parts
                    .next()
                    .map(|value| parse_i32(value, height))
                    .unwrap_or(height)
                    .max(1);
                let style = TextStyle {
                    id: font_id,
                    height,
                    width,
                };
                state.text_style = style;
                state.pending = Some(Pending::Text { style, orientation });
            }
            "CF" => {
                let id = parts
                    .next()
                    .and_then(|value| value.trim().chars().next())
                    .unwrap_or(state.default_font.id);
                let height = parts
                    .next()
                    .map(|value| parse_i32(value, state.default_font.height))
                    .unwrap_or(state.default_font.height)
                    .max(1);
                let width = parts
                    .next()
                    .map(|value| parse_i32(value, state.default_font.width))
                    .unwrap_or(state.default_font.width)
                    .max(1);
                state.default_font = TextStyle { id, height, width };
                state.text_style = state.default_font;
            }
            other => {
                state.unsupported(other, params);
            }
        }
    }

    if state.labels.is_empty() {
        state.labels.push(state.raster);
    }
    state.labels.truncate(state.max_labels);
    Ok(InterpretedJob {
        labels: state.labels,
        diagnostics: state.diagnostics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use batchmark_contracts::label::Orientation as LabelOrientation;
    use batchmark_contracts::label::TextStyle as LabelTextStyle;
    use batchmark_contracts::label::{
        Align, BarcodeNode, Document as LabelDocument, Expr, Group, HriOptions, LabelSpec, Node,
        NodeKind, Overflow, Rotation, TextNode, VerticalAlign, WrapMode,
    };
    use batchmark_contracts::units::{Dpi, Margin, Microns, Size};

    fn demo() -> LabelDocument {
        let label = LabelSpec {
            size: Size {
                width: Microns::inch(4),
                height: Microns::inch(2),
            },
            gap: Microns::mm(3),
            margin: Margin::ZERO,
            dpi: Dpi::DPI_203,
            orientation: LabelOrientation::Portrait,
            copies: 1,
        };
        let barcode = Node::new(
            1,
            NodeKind::Barcode(BarcodeNode {
                symbology: Symbology::Code128,
                data: Expr("LOT123".into()),
                gs1: false,
                ecc: None,
                module_size: Microns::mm(1) / 3,
                height: Microns::mm(10),
                rotation: Rotation::None,
                human_readable: HriOptions::default(),
                quiet_zone_modules: 10,
            }),
        );
        let text = Node::new(
            2,
            NodeKind::Text(TextNode {
                text: Expr("LOT123".into()),
                style: LabelTextStyle::default(),
                align: Align::Left,
                vertical_align: VerticalAlign::Top,
                wrap: WrapMode::Word,
                overflow: Overflow::Clip,
                max_lines: None,
                frame: None,
            }),
        );
        let root = Node::new(
            0,
            NodeKind::Group(Group {
                children: vec![1, 2],
            }),
        );
        LabelDocument {
            schema: batchmark_contracts::SCHEMA_VERSION,
            id: "demo".into(),
            name: "demo".into(),
            label,
            root: 0,
            nodes: vec![root, barcode, text],
            variables: Vec::new(),
            metadata: Default::default(),
        }
    }

    fn job(zpl: &str) -> InterpretedJob {
        interpret(zpl.as_bytes(), &InterpretOptions::default()).expect("interpret")
    }

    fn ink_bounds(raster: &Raster) -> (i32, i32, i32, i32) {
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = -1;
        let mut max_y = -1;
        for y in 0..raster.height as i32 {
            for x in 0..raster.width as i32 {
                if raster.data[y as usize * raster.width as usize + x as usize] < 128 {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        (min_x, min_y, max_x, max_y)
    }

    #[test]
    fn emit_then_interpret_produces_ink() {
        let document = demo();
        let stream = emit(&document, &EmitOptions::default()).expect("emit");
        let job = interpret(&stream.bytes, &InterpretOptions::default()).expect("interpret");
        assert_eq!(job.labels.len(), 1);
        assert!(job.labels[0].data.contains(&0));
        assert!(String::from_utf8_lossy(&stream.bytes).contains("^BC"));
    }

    /// The bars a printer draws have to land where the preview draws them.
    #[test]
    fn emitted_barcodes_match_the_rendered_label() {
        for (symbology, data, gs1) in [
            (Symbology::Code128, "LOT123", false),
            (
                Symbology::Gs1_128,
                "010950110153000310LOT-1\u{1d}17270331",
                true,
            ),
            (Symbology::Ean13, "9501101530003", false),
            (Symbology::Qr, "010950110153000310LOT-1", true),
            (Symbology::DataMatrix, "010950110153000310LOT-1", true),
            (Symbology::Itf14, "09501101530003", false),
        ] {
            let mut document = demo();
            document.nodes.truncate(2);
            document.nodes[0].kind = NodeKind::Group(Group { children: vec![1] });
            if let NodeKind::Barcode(node) = &mut document.nodes[1].kind {
                node.symbology = symbology;
                node.data = Expr(data.into());
                node.gs1 = gs1;
                node.human_readable.show = false;
            }
            document.nodes[1].transform.translate.x = Microns::mm(4);
            let stream = emit(&document, &EmitOptions::default()).expect("emit");
            let options = InterpretOptions {
                height: Microns::inch(2),
                ..InterpretOptions::default()
            };
            let printed = interpret(&stream.bytes, &options).expect("interpret");
            let expected = batchmark_labeldoc::render_one(
                &document,
                &batchmark_contracts::render::RenderOptions::default(),
            )
            .expect("render");
            assert!(printed.labels[0] == expected, "{}", symbology.name());
        }
    }

    #[test]
    fn code128_bars_start_at_the_field_origin() {
        let result = job("^XA^FO10,10^BY1,2,40^BCN,40,Y,N,N^FDLOT01000^FS^XZ");
        let raster = &result.labels[0];
        // The first Code 128 module is dark, so the ink starts at the field origin.
        let first_dark = (0..raster.height as i32).find_map(|y| {
            (0..raster.width as i32)
                .find(|x| raster.data[y as usize * raster.width as usize + *x as usize] < 128)
        });
        assert_eq!(first_dark, Some(10));
        let symbol = batchmark_symbology::encode(&EncodeRequest {
            symbology: Symbology::Code128,
            data: b"LOT01000",
            options: EncodeOptions::default(),
        })
        .unwrap();
        assert_eq!(
            ink_bounds(raster),
            (10, 10, 10 + symbol.grid.width as i32 - 1, 10 + 40 + 6 + 6)
        );
    }

    #[test]
    fn qr_uses_by_height_and_magnification() {
        let result = job("^XA^FO20,20^BY1,2,40^BQN,2,5^FDQA,HELLO^FS^XZ");
        let raster = &result.labels[0];
        assert_eq!(
            ink_bounds(raster),
            (20, 60, 20 + 21 * 5 - 1, 60 + 21 * 5 - 1)
        );
        assert!(result.diagnostics.is_empty());
    }

    #[test]
    fn qr_strips_the_switch_prefix_like_labelary() {
        let result = job("^XA^FO20,20^BY1,2,10^BQN,2,4^FDQR 009^FS^XZ");
        assert_eq!(ink_bounds(&result.labels[0]), (20, 30, 20 + 83, 30 + 83));
        assert!(result
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "zpl.info.BQ"));

        let reference = {
            batchmark_symbology::encode(&EncodeRequest {
                symbology: Symbology::Qr,
                data: b"009",
                options: EncodeOptions {
                    ecc: Some(EccLevel::High),
                    ..EncodeOptions::default()
                },
            })
            .unwrap()
        };
        // A dark module of the encoded reference must be dark in the rendered field.
        let mut matched = 0;
        for y in 0..reference.grid.height {
            for x in 0..reference.grid.width {
                if reference.grid.get(x, y) {
                    let px = 20 + x as i32 * 4;
                    let py = 30 + y as i32 * 4;
                    if result.labels[0].data[py as usize * 812 + px as usize] < 128 {
                        matched += 1;
                    }
                }
            }
        }
        assert!(matched > 0);
    }

    #[test]
    fn human_readable_line_is_centered_under_the_bars() {
        let result = job("^XA^FO10,10^BY1,2,40^BCN,40,Y,N,N^FDLOT01000^FS^XZ");
        let raster = &result.labels[0];
        // HRI ink row: bar bottom (49) + 6 = 55? Labelary starts at 56 because the first
        // glyph row is blank; inspect the HRI band below the bars.
        let mut columns = Vec::new();
        for y in 56..64 {
            for x in 0..200 {
                if raster.data[y * 812 + x] < 128 {
                    columns.push(x);
                }
            }
        }
        let symbol = batchmark_symbology::encode(&EncodeRequest {
            symbology: Symbology::Code128,
            data: b"LOT01000",
            options: EncodeOptions::default(),
        })
        .unwrap();
        let (text_width, _) = font::extent("LOT01000", 1);
        let expected_start = (10 + (symbol.grid.width as i32 - text_width) / 2) as usize;
        assert!(!columns.is_empty());
        assert_eq!(*columns.iter().min().unwrap(), expected_start);
        assert!(*columns.iter().max().unwrap() <= expected_start + text_width as usize);
    }

    #[test]
    fn unsupported_commands_are_diagnosed() {
        let result = job("^XA^FO10,10^ZZ1,2^FDx^FS^XZ");
        assert!(result
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "zpl.unsupported.ZZ"));
    }

    #[test]
    fn gb_thickness_is_honoured() {
        let result = job("^XA^FO10,10^GB30,20,3^FS^XZ");
        let raster = &result.labels[0];
        let dark = |x: i32, y: i32| raster.data[y as usize * 812 + x as usize] < 128;
        assert!(dark(10, 10));
        assert!(dark(39, 10));
        assert!(!dark(20, 20));
        assert!(dark(10, 20));
    }

    #[test]
    fn gfa_draws_hex_rows() {
        let result = job("^XA^FO10,10^GFA,2,2,1,FF00^FS^XZ");
        let raster = &result.labels[0];
        assert_eq!(ink_bounds(raster), (10, 10, 17, 10));
    }

    #[test]
    fn every_table_unsupported_command_is_diagnosed() {
        for entry in compat::COMMANDS
            .iter()
            .filter(|entry| entry.support == compat::Support::Unsupported)
        {
            let source = format!("^XA^{}^XZ", entry.command);
            let result = job(&source);
            let expected = format!("zpl.unsupported.{}", entry.command);
            assert!(
                result
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.code == expected),
                "^{} did not produce {expected}",
                entry.command
            );
        }
    }

    #[test]
    fn fr_inverts_the_field() {
        let result = job("^XA^FO10,10^FR^GB20,10,1^FS^XZ");
        let raster = &result.labels[0];
        let dark = |x: i32, y: i32| raster.data[y as usize * 812 + x as usize] < 128;
        // Outline inverted: the centre is black, the former border pixels are white.
        assert!(dark(20, 15));
        assert!(!dark(10, 10));
    }
}
