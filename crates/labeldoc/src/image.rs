//! Monochrome image preparation: fit a decoded PNG into a frame and reduce it to one bit per
//! pixel with a threshold or Floyd–Steinberg error diffusion.

use batchmark_contracts::label::{Dither, ImageFit};
use batchmark_contracts::render::Raster;

/// A prepared image, in device pixels, ready to blit at its layout rect.
pub struct PreparedImage {
    /// Index of the corresponding [`batchmark_contracts::render::ImagePlacement`] in the layout.
    pub item: usize,
    pub width: u32,
    pub height: u32,
    /// Row-major; `true` = black.
    pub bits: Vec<bool>,
}

/// A mono bitmap produced from a source raster before it is attached to a layout item.
pub struct Bitmap {
    pub offset_x: i32,
    pub offset_y: i32,
    pub width: u32,
    pub height: u32,
    pub bits: Vec<bool>,
}

/// Scale and threshold `source` into `frame_width` × `frame_height` device pixels.
pub fn prepare(
    source: &Raster,
    frame_width: i32,
    frame_height: i32,
    fit: ImageFit,
    dither: Dither,
) -> Option<Bitmap> {
    if source.width == 0
        || source.height == 0
        || frame_width <= 0
        || frame_height <= 0
        || source.data.len() < source.width as usize * source.height as usize
    {
        return None;
    }
    let source_width = source.width as f64;
    let source_height = source.height as f64;
    let frame_width_f = frame_width as f64;
    let frame_height_f = frame_height as f64;

    // Destination rectangle inside the frame, plus the source window it samples (in source pixels).
    let (offset_x, offset_y, width, height, sample_x, sample_y, sample_width, sample_height) =
        match fit {
            ImageFit::Stretch => (
                0,
                0,
                frame_width,
                frame_height,
                0.0,
                0.0,
                source_width,
                source_height,
            ),
            ImageFit::Contain => {
                let scale = (frame_width_f / source_width).min(frame_height_f / source_height);
                let width = (source_width * scale).round().max(1.0).min(frame_width_f);
                let height = (source_height * scale).round().max(1.0).min(frame_height_f);
                (
                    ((frame_width_f - width) / 2.0).round() as i32,
                    ((frame_height_f - height) / 2.0).round() as i32,
                    width as i32,
                    height as i32,
                    0.0,
                    0.0,
                    source_width,
                    source_height,
                )
            }
            ImageFit::Cover => {
                let scale = (frame_width_f / source_width).max(frame_height_f / source_height);
                let visible_width = (frame_width_f / scale).min(source_width);
                let visible_height = (frame_height_f / scale).min(source_height);
                (
                    0,
                    0,
                    frame_width,
                    frame_height,
                    (source_width - visible_width) / 2.0,
                    (source_height - visible_height) / 2.0,
                    visible_width,
                    visible_height,
                )
            }
            ImageFit::None => {
                let width = source.width.min(frame_width as u32);
                let height = source.height.min(frame_height as u32);
                (
                    0,
                    0,
                    width as i32,
                    height as i32,
                    0.0,
                    0.0,
                    width as f64,
                    height as f64,
                )
            }
        };

    let pixels = width as u64 * height as u64;
    if width <= 0 || height <= 0 || pixels > 16_000_000 {
        return None;
    }

    // Nearest-neighbour sampling keeps the bitmap deterministic and avoids inventing grey levels.
    let mut gray = vec![255i32; width as usize * height as usize];
    for y in 0..height {
        let source_y = sample_y + (y as f64 + 0.5) * sample_height / height as f64;
        let source_y = (source_y.floor() as u32).min(source.height - 1);
        for x in 0..width {
            let source_x = sample_x + (x as f64 + 0.5) * sample_width / width as f64;
            let source_x = (source_x.floor() as u32).min(source.width - 1);
            let index = source_y as usize * source.width as usize + source_x as usize;
            gray[y as usize * width as usize + x as usize] = source.data[index] as i32;
        }
    }

    let bits = match dither {
        Dither::FloydSteinberg => floyd_steinberg(&mut gray, width as usize, height as usize),
        Dither::None | Dither::Threshold => gray.iter().map(|value| *value < 128).collect(),
    };

    Some(Bitmap {
        offset_x,
        offset_y,
        width: width as u32,
        height: height as u32,
        bits,
    })
}

fn floyd_steinberg(gray: &mut [i32], width: usize, height: usize) -> Vec<bool> {
    let mut bits = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            let old = gray[index].clamp(0, 255);
            let dark = old < 128;
            bits[index] = dark;
            let new = if dark { 0 } else { 255 };
            let error = old - new;
            if x + 1 < width {
                gray[index + 1] += error * 7 / 16;
            }
            if y + 1 < height {
                let below = index + width;
                if x > 0 {
                    gray[below - 1] += error * 3 / 16;
                }
                gray[below] += error * 5 / 16;
                if x + 1 < width {
                    gray[below + 1] += error / 16;
                }
            }
        }
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;
    use batchmark_contracts::render::PixelFormat;

    fn raster(width: u32, height: u32, data: Vec<u8>) -> Raster {
        Raster {
            width,
            height,
            format: PixelFormat::Gray8,
            data,
        }
    }

    #[test]
    fn threshold_marks_dark_pixels_black() {
        let source = raster(2, 1, vec![0, 255]);
        let prepared =
            prepare(&source, 2, 1, ImageFit::Stretch, Dither::Threshold).expect("prepared");
        assert_eq!(prepared.bits, vec![true, false]);
    }

    #[test]
    fn contain_preserves_aspect_and_centres() {
        let source = raster(4, 2, vec![0; 8]);
        let prepared =
            prepare(&source, 8, 8, ImageFit::Contain, Dither::Threshold).expect("prepared");
        assert_eq!((prepared.width, prepared.height), (8, 4));
        assert_eq!((prepared.offset_x, prepared.offset_y), (0, 2));
        assert!(prepared.bits.iter().all(|bit| *bit));
    }

    #[test]
    fn floyd_steinberg_diffuses_a_mid_grey() {
        // A uniform 50% grey field must dither to a mix of black and white, not one flat tone.
        let source = raster(8, 8, vec![128; 64]);
        let prepared =
            prepare(&source, 8, 8, ImageFit::Stretch, Dither::FloydSteinberg).expect("prepared");
        let dark = prepared.bits.iter().filter(|bit| **bit).count();
        assert!(
            dark > 0 && dark < 64,
            "unexpected dither pattern: {dark}/64"
        );
    }
}
