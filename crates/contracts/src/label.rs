//! The label document IR (`LabelDoc`), shared by the designer, renderer, printer dialects and
//! importers.
//!
//! The document is an arena: `nodes[id]` is the node with `id`, and children reference ids. That
//! keeps editing, layout and serialization cheap and avoids ownership puzzles in WASM.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::symbology::{EccLevel, Symbology};
use crate::units::{Dpi, Margin, Microns, Point, Size};

pub type NodeId = u32;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub schema: u32,
    pub id: String,
    pub name: String,
    pub label: LabelSpec,
    pub root: NodeId,
    pub nodes: Vec<Node>,
    pub variables: Vec<Variable>,
    pub metadata: BTreeMap<String, String>,
}

impl Document {
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id as usize).filter(|node| node.id == id)
    }

    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(id as usize).filter(|node| node.id == id)
    }

    pub fn children_of(&self, id: NodeId) -> &[NodeId] {
        match self.node(id).map(|node| &node.kind) {
            Some(NodeKind::Group(group)) => &group.children,
            _ => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelSpec {
    pub size: Size,
    pub gap: Microns,
    pub margin: Margin,
    pub dpi: Dpi,
    pub orientation: Orientation,
    /// Copies printed per data row.
    pub copies: u16,
}

impl Default for LabelSpec {
    fn default() -> Self {
        Self {
            size: Size {
                width: Microns::inch(4),
                height: Microns::inch(6),
            },
            gap: Microns::mm(3),
            margin: Margin::ZERO,
            dpi: Dpi::DPI_203,
            orientation: Orientation::Portrait,
            copies: 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orientation {
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub name: Option<String>,
    pub kind: NodeKind,
    pub transform: Transform,
    pub visible: bool,
    pub locked: bool,
}

impl Node {
    pub fn new(id: NodeId, kind: NodeKind) -> Self {
        Self {
            id,
            name: None,
            kind,
            transform: Transform::default(),
            visible: true,
            locked: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    Group(Group),
    Text(TextNode),
    Barcode(BarcodeNode),
    Shape(ShapeNode),
    Image(ImageNode),
    Table(TableNode),
    Repeat(RepeatNode),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Group {
    pub children: Vec<NodeId>,
}

/// A template expression. `${variable}` interpolation plus the filter set the labeldoc crate
/// defines; stored as source text so the designer can round-trip it losslessly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Expr(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextNode {
    pub text: Expr,
    pub style: TextStyle,
    pub align: Align,
    pub vertical_align: VerticalAlign,
    pub wrap: WrapMode,
    pub overflow: Overflow,
    pub max_lines: Option<u16>,
    /// Fixed box; `None` means the text is laid out at its natural size from the transform origin.
    pub frame: Option<Size>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextStyle {
    pub font: FontRef,
    pub size: Microns,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub color: Color,
    pub letter_spacing: Microns,
    /// Line height as thousandths of the font size (1200 = 1.2em). Integer to keep the IR exact.
    pub line_height_milli: u16,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font: FontRef::Builtin(BuiltinFont::A),
            size: Microns::mm(3),
            bold: false,
            italic: false,
            underline: false,
            color: Color::BLACK,
            letter_spacing: Microns::ZERO,
            line_height_milli: 1_200,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuiltinFont {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    Zero,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontRef {
    Builtin(BuiltinFont),
    File(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const BLACK: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarcodeNode {
    pub symbology: Symbology,
    pub data: Expr,
    pub gs1: bool,
    pub ecc: Option<EccLevel>,
    pub module_size: Microns,
    pub height: Microns,
    pub rotation: Rotation,
    pub human_readable: HriOptions,
    pub quiet_zone_modules: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HriOptions {
    pub show: bool,
    pub font: FontRef,
    pub size: Microns,
    pub position: HriPosition,
    pub include_check_digit: bool,
}

impl Default for HriOptions {
    fn default() -> Self {
        Self {
            show: true,
            font: FontRef::Builtin(BuiltinFont::A),
            size: Microns::mm(2),
            position: HriPosition::Below,
            include_check_digit: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HriPosition {
    Above,
    Below,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeNode {
    pub shape: Shape,
    pub stroke: Option<Stroke>,
    pub fill: Option<Color>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shape {
    Rect { size: Size, corner_radius: Microns },
    Ellipse { size: Size },
    Line { to: Point },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stroke {
    pub color: Color,
    pub width: Microns,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageNode {
    pub source: ImageSource,
    pub fit: ImageFit,
    pub dither: Dither,
    pub frame: Size,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageSource {
    File(PathBuf),
    Embedded(Vec<u8>),
    Url(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageFit {
    Contain,
    Cover,
    Stretch,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dither {
    None,
    Threshold,
    FloydSteinberg,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableNode {
    pub columns: Vec<TableColumn>,
    /// Expression that yields the rows, e.g. `${order.lines}`.
    pub rows: Expr,
    pub style: TableStyle,
    pub frame: Size,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableColumn {
    pub header: String,
    pub field: Expr,
    /// Width in micrometres; the last column may absorb the remainder.
    pub width: Microns,
    pub align: Align,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableStyle {
    pub font: TextStyle,
    pub border: Option<Stroke>,
    pub row_height: Microns,
    pub padding: Microns,
    pub header_background: Option<Color>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepeatNode {
    pub count: Expr,
    pub child: NodeId,
    pub direction: Axis,
    pub gap: Microns,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Transform {
    pub translate: Point,
    pub rotate: Rotation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Rotation {
    #[default]
    None,
    R90,
    R180,
    R270,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum VerticalAlign {
    #[default]
    Top,
    Middle,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WrapMode {
    #[default]
    Word,
    Character,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Overflow {
    #[default]
    Clip,
    Shrink,
    Visible,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Variable {
    pub name: String,
    pub kind: ValueKind,
    pub default: Option<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueKind {
    Text,
    Number,
    Date,
    Bool,
    Any,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Text(String),
    Number(f64),
    Date(String),
    Bool(bool),
}

impl Value {
    pub fn as_text(&self) -> String {
        match self {
            Value::Text(value) => value.clone(),
            Value::Number(value) => value.to_string(),
            Value::Date(value) => value.clone(),
            Value::Bool(value) => value.to_string(),
        }
    }
}
