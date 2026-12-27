//! Print runs: many labels in, one PDF or one ZPL file out.
//!
//! The run enforces what a licence unlocks, so every front end applies the same limits, and it
//! refuses a label whose barcode is missing or runs off the stock rather than printing it.

mod pdf;

use batchmark_contracts::label::Document;
use batchmark_contracts::render::{LaidOutItem, LayoutOptions, PixelFormat, Raster, RenderOptions};
use batchmark_contracts::symbology::Symbology;
use batchmark_contracts::Severity;
use batchmark_licence::Claims;

/// Labels in one run without a licence.
pub const FREE_LABELS: u32 = 3;

/// Barcode formats anyone may print.
pub const FREE_FORMATS: &[Symbology] = &[
    Symbology::Code128,
    Symbology::Gs1_128,
    Symbology::Qr,
    Symbology::DataMatrix,
];

/// Pages in one PDF. Readers and print queues slow down well before this.
pub const MAX_PDF_PAGES: u32 = 5_000;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BatchError {
    #[error("Without a licence key you can export {FREE_LABELS} labels at a time.")]
    FreeLimit,
    #[error("{0} barcodes need a Batchmark Pro licence key.")]
    ProFormat(&'static str),
    #[error("A PDF can hold {MAX_PDF_PAGES} labels. Export the rest as a second file, or use the ZPL file.")]
    TooManyPages,
    #[error("This label has no barcode on it.")]
    NoBarcode,
    #[error("The barcode is too wide for this label size.")]
    BarcodeTooWide,
    #[error("The barcode is too tall for this label size.")]
    BarcodeTooTall,
    #[error("{0}")]
    Layout(String),
}

/// Which file a run produces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// One label on each page, at the size of the label stock.
    Pdf,
    /// One ZPL label for each row, with the number of copies in `^PQ`.
    Zpl,
}

enum Output {
    Pdf(pdf::Pdf),
    Zpl(String),
}

/// One print run.
pub struct Run {
    licensed: bool,
    labels: u32,
    output: Output,
}

impl Run {
    pub fn new(format: Format, licence: Option<&Claims>) -> Self {
        Self {
            licensed: licence.is_some(),
            labels: 0,
            output: match format {
                Format::Pdf => Output::Pdf(pdf::Pdf::default()),
                Format::Zpl => Output::Zpl(String::new()),
            },
        }
    }

    /// Labels added so far, counting copies.
    pub fn labels(&self) -> u32 {
        self.labels
    }

    /// Add one label, printed `copies` times. Nothing is added when it returns an error.
    pub fn add(&mut self, document: &Document, copies: u32) -> Result<(), BatchError> {
        let labels = self.labels.saturating_add(copies);
        if !self.licensed && labels > FREE_LABELS {
            return Err(BatchError::FreeLimit);
        }
        if matches!(self.output, Output::Pdf(_)) && labels > MAX_PDF_PAGES {
            return Err(BatchError::TooManyPages);
        }
        let formats = check(document)?;
        if !self.licensed {
            if let Some(format) = formats.iter().find(|f| !FREE_FORMATS.contains(f)) {
                return Err(BatchError::ProFormat(format.name()));
            }
        }
        if copies == 0 {
            return Ok(());
        }
        let raster = batchmark_labeldoc::render_one(
            document,
            &RenderOptions {
                dpi: document.label.dpi,
                ..RenderOptions::default()
            },
        )
        .map_err(|error| BatchError::Layout(error.to_string()))?;
        match &mut self.output {
            Output::Pdf(pdf) => pdf.add(&raster, document.label.size, document.label.dpi, copies),
            Output::Zpl(zpl) => zpl.push_str(&batchmark_zpl::graphic::label(&raster, copies)),
        }
        self.labels = labels;
        Ok(())
    }

    /// The finished file.
    pub fn finish(&self) -> Vec<u8> {
        match &self.output {
            Output::Pdf(pdf) => pdf.finish(),
            Output::Zpl(zpl) => zpl.clone().into_bytes(),
        }
    }
}

/// The barcode formats on a label, or the reason it must not be printed.
pub fn check(document: &Document) -> Result<Vec<Symbology>, BatchError> {
    let layout = batchmark_labeldoc::layout(
        document,
        &LayoutOptions {
            dpi: document.label.dpi,
            data_row: None,
        },
    )
    .map_err(|error| BatchError::Layout(error.to_string()))?;
    if let Some(problem) = layout
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return Err(BatchError::Layout(problem.message.clone()));
    }
    let mut formats = Vec::new();
    for page in &layout.pages {
        for item in &page.items {
            let LaidOutItem::Symbol(placement) = item else {
                continue;
            };
            let (mut x, mut y, mut width, mut height) =
                batchmark_labeldoc::symbol_bounds(placement);
            // Bars need clear space before and after them, not above and below.
            let quiet =
                i32::from(placement.symbol.quiet_zone.modules) * placement.module_size_px as i32;
            if !placement.symbol.symbology.is_two_dimensional() {
                if placement.symbol.grid.height == 1 {
                    y += quiet;
                    height -= quiet * 2;
                } else {
                    x += quiet;
                    width -= quiet * 2;
                }
            }
            if x < 0 || x + width > page.width.0 {
                return Err(BatchError::BarcodeTooWide);
            }
            if y < 0 || y + height > page.height.0 {
                return Err(BatchError::BarcodeTooTall);
            }
            formats.push(placement.symbol.symbology);
        }
    }
    if formats.is_empty() {
        return Err(BatchError::NoBarcode);
    }
    Ok(formats)
}

