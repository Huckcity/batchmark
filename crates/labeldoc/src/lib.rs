//! Label document evaluation, layout and raster output.
//!
//! Supported nodes: groups, text, barcodes, shapes, images, tables and repeats; `${var}`
//! interpolation; text/barcode rotation; Gray8 raster, PNG and SVG. Anything outside that scope
//! is reported as a diagnostic instead of panicking.

pub mod face;
pub mod font;
pub mod image;
pub mod pngio;

use std::collections::BTreeMap;
use std::fs;

use batchmark_contracts::label::{
    Align, Axis, BarcodeNode, Document, Expr, Group, HriOptions, ImageNode, ImageSource, LabelSpec,
    Node, NodeId, NodeKind, Orientation, RepeatNode, Rotation, Shape, TableNode, TextNode,
    TextStyle,
};
use batchmark_contracts::render::{
    ImagePlacement, LaidOutItem, Layout, LayoutOptions, LayoutPage, PixelFormat, PixelPoint,
    PixelRect, Raster, RenderOptions, ShapePlacement, SymbolPlacement, TextRun,
};
use batchmark_contracts::symbology::{
    EncodeOptions, EncodeRequest, ModuleGrid, QuietZone, Symbol, Symbology,
};
use batchmark_contracts::units::{Dots, Dpi, Margin, Microns, Point, Size};
use batchmark_contracts::{Diagnostic, Error, LayoutEngine, Result};

const MAX_DEPTH: u32 = 64;
const MAX_REPEAT: usize = 1_000;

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
    let mut rest = expr;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                let name = &after[..end];
                out.push_str(variables.get(name).map(String::as_str).unwrap_or(""));
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                return out;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A built label: the public layout plus the prepared mono bitmaps needed to rasterise image items.
struct Built {
    layout: Layout,
    images: Vec<image::PreparedImage>,
}

pub fn layout(document: &Document, options: &LayoutOptions) -> Result<Layout> {
    Ok(build(document, options.dpi)?.layout)
}

fn build(document: &Document, dpi: Dpi) -> Result<Built> {
    let dpi = Dpi(dpi.0.max(1));
    let variables = variable_map(document);
    let mut builder = Builder {
        document,
        dpi,
        variables,
        items: Vec::new(),
        diagnostics: Vec::new(),
        images: Vec::new(),
    };
    builder.walk(
        document.root,
        Point {
            x: Microns::ZERO,
            y: Microns::ZERO,
        },
        0,
    )?;
    let page_width = document.label.size.width.dots(dpi).0.max(1);
    let page_height = document.label.size.height.dots(dpi).0.max(1);
    Ok(Built {
        layout: Layout {
            pages: vec![LayoutPage {
                width: Dots(page_width),
                height: Dots(page_height),
                items: builder.items,
            }],
            diagnostics: builder.diagnostics,
        },
        images: builder.images,
    })
}

struct Builder<'a> {
    document: &'a Document,
    dpi: Dpi,
    variables: BTreeMap<String, String>,
    items: Vec<LaidOutItem>,
    diagnostics: Vec<Diagnostic>,
    images: Vec<image::PreparedImage>,
}

