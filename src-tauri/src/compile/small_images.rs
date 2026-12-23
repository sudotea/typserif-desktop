use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

const MAX_EDGE_PIXELS: u32 = 640;

pub struct SmallImage {
    pub mime_type: &'static str,
    pub bytes: Vec<u8>,
}

fn encoded(image: DynamicImage) -> Option<SmallImage> {
    let mut bytes = Cursor::new(Vec::new());
    let mime_type = if image.color().has_alpha() {
        image.write_to(&mut bytes, ImageFormat::Png).ok()?;
        "image/png"
    } else {
        DynamicImage::ImageRgb8(image.into_rgb8()).write_to(&mut bytes, ImageFormat::Jpeg).ok()?;
        "image/jpeg"
    };
    Some(SmallImage { mime_type, bytes: bytes.into_inner() })
}

pub fn smaller_image(original: &[u8]) -> Option<SmallImage> {
    let reader = ImageReader::new(Cursor::new(original)).with_guessed_format().ok()?;
    if !matches!(reader.format()?, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP) {
        return None;
    }
    let mut decoder = reader.into_decoder().ok()?;
    let (width, height) = decoder.dimensions();
    if width.max(height) <= MAX_EDGE_PIXELS {
        return None;
    }
    let orientation = decoder.orientation().ok()?;
    let mut image = DynamicImage::from_decoder(decoder).ok()?.thumbnail(MAX_EDGE_PIXELS, MAX_EDGE_PIXELS);
    image.apply_orientation(orientation);
    encoded(image).filter(|small| small.bytes.len() < original.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        let pixels = image::RgbImage::from_fn(width, height, |x, y| image::Rgb([(x * 7) as u8, (y * 13) as u8, (x * y) as u8]));
        DynamicImage::ImageRgb8(pixels).write_to(&mut bytes, ImageFormat::Png).expect("the image is written");
        bytes.into_inner()
    }

    #[test]
    fn large_images_shrink_and_keep_their_shape() {
        let small = smaller_image(&png(1600, 800)).expect("a large image gets smaller");
        let decoded = image::load_from_memory(&small.bytes).expect("the small image opens");
        assert_eq!((decoded.width(), decoded.height()), (640, 320));
    }

    #[test]
    fn small_and_unknown_images_stay_as_they_are() {
        assert!(smaller_image(&png(200, 100)).is_none());
        assert!(smaller_image(b"<svg/>").is_none());
    }
}
