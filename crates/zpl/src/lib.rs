//! ZPL II subset: emit from a `Document`, interpret back to a raster.
//!
//! Skeleton command set: `^XA ^XZ ^PW ^LL ^FO ^BY ^BC ^B3 ^BE ^FD ^FS ^A0 ^GB ^PQ`.
//! Everything else is reported as a diagnostic; W4 grows this against the Labelary corpus.

use batchmark_contracts::label::Document;
use batchmark_contracts::printer::{
    CommandStream, Dialect, EmitOptions, InterpretOptions, InterpretedJob,
};
use batchmark_contracts::render::{LaidOutItem, LayoutOptions, Raster};
use batchmark_contracts::symbology::{EncodeOptions, EncodeRequest, Symbology};
use batchmark_contracts::{Diagnostic, Error, PrinterDialectEngine, Result};
use batchmark_labeldoc::{fill_rect, font, layout, new_gray};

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
    out.push_str("^XA\n");
    out.push_str(&format!("^PW{}\n^LL{}\n", page.width.0, page.height.0));
    if let Some(darkness) = options.darkness {
        out.push_str(&format!("^MD{}\n", darkness));
    }
    if let Some(speed) = options.speed {
        out.push_str(&format!("^PR{}\n", speed));
    }
    for item in &page.items {
        match item {
            LaidOutItem::Symbol(placement) => {
                out.push_str(&format!(
                    "^FO{},{}^BY{},2,{}",
                    placement.at.x, placement.at.y, placement.module_size_px, placement.height_px
                ));
                let data = String::from_utf8_lossy(&placement.symbol.payload);
                match placement.symbol.symbology {
                    Symbology::Code128 | Symbology::Gs1_128 => out.push_str(&format!(
                        "^BCN,{},Y,N,N^FD{}^FS\n",
                        placement.height_px, data
                    )),
                    Symbology::Code39 => out.push_str(&format!(
                        "^B3N,N,{},Y,N^FD{}^FS\n",
                        placement.height_px, data
                    )),
                    Symbology::Ean13 => {
                        out.push_str(&format!("^BEN,{},Y^FD{}^FS\n", placement.height_px, data))
                    }
                    other => {
                        out.push_str(&format!("^FX unsupported symbology {}^FS\n", other.name()))
                    }
                }
            }
            LaidOutItem::Text(run) => {
                let size = run.size_px.max(7);
                out.push_str(&format!(
                    "^FO{},{}^A0N,{},{}^FD{}^FS\n",
                    run.at.x, run.at.y, size, size, run.text
                ));
            }
            LaidOutItem::Shape(placement) => {
                out.push_str(&format!(
                    "^FO{},{}^GB{},{},1^FS\n",
                    placement.origin.x,
                    placement.origin.y,
                    placement.rect.width,
                    placement.rect.height
                ));
            }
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

#[derive(Debug, Clone, Copy)]
enum FieldKind {
    Barcode(Symbology),
    Text,
}

pub fn interpret(source: &[u8], options: &InterpretOptions) -> Result<InterpretedJob> {
    let text = String::from_utf8_lossy(source);
    let mut width = options.width.dots(options.dpi).0.max(1);
    let mut height = options.height.dots(options.dpi).0.max(1);
    let mut raster = new_gray(width as u32, height as u32, 255);
    let mut labels: Vec<Raster> = Vec::new();
    let mut diagnostics = Vec::new();
    let mut x = 0i32;
    let mut y = 0i32;
    let mut module = 2i32;
    let mut bar_height = 100i32;
    let mut text_height = 20i32;
    let mut field: Option<FieldKind> = None;

    for token in text.split('^').skip(1) {
        if token.is_empty() {
            continue;
        }
        let command = if token.len() >= 2 { &token[..2] } else { token };
        let params = if token.len() > 2 { &token[2..] } else { "" };
        match command {
            "XA" => {
                if labels.len() >= options.max_labels {
                    diagnostics.push(Diagnostic::warning(
                        "zpl.max_labels",
                        format!("stopped after {} labels", options.max_labels),
                    ));
                    break;
                }
                raster = new_gray(width as u32, height as u32, 255);
            }
            "XZ" => labels.push(raster.clone()),
            "PW" => width = params.trim().parse().unwrap_or(width),
            "LL" => height = params.trim().parse().unwrap_or(height),
            "FO" => {
                let mut parts = params.split(',');
                x = parts
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(x);
                y = parts
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(y);
            }
            "BY" => {
                module = params
                    .split(',')
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(module)
                    .max(1);
            }
            "BC" => {
                bar_height = params
                    .split(',')
                    .nth(1)
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(bar_height);
                field = Some(FieldKind::Barcode(Symbology::Code128));
            }
            "B3" => {
                bar_height = params
                    .split(',')
                    .nth(2)
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(bar_height);
                field = Some(FieldKind::Barcode(Symbology::Code39));
            }
            "BE" => {
                bar_height = params
                    .split(',')
                    .nth(1)
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(bar_height);
                field = Some(FieldKind::Barcode(Symbology::Ean13));
            }
            "A0" => {
                text_height = params
                    .split(',')
                    .nth(1)
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(text_height)
                    .max(7);
                field = Some(FieldKind::Text);
            }
            "FD" => {
                match field.take() {
                    Some(FieldKind::Barcode(symbology)) => {
                        draw_barcode(
                            &mut raster,
                            symbology,
                            params,
                            x,
                            y,
                            module,
                            bar_height,
                            &mut diagnostics,
                        );
                    }
                    Some(FieldKind::Text) | None => {
                        let scale = (text_height / 7).max(1);
                        font::draw_text(&mut raster, params, x, y, scale, 0);
                    }
                }
                x = 0;
                y = 0;
                module = 2;
                bar_height = 100;
            }
            "FS" => {
                field = None;
            }
            "GB" => {
                let mut parts = params.split(',');
                let w: i32 = parts
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(1);
                let h: i32 = parts
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(1);
                let t: i32 = parts
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(1);
                let t = t.max(1);
                fill_rect(&mut raster, x, y, w, t, 0);
                fill_rect(&mut raster, x, y + h - t, w, t, 0);
                fill_rect(&mut raster, x, y, t, h, 0);
                fill_rect(&mut raster, x + w - t, y, t, h, 0);
            }
            "MD" | "PR" | "PQ" | "FX" | "CI" | "CF" | "LS" => {}
            other => {
                diagnostics.push(Diagnostic::warning(
                    "zpl.unsupported",
                    format!("^{other} is not implemented in the spine"),
                ));
            }
        }
    }
    if labels.is_empty() {
        labels.push(raster);
    }
    labels.truncate(options.max_labels.max(1));
    Ok(InterpretedJob {
        labels,
        diagnostics,
    })
}

#[allow(clippy::too_many_arguments)]
fn draw_barcode(
    raster: &mut Raster,
    symbology: Symbology,
    data: &str,
    x: i32,
    y: i32,
    module: i32,
    bar_height: i32,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let request = EncodeRequest {
        symbology,
        data: data.as_bytes(),
        options: EncodeOptions::default(),
    };
    match batchmark_symbology::encode(&request) {
        Ok(symbol) => {
            let quiet = symbol.quiet_zone.modules as i32 * module;
            for row in 0..symbol.grid.height as i32 {
                for column in 0..symbol.grid.width as i32 {
                    if symbol.grid.get(column as u16, row as u16) {
                        let bar_height = if symbol.grid.height == 1 {
                            bar_height
                        } else {
                            module
                        };
                        fill_rect(
                            raster,
                            x + quiet + column * module,
                            y + row * module,
                            module,
                            bar_height,
                            0,
                        );
                    }
                }
            }
        }
        Err(error) => diagnostics.push(Diagnostic::error(
            "zpl.barcode",
            format!("cannot encode {data:?}: {error}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use batchmark_contracts::label::*;
    use batchmark_contracts::units::{Margin, Microns, Size};

    fn demo() -> Document {
        let label = LabelSpec {
            size: Size {
                width: Microns::inch(4),
                height: Microns::inch(2),
            },
            gap: Microns::mm(3),
            margin: Margin::ZERO,
            dpi: batchmark_contracts::units::Dpi::DPI_203,
            orientation: Orientation::Portrait,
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
                style: TextStyle::default(),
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
        Document {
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

    #[test]
    fn emit_then_interpret_produces_ink() {
        let document = demo();
        let stream = emit(&document, &EmitOptions::default()).expect("emit");
        let job = interpret(&stream.bytes, &InterpretOptions::default()).expect("interpret");
        assert_eq!(job.labels.len(), 1);
        assert!(job.labels[0].data.contains(&0));
        assert!(String::from_utf8_lossy(&stream.bytes).contains("^BC"));
    }
}