impl Builder<'_> {
    fn walk(&mut self, id: NodeId, origin: Point, depth: u32) -> Result<()> {
        if depth > MAX_DEPTH {
            self.diagnostics.push(Diagnostic::error(
                "labeldoc.depth",
                format!("node {id} exceeds the nesting limit of {MAX_DEPTH}"),
            ));
            return Ok(());
        }
        let node = self
            .document
            .node(id)
            .map(|node| (node.visible, node.kind.clone(), node.transform.clone()))
            .ok_or_else(|| Error::InvalidInput(format!("missing node {id}")))?;
        let (visible, kind, transform) = node;
        if !visible {
            return Ok(());
        }
        let at = Point {
            x: origin.x + transform.translate.x,
            y: origin.y + transform.translate.y,
        };
        match &kind {
            NodeKind::Group(group) => {
                if transform.rotate != Rotation::None {
                    self.diagnostics.push(Diagnostic::warning(
                        "labeldoc.group.rotation",
                        "rotating a group is not supported; children render unrotated",
                    ));
                }
                for child in &group.children {
                    self.walk(*child, at, depth + 1)?;
                }
            }
            NodeKind::Text(text) => {
                self.text(text, at, transform.rotate);
            }
            NodeKind::Barcode(barcode) => {
                self.barcode(barcode, at, transform.rotate);
            }
            NodeKind::Shape(shape) => {
                if transform.rotate != Rotation::None {
                    self.diagnostics.push(Diagnostic::warning(
                        "labeldoc.shape.rotation",
                        "shape rotation is not supported; the shape renders unrotated",
                    ));
                }
                self.shape(shape, at);
            }
            NodeKind::Image(image_node) => {
                self.image(image_node, at, transform.rotate);
            }
            NodeKind::Table(table) => {
                self.table(table, at, transform.rotate);
            }
            NodeKind::Repeat(repeat) => {
                self.repeat(repeat, at, transform.rotate, depth)?;
            }
        }
        Ok(())
    }

    fn text(&mut self, node: &TextNode, at: Point, rotation: Rotation) {
        let text = resolve(&node.text.0, &self.variables);
        let size_px = node.style.size.dots(self.dpi).0.max(7) as u32;
        self.items.push(LaidOutItem::Text(TextRun {
            text,
            at: pixel_point(at, self.dpi),
            font: node.style.font.clone(),
            size_px,
            color: node.style.color,
            rotation,
        }));
    }

    fn barcode(&mut self, node: &BarcodeNode, at: Point, extra: Rotation) {
        let data = resolve(&node.data.0, &self.variables);
        if data.is_empty() {
            self.diagnostics.push(Diagnostic::error(
                "labeldoc.barcode.data",
                format!("{} has an empty payload", node.symbology.name()),
            ));
            return;
        }
        let request = EncodeRequest {
            symbology: node.symbology,
            data: data.as_bytes(),
            options: EncodeOptions {
                ecc: node.ecc,
                module_size: node.module_size,
                height: node.height,
                quiet_zone: QuietZone::new(node.quiet_zone_modules),
                gs1: node.gs1,
                structured_append: None,
            },
        };
        match batchmark_symbology::encode(&request) {
            Ok(symbol) => {
                let symbol = rotate_symbol(symbol, add_rotation(node.rotation, extra));
                let module_size_px = node.module_size.dots(self.dpi).0.max(1) as u32;
                let height_px = node.height.dots(self.dpi).0.max(1) as u32;
                self.items.push(LaidOutItem::Symbol(SymbolPlacement {
                    symbol,
                    at: pixel_point(at, self.dpi),
                    module_size_px,
                    height_px,
                    show_text: node.human_readable.show,
                }));
            }
            Err(error) => self.diagnostics.push(Diagnostic::error(
                "labeldoc.barcode",
                format!("{error} ({data})"),
            )),
        }
    }

    fn shape(&mut self, node: &batchmark_contracts::label::ShapeNode, at: Point) {
        let (width, height) = match &node.shape {
            Shape::Rect { size, .. } => (size.width.dots(self.dpi).0, size.height.dots(self.dpi).0),
            Shape::Ellipse { size } => (size.width.dots(self.dpi).0, size.height.dots(self.dpi).0),
            Shape::Line { to } => (to.x.dots(self.dpi).0, to.y.dots(self.dpi).0),
        };
        self.items.push(LaidOutItem::Shape(ShapePlacement {
            shape: node.shape.clone(),
            origin: pixel_point(at, self.dpi),
            rect: PixelRect {
                x: 0,
                y: 0,
                width,
                height,
            },
            stroke: node.stroke.clone(),
            fill: node.fill,
        }));
    }

    fn image(&mut self, node: &ImageNode, at: Point, rotation: Rotation) {
        if rotation != Rotation::None {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.image.rotation",
                "image rotation is not supported; the image renders unrotated",
            ));
        }
        let frame_width = node.frame.width.dots(self.dpi).0;
        let frame_height = node.frame.height.dots(self.dpi).0;
        if frame_width <= 0 || frame_height <= 0 {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.image.frame",
                "image frame has no positive area",
            ));
            return;
        }
        let Some(source) = self.load_image(&node.source) else {
            return;
        };
        let Some(bitmap) =
            image::prepare(&source, frame_width, frame_height, node.fit, node.dither)
        else {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.image.scale",
                "image could not be scaled into its frame",
            ));
            return;
        };
        let origin = pixel_point(at, self.dpi);
        let rect = PixelRect {
            x: origin.x + bitmap.offset_x,
            y: origin.y + bitmap.offset_y,
            width: bitmap.width as i32,
            height: bitmap.height as i32,
        };
        let item = self.items.len();
        self.items.push(LaidOutItem::Image(ImagePlacement {
            source: node.source.clone(),
            rect,
        }));
        self.images.push(image::PreparedImage {
            item,
            width: bitmap.width,
            height: bitmap.height,
            bits: bitmap.bits,
        });
    }

    fn load_image(&mut self, source: &ImageSource) -> Option<Raster> {
        let bytes = match source {
            ImageSource::File(path) => match fs::read(path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    self.diagnostics.push(Diagnostic::error(
                        "labeldoc.image.file",
                        format!("cannot read {}: {error}", path.display()),
                    ));
                    return None;
                }
            },
            ImageSource::Embedded(bytes) => bytes.clone(),
            ImageSource::Url(url) => {
                self.diagnostics.push(Diagnostic::warning(
                    "labeldoc.image.url",
                    format!("URL image sources are not fetched: {url}"),
                ));
                return None;
            }
        };
        match pngio::decode(&bytes) {
            Ok(raster) => Some(raster),
            Err(error) => {
                self.diagnostics.push(Diagnostic::error(
                    "labeldoc.image.decode",
                    format!("PNG decode failed: {error}"),
                ));
                None
            }
        }
    }

    fn table(&mut self, node: &TableNode, at: Point, rotation: Rotation) {
        if rotation != Rotation::None {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.table.rotation",
                "table rotation is not supported; the table renders unrotated",
            ));
        }
        let origin = pixel_point(at, self.dpi);
        let origin_x = origin.x;
        let origin_y = origin.y;
        let frame_width = node.frame.width.dots(self.dpi).0;
        let frame_height = node.frame.height.dots(self.dpi).0;
        if frame_width <= 0 || frame_height <= 0 {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.table.frame",
                "table frame has no positive area",
            ));
            return;
        }
        if node.columns.is_empty() {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.table.columns",
                "table has no columns",
            ));
            return;
        }

        let mut widths: Vec<i32> = node
            .columns
            .iter()
            .map(|column| column.width.dots(self.dpi).0.max(0))
            .collect();
        let declared: i64 = widths.iter().map(|width| *width as i64).sum();
        if declared > frame_width as i64 {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.table.width",
                "table columns are wider than the frame",
            ));
        } else if let Some(last) = widths.last_mut() {
            *last += (frame_width as i64 - declared) as i32;
        }

        let padding = node.style.padding.dots(self.dpi).0.max(0);
        let row_height = node.style.row_height.dots(self.dpi).0.max(1);
        let rows = parse_rows(&resolve(&node.rows.0, &self.variables));
        let available_rows = ((frame_height - row_height).max(0) / row_height) as usize;
        let shown_rows = rows.len().min(available_rows);
        if shown_rows < rows.len() {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.table.rows",
                format!(
                    "{} of {} data rows fit inside the table frame",
                    shown_rows,
                    rows.len()
                ),
            ));
        }
        let total_rows = 1 + shown_rows;
        let table_height = row_height.saturating_mul(total_rows as i32);

        if let Some(background) = node.style.header_background {
            self.fill_rect(origin_x, origin_y, frame_width, row_height, background);
        }

        if let Some(border) = &node.style.border {
            let thickness = border.width.dots(self.dpi).0.max(1);
            for index in 0..=total_rows {
                let y = origin_y
                    + (row_height.saturating_mul(index as i32))
                        .min(table_height.saturating_sub(thickness));
                self.fill_rect(origin_x, y, frame_width, thickness, border.color);
            }
            let mut x = origin_x;
            for (index, width) in widths.iter().enumerate() {
                let line_x = if index + 1 == widths.len() {
                    origin_x + frame_width - thickness
                } else {
                    x
                };
                self.fill_rect(line_x, origin_y, thickness, table_height, border.color);
                x += *width;
            }
        }

        let mut x = origin_x;
        for (column_index, column) in node.columns.iter().enumerate() {
            let column_width = widths[column_index];
            let inner_width = column_width
                .saturating_sub(padding.saturating_mul(2))
                .max(0);
            let text_x = x + padding;
            let header_top = origin_y;
            self.emit_cell(CellText {
                text: &column.header,
                x: text_x,
                y: header_top,
                width: inner_width,
                row_height,
                align: column.align,
                style: &node.style.font,
            });
            for (row_index, row) in rows.iter().take(shown_rows).enumerate() {
                let cell = row.get(column_index).map(String::as_str).unwrap_or("");
                self.emit_cell(CellText {
                    text: cell,
                    x: text_x,
                    y: origin_y.saturating_add(row_height.saturating_mul(row_index as i32 + 1)),
                    width: inner_width,
                    row_height,
                    align: column.align,
                    style: &node.style.font,
                });
            }
            x += column_width;
        }
    }

    fn emit_cell(&mut self, cell: CellText<'_>) {
        let size_px = cell.style.size.dots(self.dpi).0.max(7) as u32;
        let mut scale = font::scale_for(size_px);
        while scale > 1 && font::extent(cell.text, scale).0 > cell.width {
            scale -= 1;
        }
        if cell.width <= 0 {
            return;
        }
        let max_chars = (cell.width.saturating_add(scale) / (6 * scale)).max(0) as usize;
        let text: String = cell.text.chars().take(max_chars).collect();
        if text.is_empty() {
            return;
        }
        let text_width = font::extent(&text, scale).0;
        let x = match cell.align {
            Align::Left | Align::Justify => cell.x,
            Align::Center => cell.x.saturating_add((cell.width - text_width) / 2),
            Align::Right => cell.x.saturating_add(cell.width - text_width),
        };
        let y = cell.y + (cell.row_height - 8 * scale).max(0) / 2;
        self.items.push(LaidOutItem::Text(TextRun {
            text,
            at: PixelPoint { x, y },
            font: cell.style.font.clone(),
            size_px: (scale * 7) as u32,
            color: cell.style.color,
            rotation: Rotation::None,
        }));
    }

    fn repeat(
        &mut self,
        node: &RepeatNode,
        at: Point,
        rotation: Rotation,
        depth: u32,
    ) -> Result<()> {
        if rotation != Rotation::None {
            self.diagnostics.push(Diagnostic::warning(
                "labeldoc.repeat.rotation",
                "repeat rotation is not supported; the repeat renders unrotated",
            ));
        }
        let raw = resolve(&node.count.0, &self.variables);
        let count = match raw.trim().parse::<usize>() {
            Ok(count) => count,
            Err(_) => {
                self.diagnostics.push(Diagnostic::error(
                    "labeldoc.repeat.count",
                    format!("repeat count {:?} is not an integer", raw.trim()),
                ));
                return Ok(());
            }
        };
        if count > MAX_REPEAT {
            self.diagnostics.push(Diagnostic::error(
                "labeldoc.repeat.count",
                format!("repeat count {count} exceeds the limit of {MAX_REPEAT}"),
            ));
            return Ok(());
        }
        let mut cursor = Microns::ZERO;
        for _ in 0..count {
            let child_origin = match node.direction {
                Axis::Horizontal => Point {
                    x: at.x + cursor,
                    y: at.y,
                },
                Axis::Vertical => Point {
                    x: at.x,
                    y: at.y + cursor,
                },
            };
            let before = self.items.len();
            self.walk(node.child, child_origin, depth + 1)?;
            cursor =
                cursor + items_span(&self.items[before..], node.direction, self.dpi) + node.gap;
        }
        Ok(())
    }

    fn fill_rect(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        fill: batchmark_contracts::label::Color,
    ) {
        let size = Size {
            width: Dots(width).to_microns(self.dpi),
            height: Dots(height).to_microns(self.dpi),
        };
        self.items.push(LaidOutItem::Shape(ShapePlacement {
            shape: Shape::Rect {
                size,
                corner_radius: Microns::ZERO,
            },
            origin: PixelPoint { x, y },
            rect: PixelRect {
                x: 0,
                y: 0,
                width,
                height,
            },
            stroke: None,
            fill: Some(fill),
        }));
    }
}

