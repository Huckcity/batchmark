//! Advisory verification. **J5 is unjudged**; this reports optics-level metrics only and never
//! claims a certified grade.

use batchmark_contracts::render::{PixelFormat, Raster};
use batchmark_contracts::symbology::Symbology;
use batchmark_contracts::verify::{
    Defect, DefectKind, GradeMetric, GradeReport, GradeScore, MetricName, ADVISORY_ONLY,
};
use batchmark_contracts::{Error, Result, Severity, Verifier};

pub struct Engine;

impl Verifier for Engine {
    fn verify(&self, raster: &Raster, symbology: Symbology) -> Result<GradeReport> {
        verify(raster, symbology)
    }
}

pub fn verify(raster: &Raster, symbology: Symbology) -> Result<GradeReport> {
    if raster.format != PixelFormat::Gray8 {
        return Err(Error::Unsupported(
            "verification expects a Gray8 raster".into(),
        ));
    }
    if raster.data.is_empty() {
        return Err(Error::InvalidInput("empty raster".into()));
    }
    let min = *raster.data.iter().min().unwrap_or(&0);
    let max = *raster.data.iter().max().unwrap_or(&0);
    let dark = raster.data.iter().filter(|pixel| **pixel < 128).count() as f64;
    let total = raster.data.len() as f64;
    let ink_ratio = dark / total;
    let contrast = (max - min) as f64 / 255.0;

    let metrics = vec![
        GradeMetric {
            name: MetricName::SymbolContrast,
            score: GradeScore::new((contrast * 40.0).round() as u16),
            measured: contrast,
            unit: "ratio".into(),
        },
        GradeMetric {
            name: MetricName::MinimumReflectance,
            score: GradeScore::new((min as f64 / 255.0 * 40.0).round() as u16),
            measured: min as f64,
            unit: "level".into(),
        },
        GradeMetric {
            name: MetricName::Modulation,
            score: GradeScore::new((ink_ratio.min(1.0) * 40.0).round() as u16),
            measured: ink_ratio,
            unit: "ink-ratio".into(),
        },
    ];

    let mut defects = Vec::new();
    if contrast < 0.5 {
        defects.push(Defect {
            kind: DefectKind::Contrast,
            severity: Severity::Error,
            at: None,
            message: format!("contrast ratio {contrast:.2} is low"),
        });
    }
    if ink_ratio < 0.005 {
        defects.push(Defect {
            kind: DefectKind::Unreadable,
            severity: Severity::Error,
            at: None,
            message: "almost no ink in the raster".into(),
        });
    }

    Ok(GradeReport {
        symbology,
        overall: GradeScore::new((contrast * 40.0).round() as u16),
        metrics,
        defects,
        advisory: ADVISORY_ONLY,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use batchmark_contracts::render::PixelFormat;

    #[test]
    fn blank_and_inked_raster_differ() {
        let blank = Raster {
            width: 4,
            height: 4,
            format: PixelFormat::Gray8,
            data: vec![255; 16],
        };
        let inked = Raster {
            width: 4,
            height: 4,
            format: PixelFormat::Gray8,
            data: vec![
                255, 0, 255, 0, 0, 255, 0, 255, 255, 0, 255, 0, 0, 255, 0, 255,
            ],
        };
        let blank_report = verify(&blank, Symbology::Code128).unwrap();
        let inked_report = verify(&inked, Symbology::Code128).unwrap();
        assert!(inked_report.advisory);
        assert!(inked_report.overall > blank_report.overall);
        assert!(!inked_report
            .defects
            .iter()
            .any(|d| d.kind == DefectKind::Contrast));
    }
}
