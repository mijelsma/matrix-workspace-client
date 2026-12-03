use std::{io::Cursor, sync::Arc};

use gpui_kit::RenderImage;
use image::{Frame, ImageError, ImageFormat, ImageReader, Limits};

const PREVIEW_DIMENSION_LIMIT: u32 = 2048;
const PREVIEW_DECODER_LIMIT: u64 = 32 * 1024 * 1024;

pub(crate) fn decode_attachment_image(bytes: Vec<u8>) -> Result<Arc<RenderImage>, &'static str> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| "The image could not be read.")?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
    ) {
        return Err("Preview supports PNG, JPEG and WebP. You can still save the file.");
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(PREVIEW_DIMENSION_LIMIT);
    limits.max_image_height = Some(PREVIEW_DIMENSION_LIMIT);
    limits.max_alloc = Some(PREVIEW_DECODER_LIMIT);
    reader.limits(limits);
    let mut rgba = reader
        .decode()
        .map_err(|error| {
            if matches!(error, ImageError::Limits(_)) {
                "This image is too large to preview. You can still save the file."
            } else {
                "This image could not be decoded. You can still save the file."
            }
        })?
        .into_rgba8();

    // GPUI's image atlas expects BGRA pixels.
    for pixel in rgba.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new([Frame::new(rgba)])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ExtendedColorType, ImageEncoder as _, codecs::png::PngEncoder};

    #[test]
    fn limits_raster_dimensions_and_uses_bgra_pixels() {
        let png = |width: u32| {
            let mut output = Vec::new();
            let pixels = [255, 0, 2, 255].repeat(width as usize);
            PngEncoder::new(&mut output)
                .write_image(&pixels, width, 1, ExtendedColorType::Rgba8)
                .unwrap();
            output
        };
        let image = decode_attachment_image(png(1)).unwrap();
        assert_eq!(image.as_bytes(0), Some([2, 0, 255, 255].as_slice()));
        assert!(decode_attachment_image(png(PREVIEW_DIMENSION_LIMIT + 1)).is_err());
        assert!(decode_attachment_image(b"<svg><rect/></svg>".to_vec()).is_err());
        assert!(decode_attachment_image(b"\x89PNG\r\n\x1a\n".to_vec()).is_err());
    }
}