struct CellText<'a> {
    text: &'a str,
    x: i32,
    y: i32,
    width: i32,
    row_height: i32,
    align: Align,
    style: &'a TextStyle,
}

fn pixel_point(point: Point, dpi: Dpi) -> PixelPoint {
    PixelPoint {
        x: point.x.dots(dpi).0,
        y: point.y.dots(dpi).0,
    }
}

fn parse_rows(text: &str) -> Vec<Vec<String>> {
    text.split(['\n', ';'])
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.split('|')
                .map(|cell| cell.trim().to_string())
                .collect()
        })
        .collect()
}

fn add_rotation(a: Rotation, b: Rotation) -> Rotation {
    let quarters = |rotation: Rotation| match rotation {
        Rotation::None => 0,
        Rotation::R90 => 1,
        Rotation::R180 => 2,
        Rotation::R270 => 3,
    };
    match (quarters(a) + quarters(b)) % 4 {
        0 => Rotation::None,
        1 => Rotation::R90,
        2 => Rotation::R180,
        _ => Rotation::R270,
    }
}

fn rotate_symbol(mut symbol: Symbol, rotation: Rotation) -> Symbol {
    if rotation == Rotation::None {
        return symbol;
    }
    let width = symbol.grid.width;
    let height = symbol.grid.height;
    if width == 0 || height == 0 {
        return symbol;
    }
    let (new_width, new_height) = match rotation {
        Rotation::R90 | Rotation::R270 => (height, width),
        _ => (width, height),
    };
    let mut grid = ModuleGrid::new(new_width, new_height);
    for y in 0..new_height {
        for x in 0..new_width {
            let (source_x, source_y) = match rotation {
                Rotation::R90 => (y, height - 1 - x),
                Rotation::R180 => (width - 1 - x, height - 1 - y),
                Rotation::R270 => (width - 1 - y, x),
                Rotation::None => (x, y),
            };
            grid.set(x, y, symbol.grid.get(source_x, source_y));
        }
    }
    symbol.grid = grid;
    symbol
}

