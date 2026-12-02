//! Label document evaluation, layout and raster output.
//!
//! Skeleton scope: groups, text, barcodes and rectangles; `${var}` interpolation; Gray8 raster and
//! PNG. Tables, repeats, images and rotation are delegated to W3.

pub mod font;
pub mod pngio;

use std::collections::BTreeMap;

use batchmark_contracts::label::{
    Align, BarcodeNode, Document, Expr, Group, HriOptions, LabelSpec, Node, NodeKind, Orientation,
    Rotation, Shape, TextNode, TextStyle,
};
use batchmark_contracts::render::{
    LaidOutItem, Layout, LayoutOptions, LayoutPage, PixelFormat, PixelPoint, PixelRect, Raster,
    RenderOptions, ShapePlacement, SymbolPlacement, TextRun,
};
use batchmark_contracts::symbology::{EncodeOptions, EncodeRequest, Symbology};
use batchmark_contracts::units::{Dots, Dpi, Margin, Microns, Point, Size};
use batchmark_contracts::{Diagnostic, Error, LayoutEngine, Result};

pub struct Engine;

impl LayoutEngine for Engine {
    fn layout(&self, document: &Document, options: &LayoutOptions) -> Result<Layout> {
        layout(document, options)
    }

    fn render(&self, document: &Document, options: &RenderOptions) -> Result<Vec<Raster>> {
        render(document, options)
    }

    fn export_svg(&self, document: &Document, options: &RenderOptions) -> Result<String> {
        export_svg(document, options)
    }
}

pub fn variable_map(document: &Document) -> BTreeMap<String, String> {
    document
        .variables
        .iter()
        .filter_map(|variable| {
            variable
                .default
                .as_ref()
                .map(|value| (variable.name.clone(), value.as_text()))
        })
        .chain(document.metadata.iter().filter_map(|(key, value)| {
            key.strip_prefix("var.")
                .map(|name| (name.to_string(), value.clone()))
        }))
        .collect()
}

/// Substitute `${name}` references. Unknown names render empty (the UI flags them separately).
pub fn resolve(expr: &str, variables: &BTreeMap<String, String>) -> String {
    let mut out = String::with_capacity(expr.len());
    let bytes = expr.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'$' && index + 1 < bytes.len() && bytes[index + 1] == b'{' {
            if let Some(close) = expr[index + 2..].find('}') {
                let name = &expr[index + 2..index + 2 + close];
                out.push_str(variables.get(name).map(String::as_str).unwrap_or(""));
                index += 2 + close + 1;
                continue;
            }
        }
        out.push(bytes[index] as char);
        index += 1;
    }
    out
}

pub fn layout(document: &Document, options: &LayoutOptions) -> Result<Layout> {
    let dpi = options.dpi.0.max(1) as i64;
    let variables = variable_map(document);
    let page_width = (document.label.size.width.0 * dpi / 25_400) as i32;
    let page_height = (document.label.size.height.0 * dpi / 25_400) as i32;
    let mut items = Vec::new();
    let mut diagnostics = Vec::new();
    walk(
        document,
        document.root,
        Point {
            x: Microns::ZERO,
            y: Microns::ZERO,
        },
        options.dpi,
        &variables,
        &mut items,
        &mut diagnostics,
        document.label.margin.left,
        document.label.margin.top,
    )?;
    Ok(Layout {
        pages: vec![LayoutPage {
            width: Dots(page_width),
            height: Dots(page_height),
            items,
        }],
        diagnostics,
    })
}