fn is_dark(raster: &Raster, x: usize, y: usize) -> bool {
    let row = y * raster.stride();
    match raster.format {
        PixelFormat::Gray8 => raster.data[row + x] < 128,
        PixelFormat::Bilevel => raster.data[row + x / 8] & (0x80 >> (x % 8)) != 0,
        PixelFormat::Rgba8 => raster.data[row + x * 4] < 128,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use batchmark_contracts::units::{Dpi, Microns, Size};

    fn label(symbology: Symbology, data: &str) -> Document {
        let mut document = batchmark_labeldoc::single_barcode_document(
            symbology,
            data,
            Microns(376),
            Microns::mm(20),
            Dpi::DPI_203,
        );
        document.label.size = Size {
            width: Microns::mm(100),
            height: Microns::mm(50),
        };
        document
    }

    fn licence() -> Claims {
        Claims::new("pro", "buyer@example.com", "local", 0, None)
    }

    fn text(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }

    #[test]
    fn a_licensed_pdf_has_one_page_for_each_label_at_the_stock_size() {
        let mut run = Run::new(Format::Pdf, Some(&licence()));
        run.add(&label(Symbology::Code128, "CASE-1"), 2).unwrap();
        run.add(&label(Symbology::Ean13, "5012345678900"), 5)
            .unwrap();
        assert_eq!(run.labels(), 7);
        let pdf = text(&run.finish());
        assert_eq!(pdf.matches("/Type /Page ").count(), 7);
        assert_eq!(pdf.matches("/Subtype /Image").count(), 2);
        // 100 x 50 mm in points.
        assert_eq!(pdf.matches("/MediaBox [0 0 283.4646 141.7323]").count(), 7);
        assert!(pdf.contains("/PrintScaling /None"));
    }

    #[test]
    fn every_pdf_object_is_where_the_table_says() {
        let mut run = Run::new(Format::Pdf, Some(&licence()));
        run.add(&label(Symbology::Code128, "CASE-1"), 2).unwrap();
        let bytes = run.finish();
        let pdf = text(&bytes);
        let table = pdf.rfind("xref\n0 ").unwrap();
        let tail = &bytes[bytes.len() - (pdf.len() - table)..];
        let tail = std::str::from_utf8(tail).unwrap();
        for (index, line) in tail
            .lines()
            .skip(3)
            .take_while(|line| line.ends_with("n "))
            .enumerate()
        {
            let at: usize = line[..10].parse().unwrap();
            let expected = format!("{} 0 obj", index + 1);
            assert!(bytes[at..].starts_with(expected.as_bytes()), "{line}");
        }
    }

    #[test]
    fn a_zpl_run_is_one_file_with_the_copies_of_each_row() {
        let mut run = Run::new(Format::Zpl, Some(&licence()));
        run.add(&label(Symbology::Code128, "CASE-1"), 12).unwrap();
        run.add(&label(Symbology::Code128, "CASE-2"), 1).unwrap();
        let zpl = text(&run.finish());
        assert_eq!(zpl.matches("^XA").count(), 2);
        assert_eq!(zpl.matches("^XZ").count(), 2);
        assert!(zpl.contains("^PQ12\n"));
        assert_eq!(run.labels(), 13);
    }

    #[test]
    fn without_a_licence_a_run_stops_at_the_free_limit() {
        let mut run = Run::new(Format::Zpl, None);
        for _ in 0..FREE_LABELS {
            run.add(&label(Symbology::Code128, "CASE-1"), 1).unwrap();
        }
        assert_eq!(
            run.add(&label(Symbology::Code128, "CASE-1"), 1),
            Err(BatchError::FreeLimit)
        );
        assert_eq!(run.labels(), FREE_LABELS);
        let mut copies = Run::new(Format::Pdf, None);
        assert_eq!(
            copies.add(&label(Symbology::Code128, "CASE-1"), FREE_LABELS + 1),
            Err(BatchError::FreeLimit)
        );
    }

    #[test]
    fn the_other_formats_need_a_licence() {
        let ean = label(Symbology::Ean13, "5012345678900");
        assert_eq!(
            Run::new(Format::Pdf, None).add(&ean, 1),
            Err(BatchError::ProFormat("ean-13"))
        );
        assert!(Run::new(Format::Pdf, Some(&licence())).add(&ean, 1).is_ok());
    }

    #[test]
    fn a_barcode_that_does_not_fit_is_refused() {
        let mut run = Run::new(Format::Pdf, Some(&licence()));
        let wide = label(
            Symbology::Code128,
            "A VERY LONG CODE THAT RUNS OFF THE LABEL",
        );
        assert_eq!(run.add(&wide, 1), Err(BatchError::BarcodeTooWide));
        let mut tall = label(Symbology::Code128, "CASE-1");
        tall.label.size.height = Microns::mm(20);
        assert_eq!(run.add(&tall, 1), Err(BatchError::BarcodeTooTall));
        assert!(matches!(
            run.add(&label(Symbology::Ean13, "5012345678901"), 1),
            Err(BatchError::Layout(_))
        ));
        assert_eq!(run.labels(), 0);
    }

    #[test]
    fn a_pdf_stops_at_the_page_limit() {
        let mut run = Run::new(Format::Pdf, Some(&licence()));
        assert_eq!(
            run.add(&label(Symbology::Code128, "CASE-1"), MAX_PDF_PAGES + 1),
            Err(BatchError::TooManyPages)
        );
    }
}