fn items_span(items: &[LaidOutItem], axis: Axis, dpi: Dpi) -> Microns {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for item in items {
        let (x, y, width, height) = item_bounds(item);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x.saturating_add(width));
        max_y = max_y.max(y.saturating_add(height));
    }
    if items.is_empty() {
        return Microns::ZERO;
    }
    let span = match axis {
        Axis::Horizontal => max_x.saturating_sub(min_x),
        Axis::Vertical => max_y.saturating_sub(min_y),
    };
    Dots(span.max(0)).to_microns(dpi)
}

fn item_bounds(item: &LaidOutItem) -> (i32, i32, i32, i32) {
    match item {
        LaidOutItem::Text(run) => {
            let (width, height) = run_extent(run);
            let (width, height) = match run.rotation {
                Rotation::R90 | Rotation::R270 => (height, width),
                _ => (width, height),
            };
            (run.at.x, run.at.y, width, height)
        }
        LaidOutItem::Symbol(placement) => symbol_bounds(placement),
        LaidOutItem::Shape(placement) => (
            placement.origin.x,
            placement.origin.y,
            placement.rect.width,
            placement.rect.height,
        ),
        LaidOutItem::Image(placement) => (
            placement.rect.x,
            placement.rect.y,
            placement.rect.width,
            placement.rect.height,
        ),
    }
}