#[allow(clippy::too_many_arguments)]
fn walk(
    document: &Document,
    id: batchmark_contracts::label::NodeId,
    origin: Point,
    dpi: Dpi,
    variables: &BTreeMap<String, String>,
    items: &mut Vec<LaidOutItem>,
    diagnostics: &mut Vec<Diagnostic>,
    offset_x: Microns,
    offset_y: Microns,
) -> Result<()> {
    let node = document
        .node(id)
        .ok_or_else(|| Error::InvalidInput(format!("missing node {id}")))?;
    if !node.visible {
        return Ok(());
    }
    let at = Point {
        x: origin.x + node.transform.translate.x + offset_x,
        y: origin.y + node.transform.translate.y + offset_y,
    };
    match &node.kind {
        NodeKind::Group(group) => {
            for child in &group.children {
                walk(
                    document,
                    *child,
                    at,
                    dpi,
                    variables,
                    items,
                    diagnostics,
                    Microns::ZERO,
                    Microns::ZERO,
                )?;
            }
        }
        NodeKind::Text(text) => emit_text(text, at, dpi, variables, items),
        NodeKind::Barcode(barcode) => {
            let data = resolve(&barcode.data.0, variables);
            let request = EncodeRequest {
                symbology: barcode.symbology,
                data: data.as_bytes(),
                options: EncodeOptions {
                    ecc: barcode.ecc,
                    module_size: barcode.module_size,
                    height: barcode.height,
                    quiet_zone: batchmark_contracts::symbology::QuietZone::new(
                        barcode.quiet_zone_modules,
                    ),
                    gs1: barcode.gs1,
                    structured_append: None,
                },
            };
            match batchmark_symbology::encode(&request) {
                Ok(symbol) => {
                    let module_px = (barcode.module_size.dots(dpi).0).max(1);
                    let height_px = (barcode.height.dots(dpi).0).max(1);
                    items.push(LaidOutItem::Symbol(SymbolPlacement {
                        symbol,
                        at: PixelPoint {
                            x: at.x.0 as i32 * dpi.0 as i32 / 25_400,
                            y: at.y.0 as i32 * dpi.0 as i32 / 25_400,
                        },
                        module_size_px: module_px as u32,
                        height_px: height_px as u32,
                    }));
                }
                Err(error) => diagnostics.push(Diagnostic::error(
                    "labeldoc.barcode",
                    format!("{error} ({data})"),
                )),
            }
        }
        NodeKind::Shape(shape) => {
            let (width, height) = match &shape.shape {
                Shape::Rect { size, .. } => (size.width.dots(dpi).0, size.height.dots(dpi).0),
                Shape::Ellipse { size } => (size.width.dots(dpi).0, size.height.dots(dpi).0),
                Shape::Line { to } => (to.x.dots(dpi).0, to.y.dots(dpi).0),
            };
            items.push(LaidOutItem::Shape(ShapePlacement {
                shape: shape.shape.clone(),
                origin: PixelPoint {
                    x: at.x.0 as i32 * dpi.0 as i32 / 25_400,
                    y: at.y.0 as i32 * dpi.0 as i32 / 25_400,
                },
                rect: PixelRect {
                    x: 0,
                    y: 0,
                    width,
                    height,
                },
                stroke: shape.stroke.clone(),
                fill: shape.fill,
            }));
        }
        NodeKind::Image(_) => diagnostics.push(Diagnostic::warning(
            "labeldoc.image",
            "image nodes are not rendered in the spine",
        )),
        NodeKind::Table(_) => diagnostics.push(Diagnostic::warning(
            "labeldoc.table",
            "table nodes are not rendered in the spine",
        )),
        NodeKind::Repeat(_) => diagnostics.push(Diagnostic::warning(
            "labeldoc.repeat",
            "repeat nodes are not rendered in the spine",
        )),
    }
    Ok(())
}

fn emit_text(
    node: &TextNode,
    at: Point,
    dpi: Dpi,
    variables: &BTreeMap<String, String>,
    items: &mut Vec<LaidOutItem>,
) {
    let text = resolve(&node.text.0, variables);
    let size_px = (node.style.size.dots(dpi).0).max(7);
    items.push(LaidOutItem::Text(TextRun {
        text,
        at: PixelPoint {
            x: at.x.0 as i32 * dpi.0 as i32 / 25_400,
            y: at.y.0 as i32 * dpi.0 as i32 / 25_400,
        },
        font: node.style.font.clone(),
        size_px: size_px as u32,
        color: node.style.color,
        rotation: Rotation::None,
    }));
}

pub fn render(document: &Document, options: &RenderOptions) -> Result<Vec<Raster>> {
    let layout = layout(
        document,
        &LayoutOptions {
            dpi: options.dpi,
            data_row: None,
        },
    )?;
    let mut pages = Vec::new();
    for page in layout.pages {
        let width = page.width.0.max(1) as u32;
        let height = page.height.0.max(1) as u32;
        let mut raster = new_gray(width, height, 255);
        for item in &page.items {
            match item {
                LaidOutItem::Symbol(placement) => draw_symbol(&mut raster, placement),
                LaidOutItem::Text(run) => {
                    let scale = (run.size_px / 7).max(1) as i32;
                    font::draw_text(
                        &mut raster,
                        &run.text,
                        run.at.x,
                        run.at.y,
                        scale,
                        if run.color.r < 128 { 0 } else { 255 },
                    );
                }
                LaidOutItem::Shape(placement) => {
                    draw_shape(&mut raster, placement);
                }
                LaidOutItem::Image(_) => {}
            }
        }
        pages.push(raster);
    }
    Ok(pages)
}

fn draw_symbol(raster: &mut Raster, placement: &SymbolPlacement) {
    let module = placement.module_size_px.max(1) as i32;
    let quiet = placement.symbol.quiet_zone.modules as i32 * module;
    let origin_x = placement.at.x + quiet;
    let origin_y = placement.at.y;
    let rows = if placement.symbol.grid.height > 1 {
        placement.symbol.grid.height as i32
    } else {
        1
    };
    for y in 0..rows {
        for x in 0..placement.symbol.grid.width as i32 {
            if placement.symbol.grid.get(x as u16, y as u16) {
                let px = origin_x + x * module;
                let py = origin_y + y * module;
                let height = if rows == 1 {
                    placement.height_px as i32
                } else {
                    module
                };
                fill_rect(raster, px, py, module, height, 0);
            }
        }
    }
}

