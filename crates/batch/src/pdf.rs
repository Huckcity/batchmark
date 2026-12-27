//! A PDF with one label on each page, at the label's own size.
//!
//! Each label is a one-bit picture at the printer's resolution, placed so that one dot in the
//! picture is one dot on paper. The page is the exact size of the label stock, and the file asks
//! the reader not to scale it.

use batchmark_contracts::render::Raster;
use batchmark_contracts::units::{Dpi, Size};

use crate::is_dark;

const POINTS_PER_INCH: f64 = 72.0;
const POINTS_PER_MICRON: f64 = POINTS_PER_INCH / 25_400.0;

/// Objects 1 to 3 are the catalogue, the page tree and the document information.
const RESERVED: usize = 3;

#[derive(Default)]
pub struct Pdf {
    body: Vec<u8>,
    /// Byte offset in `body` of each object after the reserved three.
    offsets: Vec<usize>,
    pages: Vec<usize>,
}

impl Pdf {
    /// Add `copies` identical pages. The picture is stored once however many copies are asked for.
    pub fn add(&mut self, raster: &Raster, size: Size, dpi: Dpi, copies: u32) {
        let width = size.width.0 as f64 * POINTS_PER_MICRON;
        let height = size.height.0 as f64 * POINTS_PER_MICRON;
        let scale = POINTS_PER_INCH / f64::from(dpi.0.max(1));
        let image_width = f64::from(raster.width) * scale;
        let image_height = f64::from(raster.height) * scale;

        let picture = self.stream(
            &format!(
                "/Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceGray /BitsPerComponent 1 /Filter /FlateDecode",
                raster.width, raster.height
            ),
            &miniz_oxide::deflate::compress_to_vec_zlib(&bits(raster), 6),
        );
        let content = self.stream(
            "",
            format!(
                "q {image_width:.4} 0 0 {image_height:.4} 0 {:.4} cm /L Do Q",
                height - image_height
            )
            .as_bytes(),
        );
        for _ in 0..copies {
            let page = self.object(
                format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width:.4} {height:.4}] /Resources << /XObject << /L {picture} 0 R >> >> /Contents {content} 0 R >>"
                )
                .as_bytes(),
            );
            self.pages.push(page);
        }
    }

    pub fn finish(&self) -> Vec<u8> {
        let mut out = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec();
        let mut offsets = Vec::with_capacity(RESERVED + self.offsets.len());
        let kids: Vec<String> = self
            .pages
            .iter()
            .map(|page| format!("{page} 0 R"))
            .collect();
        for (index, body) in [
            "<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /PrintScaling /None /PickTrayByPDFSize true >> >>".to_string(),
            format!("<< /Type /Pages /Count {} /Kids [{}] >>", kids.len(), kids.join(" ")),
            "<< /Title (Labels) /Producer (Batchmark) >>".to_string(),
        ]
        .iter()
        .enumerate()
        {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{body}\nendobj\n", index + 1).as_bytes());
        }
        let start = out.len();
        offsets.extend(self.offsets.iter().map(|offset| start + offset));
        out.extend_from_slice(&self.body);

        let table = out.len();
        out.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes(),
        );
        for offset in &offsets {
            out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{table}\n%%EOF\n",
                offsets.len() + 1
            )
            .as_bytes(),
        );
        out
    }

    fn object(&mut self, content: &[u8]) -> usize {
        let number = RESERVED + self.offsets.len() + 1;
        self.offsets.push(self.body.len());
        self.body
            .extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        self.body.extend_from_slice(content);
        self.body.extend_from_slice(b"\nendobj\n");
        number
    }

    fn stream(&mut self, entries: &str, data: &[u8]) -> usize {
        let mut content = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
        content.extend_from_slice(data);
        content.extend_from_slice(b"\nendstream");
        self.object(&content)
    }
}

/// One bit per dot, rows byte-aligned, 1 for white: what a `DeviceGray` picture expects.
fn bits(raster: &Raster) -> Vec<u8> {
    let (width, height) = (raster.width as usize, raster.height as usize);
    let stride = width.div_ceil(8);
    let mut out = vec![0xffu8; stride * height];
    for y in 0..height {
        for x in 0..width {
            if is_dark(raster, x, y) {
                out[y * stride + x / 8] &= !(0x80 >> (x % 8));
            }
        }
    }
    out
}