/// Left, top, width and height of a symbol in dots, with its quiet zone on every side.
pub fn symbol_bounds(placement: &SymbolPlacement) -> (i32, i32, i32, i32) {
    let module = placement.module_size_px.max(1) as i32;
    let quiet = (placement.symbol.quiet_zone.modules as i32).saturating_mul(module);
    let grid_width = (placement.symbol.grid.width as i32).saturating_mul(module);
    let grid_height = (placement.symbol.grid.height as i32).saturating_mul(module);
    let bar_height = placement.height_px.max(1) as i32;
    let linear = !placement.symbol.symbology.is_two_dimensional();
    let (width, height) = if linear && placement.symbol.grid.height == 1 {
        (
            grid_width.saturating_add(quiet.saturating_mul(2)),
            bar_height.saturating_add(quiet.saturating_mul(2)),
        )
    } else if linear && placement.symbol.grid.width == 1 {
        (
            bar_height.saturating_add(quiet.saturating_mul(2)),
            grid_height.saturating_add(quiet.saturating_mul(2)),
        )
    } else {
        (
            grid_width.saturating_add(quiet.saturating_mul(2)),
            grid_height.saturating_add(quiet.saturating_mul(2)),
        )
    };
    (placement.at.x, placement.at.y, width, height)
}

pub fn render(document: &Document, options: &RenderOptions) -> Result<Vec<Raster>> {
    let Built { layout, images } = build(document, options.dpi)?;
    let mut pages = Vec::new();
    for page in layout.pages {
        let width = page.width.0.max(1) as u32;
        let height = page.height.0.max(1) as u32;
        let mut raster = new_gray(width, height, 255);
        for (index, item) in page.items.iter().enumerate() {
            match item {
                LaidOutItem::Symbol(placement) => draw_symbol(&mut raster, placement),
                LaidOutItem::Text(run) => {
                    draw_run(&mut raster, run);
                }
                LaidOutItem::Shape(placement) => {
                    draw_shape(&mut raster, placement, options.dpi);
                }
                LaidOutItem::Image(placement) => {
                    if let Some(prepared) = images.iter().find(|image| image.item == index) {
                        draw_bitmap(&mut raster, placement, prepared);
                    }
                }
            }
        }
        pages.push(raster);
    }
    Ok(pages)
}

fn draw_run(raster: &mut Raster, run: &TextRun) {
    let value = if run.color.r < 128 { 0 } else { 255 };
    let (x, y) = (run.at.x, run.at.y);
    if face::selected(&run.font) {
        face::draw(raster, &run.text, x, y, run.size_px, value, run.rotation);
    } else {
        let scale = font::scale_for(run.size_px);
        font::draw_text_rotated(raster, &run.text, x, y, scale, value, run.rotation);
    }
}

/// Size of a text run in dots before rotation.
pub fn run_extent(run: &TextRun) -> (i32, i32) {
    if face::selected(&run.font) {
        face::extent(&run.text, run.size_px)
    } else {
        font::extent(&run.text, font::scale_for(run.size_px))
    }
}

