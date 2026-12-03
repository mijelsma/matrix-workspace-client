use std::{io::Cursor, sync::Arc};

use gpui_kit::{BackgroundExecutor, RenderImage};
use image::{DynamicImage, Frame, ImageError, ImageFormat, ImageReader, Limits};
use matrix_workspace_core::PROFILE_PICTURE_EDGE;

pub(crate) const PREVIEW_DIMENSION_LIMIT: u32 = 2048;
const PREVIEW_DECODER_LIMIT: u64 = 32 * 1024 * 1024;

#[derive(Debug)]
pub(crate) enum RasterImageError {
    Unreadable,
    Unsupported,
    TooLarge,
    Invalid,
}

pub(crate) fn decode_raster(bytes: &[u8]) -> Result<DynamicImage, RasterImageError> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| RasterImageError::Unreadable)?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
    ) {
        return Err(RasterImageError::Unsupported);
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(PREVIEW_DIMENSION_LIMIT);
    limits.max_image_height = Some(PREVIEW_DIMENSION_LIMIT);
    limits.max_alloc = Some(PREVIEW_DECODER_LIMIT);
    reader.limits(limits);
    reader.decode().map_err(|error| {
        if matches!(error, ImageError::Limits(_)) {
            RasterImageError::TooLarge
        } else {
            RasterImageError::Invalid
        }
    })
}

pub(crate) fn render_raster(image: DynamicImage) -> Arc<RenderImage> {
    let mut rgba = image.into_rgba8();

    // GPUI's image atlas expects BGRA pixels.
    for pixel in rgba.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([Frame::new(rgba)]))
}

pub(crate) fn render_thumbnail(image: DynamicImage) -> Arc<RenderImage> {
    // Keep at most a 2× raster for the inline card; the dialog owns the full
    // decoded image and doesn't reuse this smaller copy.
    const THUMBNAIL_RASTER_LIMIT: u32 = 640;
    render_raster(image.thumbnail(THUMBNAIL_RASTER_LIMIT, THUMBNAIL_RASTER_LIMIT))
}

pub(crate) async fn decode_avatar(
    bytes: Vec<u8>,
    background: &BackgroundExecutor,
) -> Option<Arc<RenderImage>> {
    background
        .spawn(async move {
            let edge = u32::from(PROFILE_PICTURE_EDGE);
            decode_raster(&bytes)
                .ok()
                .map(|bitmap| render_raster(bitmap.thumbnail(edge, edge)))
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{
        ExtendedColorType, ImageEncoder as _,
        codecs::{jpeg::JpegEncoder, png::PngEncoder},
    };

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
        let image = render_raster(decode_raster(&png(1)).unwrap());
        assert_eq!(image.as_bytes(0), Some([2, 0, 255, 255].as_slice()));
        assert!(decode_raster(&png(PREVIEW_DIMENSION_LIMIT + 1)).is_err());
        assert!(decode_raster(b"<svg><rect/></svg>").is_err());
        assert!(decode_raster(b"\x89PNG\r\n\x1a\n").is_err());
    }

    #[test]
    fn scales_a_decoded_jpeg_without_cropping_its_aspect_ratio() {
        let mut jpeg = Vec::new();
        let pixels = [255, 0, 0].repeat(1_280 * 640);
        JpegEncoder::new(&mut jpeg)
            .encode(&pixels, 1_280, 640, ExtendedColorType::Rgb8)
            .unwrap();
        let thumbnail = render_thumbnail(decode_raster(&jpeg).unwrap());
        assert_eq!(
            (thumbnail.size(0).width.0, thumbnail.size(0).height.0),
            (640, 320)
        );
    }
}
