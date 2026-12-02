//! Gray8 PNG input/output.

use std::io::Cursor;

use batchmark_contracts::render::{PixelFormat, Raster};
use batchmark_contracts::{Error, Result};

fn png_error(error: impl std::fmt::Display) -> Error {
    Error::Io(error.to_string())
}

pub fn encode(raster: &Raster) -> Result<Vec<u8>> {
    if raster.format != PixelFormat::Gray8 {
        return Err(Error::Unsupported(
            "PNG output currently expects Gray8 rasters".into(),
        ));
    }
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, raster.width, raster.height);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(png_error)?;
        writer.write_image_data(&raster.data).map_err(png_error)?;
    }
    Ok(out)
}

pub fn decode(bytes: &[u8]) -> Result<Raster> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    // Expand palettes and sub-8-bit greys, and reduce 16-bit channels to 8 bits, so the
    // conversion below only sees the four straightforward colour types.
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(png_error)?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer).map_err(png_error)?;
    buffer.truncate(info.buffer_size());
    let width = info.width;
    let height = info.height;
    let data = match info.color_type {
        png::ColorType::Grayscale => buffer,
        png::ColorType::Rgb => buffer
            .chunks_exact(3)
            .map(|pixel| ((pixel[0] as u32 + pixel[1] as u32 + pixel[2] as u32) / 3) as u8)
            .collect(),
        png::ColorType::Rgba => buffer
            .chunks_exact(4)
            .map(|pixel| {
                let gray = (pixel[0] as u32 + pixel[1] as u32 + pixel[2] as u32) / 3;
                blend_on_white(gray, pixel[3])
            })
            .collect(),
        png::ColorType::GrayscaleAlpha => buffer
            .chunks_exact(2)
            .map(|pixel| blend_on_white(pixel[0] as u32, pixel[1]))
            .collect(),
        other => {
            return Err(Error::Unsupported(format!(
                "PNG colour type {other:?} is not supported"
            )))
        }
    };
    Ok(Raster {
        width,
        height,
        format: PixelFormat::Gray8,
        data,
    })
}

fn blend_on_white(gray: u32, alpha: u8) -> u8 {
    let alpha = alpha as u32;
    ((gray * alpha + 255 * (255 - alpha)) / 255) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let raster = Raster {
            width: 4,
            height: 3,
            format: PixelFormat::Gray8,
            data: vec![0, 64, 128, 255, 1, 2, 3, 4, 5, 6, 7, 8],
        };
        let encoded = encode(&raster).expect("encode");
        let decoded = decode(&encoded).expect("decode");
        assert_eq!(decoded.width, 4);
        assert_eq!(decoded.height, 3);
        assert_eq!(decoded.data, raster.data);
    }

    #[test]
    fn transparent_pixels_composite_onto_white() {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, 2, 1);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().expect("header");
            writer
                .write_image_data(&[0, 0, 0, 0, 0, 0, 0, 255])
                .expect("data");
        }
        let decoded = decode(&out).expect("decode");
        assert_eq!(decoded.data, vec![255, 0]);
    }
}