fn draw_symbol(raster: &mut Raster, placement: &SymbolPlacement) {
    let module = placement.module_size_px.max(1) as i32;
    let quiet = placement.symbol.quiet_zone.modules as i32 * module;
    let origin_x = placement.at.x + quiet;
    let origin_y = placement.at.y + quiet;
    let bar_height = placement.height_px.max(1) as i32;
    let grid = &placement.symbol.grid;
    let linear = !placement.symbol.symbology.is_two_dimensional();
    if linear && grid.height == 1 {
        for x in 0..grid.width as i32 {
            if grid.get(x as u16, 0) {
                fill_rect(
                    raster,
                    origin_x + x * module,
                    origin_y,
                    module,
                    bar_height,
                    0,
                );
            }
        }
    } else if linear && grid.width == 1 {
        for y in 0..grid.height as i32 {
            if grid.get(0, y as u16) {
                fill_rect(
                    raster,
                    origin_x,
                    origin_y + y * module,
                    bar_height,
                    module,
                    0,
                );
            }
        }
    } else {
        for y in 0..grid.height as i32 {
            for x in 0..grid.width as i32 {
                if grid.get(x as u16, y as u16) {
                    fill_rect(
                        raster,
                        origin_x + x * module,
                        origin_y + y * module,
                        module,
                        module,
                        0,
                    );
                }
            }
        }
    }
}

fn draw_shape(raster: &mut Raster, placement: &ShapePlacement, dpi: Dpi) {
    let rect = placement.rect;
    let x = placement.origin.x;
    let y = placement.origin.y;
    if let Some(fill) = placement.fill {
        fill_rect(
            raster,
            x,
            y,
            rect.width,
            rect.height,
            if fill.r < 128 { 0 } else { 255 },
        );
    }
    if let Some(stroke) = &placement.stroke {
        let thickness = stroke.width.dots(dpi).0.max(1);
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

fn draw_bitmap(raster: &mut Raster, placement: &ImagePlacement, prepared: &image::PreparedImage) {
    let rect = placement.rect;
    for y in 0..prepared.height as i32 {
        let row_start = y as usize * prepared.width as usize;
        let mut x = 0i32;
        while x < prepared.width as i32 {
            if !prepared.bits[row_start + x as usize] {
                x += 1;
                continue;
            }
            let start = x;
            while x < prepared.width as i32 && prepared.bits[row_start + x as usize] {
                x += 1;
            }
            fill_rect(raster, rect.x + start, rect.y + y, x - start, 1, 0);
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
    let x1 = (x.saturating_add(width)).max(0).min(raster.width as i32) as u32;
    let y1 = (y.saturating_add(height)).max(0).min(raster.height as i32) as u32;
    for row in y0..y1 {
        let start = row as usize * raster.width as usize;
        for column in x0..x1 {
            raster.data[start + column as usize] = value;
        }
    }
}

pub fn export_svg(document: &Document, options: &RenderOptions) -> Result<String> {
    let Built { layout, images } = build(document, options.dpi)?;
    let page = layout
        .pages
        .first()
        .ok_or_else(|| Error::Internal("no page".into()))?;
    let mut svg = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n",
        page.width.0, page.height.0, page.width.0, page.height.0
    );
    for (index, item) in page.items.iter().enumerate() {
        match item {
            LaidOutItem::Text(run) => svg.push_str(&svg_text(run)),
            LaidOutItem::Symbol(placement) => svg.push_str(&svg_symbol(placement)),
            LaidOutItem::Shape(placement) => {
                svg.push_str(&svg_shape(placement, options.dpi));
            }
            LaidOutItem::Image(placement) => {
                if let Some(prepared) = images.iter().find(|image| image.item == index) {
                    svg.push_str(&svg_bitmap(placement, prepared));
                }
            }
        }
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}

fn svg_text(run: &TextRun) -> String {
    let (width, height) = run_extent(run);
    if face::selected(&run.font) {
        let turn = match run.rotation {
            Rotation::None => String::new(),
            Rotation::R90 => format!(" translate({height},0) rotate(90)"),
            Rotation::R180 => format!(" translate({width},{height}) rotate(180)"),
            Rotation::R270 => format!(" translate(0,{width}) rotate(-90)"),
        };
        return format!(
            "<path transform=\"translate({},{}){turn}\" fill=\"{}\" d=\"{}\"/>\n",
            run.at.x,
            run.at.y,
            if run.color.r < 128 { "black" } else { "white" },
            face::svg_path(&run.text, run.size_px)
        );
    }
    let content = format!(
        "<text x=\"0\" y=\"{}\" font-family=\"monospace\" font-size=\"{}\">{}</text>\n",
        run.size_px,
        run.size_px,
        escape(&run.text)
    );
    match run.rotation {
        Rotation::None => format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"{}\">{}</text>\n",
            run.at.x,
            run.at.y.saturating_add(run.size_px as i32),
            run.size_px,
            escape(&run.text)
        ),
        Rotation::R90 => format!(
            "<g transform=\"translate({},{}) translate({},0) rotate(90)\">{}</g>\n",
            run.at.x, run.at.y, height, content
        ),
        Rotation::R180 => format!(
            "<g transform=\"translate({},{}) translate({},{}) rotate(180)\">{}</g>\n",
            run.at.x, run.at.y, width, height, content
        ),
        Rotation::R270 => format!(
            "<g transform=\"translate({},{}) translate(0,{}) rotate(-90)\">{}</g>\n",
            run.at.x, run.at.y, width, content
        ),
    }
}

fn svg_symbol(placement: &SymbolPlacement) -> String {
    let module = placement.module_size_px.max(1) as i32;
    let quiet = placement.symbol.quiet_zone.modules as i32 * module;
    let origin_x = placement.at.x + quiet;
    let origin_y = placement.at.y + quiet;
    let bar_height = placement.height_px.max(1) as i32;
    let grid = &placement.symbol.grid;
    let linear = !placement.symbol.symbology.is_two_dimensional();
    let mut out = String::new();
    let mut push = |x: i32, y: i32, width: i32, height: i32| {
        out.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\"/>\n"
        ));
    };
    if linear && grid.height == 1 {
        for x in 0..grid.width as i32 {
            if grid.get(x as u16, 0) {
                push(origin_x + x * module, origin_y, module, bar_height);
            }
        }
    } else if linear && grid.width == 1 {
        for y in 0..grid.height as i32 {
            if grid.get(0, y as u16) {
                push(origin_x, origin_y + y * module, bar_height, module);
            }
        }
    } else {
        for y in 0..grid.height as i32 {
            for x in 0..grid.width as i32 {
                if grid.get(x as u16, y as u16) {
                    push(origin_x + x * module, origin_y + y * module, module, module);
                }
            }
        }
    }
    out
}

fn svg_shape(placement: &ShapePlacement, dpi: Dpi) -> String {
    let x = placement.origin.x;
    let y = placement.origin.y;
    let width = placement.rect.width;
    let height = placement.rect.height;
    let fill = match placement.fill {
        Some(color) => format!("rgb({},{},{})", color.r, color.g, color.b),
        None => "none".to_string(),
    };
    let (stroke, stroke_width) = match &placement.stroke {
        Some(stroke) => (
            format!(
                "rgb({},{},{})",
                stroke.color.r, stroke.color.g, stroke.color.b
            ),
            stroke.width.dots(dpi).0.max(1),
        ),
        None => ("none".to_string(), 0),
    };
    match &placement.shape {
        Shape::Ellipse { .. } => format!(
            "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{stroke_width}\"/>\n",
            x + width / 2,
            y + height / 2,
            width / 2,
            height / 2
        ),
        Shape::Line { .. } => format!(
            "<line x1=\"{x}\" y1=\"{y}\" x2=\"{}\" y2=\"{}\" stroke=\"{stroke}\" stroke-width=\"{stroke_width}\"/>\n",
            x + width,
            y + height
        ),
        Shape::Rect { .. } => format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{stroke_width}\"/>\n"
        ),
    }
}