fn draw_shape(raster: &mut Raster, placement: &ShapePlacement) {
    let rect = placement.rect;
    let x = placement.origin.x;
    let y = placement.origin.y;
    if let Some(fill) = placement.fill {
        if fill.r < 128 {
            fill_rect(raster, x, y, rect.width, rect.height, 0);
        }
    }
    if let Some(stroke) = &placement.stroke {
        let thickness = ((stroke.width.0 as f64 * 203.0 / 25_400.0).round() as i32).max(1);
        if stroke.color.r < 128 {
            fill_rect(raster, x, y, rect.width, thickness, 0);
            fill_rect(
                raster,
                x,
                y + rect.height - thickness,
                rect.width,
                thickness,
                0,
            );
            fill_rect(raster, x, y, thickness, rect.height, 0);
            fill_rect(
                raster,
                x + rect.width - thickness,
                y,
                thickness,
                rect.height,
                0,
            );
        }
    }
}

pub fn new_gray(width: u32, height: u32, fill: u8) -> Raster {
    Raster {
        width,
        height,
        format: PixelFormat::Gray8,
        data: vec![fill; width as usize * height as usize],
    }
}

pub fn fill_rect(raster: &mut Raster, x: i32, y: i32, width: i32, height: i32, value: u8) {
    let x0 = x.max(0) as u32;
    let y0 = y.max(0) as u32;
    let x1 = (x + width).max(0).min(raster.width as i32) as u32;
    let y1 = (y + height).max(0).min(raster.height as i32) as u32;
    for row in y0..y1 {
        let start = row as usize * raster.width as usize;
        for column in x0..x1 {
            raster.data[start + column as usize] = value;
        }
    }
}

pub fn export_svg(document: &Document, options: &RenderOptions) -> Result<String> {
    let layout = layout(
        document,
        &LayoutOptions {
            dpi: options.dpi,
            data_row: None,
        },
    )?;
    let page = layout
        .pages
        .first()
        .ok_or_else(|| Error::Internal("no page".into()))?;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n",
        page.width.0, page.height.0, page.width.0, page.height.0
    );
    for item in &page.items {
        match item {
            LaidOutItem::Text(run) => {
                svg.push_str(&format!(
                    "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"{}\">{}</text>\n",
                    run.at.x, run.at.y + run.size_px as i32, run.size_px, escape(&run.text)
                ));
            }
            LaidOutItem::Symbol(placement) => {
                let module = placement.module_size_px.max(1) as i32;
                for y in 0..placement.symbol.grid.height as i32 {
                    for x in 0..placement.symbol.grid.width as i32 {
                        if placement.symbol.grid.get(x as u16, y as u16) {
                            let height = if placement.symbol.grid.height == 1 {
                                placement.height_px as i32
                            } else {
                                module
                            };
                            svg.push_str(&format!(
                                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>\n",
                                placement.at.x + x * module,
                                placement.at.y + y * module,
                                module,
                                height
                            ));
                        }
                    }
                }
            }
            LaidOutItem::Shape(placement) => {
                svg.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"black\"/>\n",
                    placement.origin.x, placement.origin.y, placement.rect.width, placement.rect.height
                ));
            }
            LaidOutItem::Image(_) => {}
        }
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Convenience for callers that only need one page.
pub fn render_one(document: &Document, options: &RenderOptions) -> Result<Raster> {
    render(document, options)?
        .into_iter()
        .next()
        .ok_or_else(|| Error::Internal("render produced no pages".into()))
}

pub fn default_style() -> TextStyle {
    TextStyle::default()
}

pub fn node_align(node: &Node) -> Option<Align> {
    match &node.kind {
        NodeKind::Text(text) => Some(text.align),
        _ => None,
    }
}

/// Minimal one-barcode document used by the CLI's `encode` command and by J1.
pub fn single_barcode_document(
    symbology: Symbology,
    data: &str,
    module: Microns,
    height: Microns,
    dpi: Dpi,
) -> Document {
    let barcode = Node::new(
        1,
        NodeKind::Barcode(BarcodeNode {
            symbology,
            data: Expr(data.to_string()),
            gs1: false,
            ecc: None,
            module_size: module,
            height,
            rotation: Rotation::None,
            human_readable: HriOptions::default(),
            quiet_zone_modules: 10,
        }),
    );
    let mut barcode = barcode;
    barcode.transform.translate = Point {
        x: Microns::mm(5),
        y: Microns::mm(5),
    };
    let root = Node::new(0, NodeKind::Group(Group { children: vec![1] }));
    Document {
        schema: batchmark_contracts::SCHEMA_VERSION,
        id: "encode".into(),
        name: "encode".into(),
        label: LabelSpec {
            size: Size {
                width: Microns::inch(4),
                height: Microns::inch(2),
            },
            gap: Microns::ZERO,
            margin: Margin::ZERO,
            dpi,
            orientation: Orientation::Portrait,
            copies: 1,
        },
        root: 0,
        nodes: vec![root, barcode],
        variables: Vec::new(),
        metadata: Default::default(),
    }
}
