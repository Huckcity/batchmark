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
    let decoder = png::Decoder::new(Cursor::new(bytes));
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
            .map(|pixel| ((pixel[0] as u32 + pixel[1] as u32 + pixel[2] as u32) / 3) as u8)
            .collect(),
        png::ColorType::GrayscaleAlpha => buffer.chunks_exact(2).map(|pixel| pixel[0]).collect(),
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
}