fn svg_bitmap(placement: &ImagePlacement, prepared: &image::PreparedImage) -> String {
    let rect = placement.rect;
    let mut out = String::new();
    for y in 0..prepared.height as i32 {
        let row_start = y as usize * prepared.width as usize;
        let mut x = 0i32;
        while x < prepared.width as i32 {
            if !prepared.bits[row_start + x as usize] {
                x += 1;
                continue;
            }
            let start = x;
            while x < prepared.width as i32 && prepared.bits[row_start + x as usize] {
                x += 1;
            }
            out.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"1\" fill=\"black\"/>\n",
                rect.x + start,
                rect.y + y,
                x - start
            ));
        }
    }
    out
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

#[cfg(test)]
mod tests {
    use super::*;
    use batchmark_contracts::label::{Color, Group, TableColumn, TableStyle};

    fn label_document(
        nodes: Vec<Node>,
        variables: Vec<batchmark_contracts::label::Variable>,
    ) -> Document {
        Document {
            schema: batchmark_contracts::SCHEMA_VERSION,
            id: "test".into(),
            name: "test".into(),
            label: LabelSpec {
                size: Size {
                    width: Microns::inch(4),
                    height: Microns::inch(6),
                },
                ..LabelSpec::default()
            },
            root: 0,
            nodes,
            variables,
            metadata: Default::default(),
        }
    }

    fn text_node(id: NodeId, text: &str, x: Microns, y: Microns) -> Node {
        let mut node = Node::new(
            id,
            NodeKind::Text(TextNode {
                text: Expr(text.into()),
                style: TextStyle::default(),
                align: Align::Left,
                vertical_align: Default::default(),
                wrap: Default::default(),
                overflow: Default::default(),
                max_lines: None,
                frame: None,
            }),
        );
        node.transform.translate = Point { x, y };
        node
    }

    fn item_origins(layout: &Layout) -> Vec<(i32, i32)> {
        layout.pages[0]
            .items
            .iter()
            .map(|item| match item {
                LaidOutItem::Text(run) => (run.at.x, run.at.y),
                other => {
                    let (x, y, _, _) = item_bounds(other);
                    (x, y)
                }
            })
            .collect()
    }

    #[test]
    fn repeat_lays_the_child_out_along_the_axis_with_the_gap() {
        let child = text_node(2, "X", Microns::ZERO, Microns::ZERO);
        let repeat = Node::new(
            1,
            NodeKind::Repeat(RepeatNode {
                count: Expr("${count}".into()),
                child: 2,
                direction: Axis::Horizontal,
                gap: Microns::mm(1),
            }),
        );
        let root = Node::new(0, NodeKind::Group(Group { children: vec![1] }));
        let document = label_document(
            vec![root, repeat, child],
            vec![batchmark_contracts::label::Variable {
                name: "count".into(),
                kind: batchmark_contracts::label::ValueKind::Number,
                default: Some(batchmark_contracts::label::Value::Number(3.0)),
            }],
        );
        let layout = layout(&document, &LayoutOptions::default()).expect("layout");
        let origins = item_origins(&layout);
        assert_eq!(origins.len(), 3);
        assert!(origins[0].0 < origins[1].0 && origins[1].0 < origins[2].0);
        let first = origins[1].0 - origins[0].0;
        let second = origins[2].0 - origins[1].0;
        assert!(
            (first - second).abs() <= 1,
            "uneven repeat steps: {first} vs {second}"
        );
    }

    #[test]
    fn repeat_rejects_a_non_integer_count_with_a_diagnostic() {
        let child = text_node(2, "X", Microns::ZERO, Microns::ZERO);
        let repeat = Node::new(
            1,
            NodeKind::Repeat(RepeatNode {
                count: Expr("${count}".into()),
                child: 2,
                direction: Axis::Vertical,
                gap: Microns::mm(1),
            }),
        );
        let root = Node::new(0, NodeKind::Group(Group { children: vec![1] }));
        let document = label_document(
            vec![root, repeat, child],
            vec![batchmark_contracts::label::Variable {
                name: "count".into(),
                kind: batchmark_contracts::label::ValueKind::Text,
                default: Some(batchmark_contracts::label::Value::Text("many".into())),
            }],
        );
        let layout = layout(&document, &LayoutOptions::default()).expect("layout");
        assert!(layout.pages[0].items.is_empty());
        assert!(layout
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "labeldoc.repeat.count"));
    }

    #[test]
    fn table_draws_header_and_rows_with_borders() {
        let table = Node::new(
            1,
            NodeKind::Table(TableNode {
                columns: vec![
                    TableColumn {
                        header: "SKU".into(),
                        field: Expr(String::new()),
                        width: Microns::mm(20),
                        align: Align::Left,
                    },
                    TableColumn {
                        header: "QTY".into(),
                        field: Expr(String::new()),
                        width: Microns::mm(10),
                        align: Align::Right,
                    },
                ],
                rows: Expr("${rows}".into()),
                style: TableStyle {
                    font: TextStyle {
                        size: Microns::mm(2),
                        ..TextStyle::default()
                    },
                    border: Some(batchmark_contracts::label::Stroke {
                        color: Color::BLACK,
                        width: Microns(300),
                    }),
                    row_height: Microns::mm(4),
                    padding: Microns::mm(1),
                    header_background: Some(Color {
                        r: 200,
                        g: 200,
                        b: 200,
                        a: 255,
                    }),
                },
                frame: Size {
                    width: Microns::mm(30),
                    height: Microns::mm(20),
                },
            }),
        );
        let root = Node::new(0, NodeKind::Group(Group { children: vec![1] }));
        let document = label_document(
            vec![root, table],
            vec![batchmark_contracts::label::Variable {
                name: "rows".into(),
                kind: batchmark_contracts::label::ValueKind::Text,
                default: Some(batchmark_contracts::label::Value::Text(
                    "A-1|2;B-2|10".into(),
                )),
            }],
        );
        let layout = layout(&document, &LayoutOptions::default()).expect("layout");
        let texts: Vec<&TextRun> = layout.pages[0]
            .items
            .iter()
            .filter_map(|item| match item {
                LaidOutItem::Text(run) => Some(run),
                _ => None,
            })
            .collect();
        assert_eq!(texts.len(), 6, "header + 2 data rows x 2 columns");
        assert!(texts.iter().any(|run| run.text == "SKU"));
        assert!(texts.iter().any(|run| run.text == "A-1"));
        assert!(texts.iter().any(|run| run.text == "10"));
        assert!(layout.pages[0]
            .items
            .iter()
            .any(|item| matches!(item, LaidOutItem::Shape(_))));
    }
}
