//! Viewable JPEGs and camera metadata derived from RAW Photos.
//!
//! Each Photo gets two cached JPEGs built from the preview embedded in its RAW file: a small
//! thumbnail for the gallery and a large preview for the single-photo viewer. The RAW file itself
//! is only ever read.

use image::codecs::jpeg::JpegEncoder;
use image::DynamicImage;
use rawler::decoders::RawDecodeParams;
use rawler::formats::tiff::Rational;
use rawler::rawsource::RawSource;
use serde::Serialize;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

/// Longest edge of a gallery thumbnail, in pixels.
const THUMBNAIL_EDGE: u32 = 512;

/// Where the cached JPEGs of one Photo live on disk.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoImages {
    pub thumbnail: PathBuf,
    pub preview: PathBuf,
}

/// Camera settings of a Photo, formatted for display. Missing values are `None`.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoMetadata {
    pub camera: Option<String>,
    pub lens: Option<String>,
    pub focal_length: Option<String>,
    pub aperture: Option<String>,
    pub shutter: Option<String>,
    pub iso: Option<String>,
    pub taken_at: Option<String>,
}

/// Returns the cached thumbnail and preview of a Photo, creating them from `raw_path` when missing.
pub fn ensure(cache_dir: &Path, photo_id: i64, raw_path: &Path) -> Result<PhotoImages, String> {
    let images = PhotoImages {
        thumbnail: cache_dir.join("thumbnails").join(format!("{photo_id}.jpg")),
        preview: cache_dir.join("previews").join(format!("{photo_id}.jpg")),
    };
    if images.thumbnail.exists() && images.preview.exists() {
        return Ok(images);
    }

    let preview = oriented_preview(raw_path)?;
    write_jpeg(&preview, &images.preview, 88)?;
    write_jpeg(&preview.thumbnail(THUMBNAIL_EDGE, THUMBNAIL_EDGE), &images.thumbnail, 80)?;
    Ok(images)
}

/// The embedded preview of a RAW file, turned upright according to its EXIF orientation.
fn oriented_preview(raw_path: &Path) -> Result<DynamicImage, String> {
    let source = RawSource::new(raw_path).map_err(|e| format!("{}: {e}", raw_path.display()))?;
    let decoder = rawler::get_decoder(&source).map_err(|e| e.to_string())?;
    let params = RawDecodeParams::default();
    let preview = match decoder.preview_image(&source, &params).map_err(|e| e.to_string())? {
        Some(preview) => preview,
        None => rawler::analyze::extract_preview_pixels(raw_path, &params).map_err(|e| e.to_string())?,
    };
    let orientation = decoder
        .raw_metadata(&source, &params)
        .ok()
        .and_then(|metadata| metadata.exif.orientation);
    Ok(apply_orientation(preview, orientation))
}

/// Qualities tried, best first, when fitting a full-resolution JPEG into a size limit.
const EXPORT_QUALITIES: [u8; 5] = [95, 92, 90, 85, 80];
/// Quality used once only shrinking the picture can meet the size limit.
const EXPORT_FALLBACK_QUALITY: u8 = 85;

/// Develops the full RAW image, upright, and encodes it as the best JPEG no larger than `max_bytes`:
/// full resolution at the highest quality that fits, else progressively smaller at a fixed quality.
pub fn export_jpeg(raw_path: &Path, max_bytes: usize) -> Result<Vec<u8>, String> {
    let params = RawDecodeParams::default();
    let developed = rawler::analyze::extract_full_pixels(raw_path, &params)
        .map_err(|e| format!("{}: {e}", raw_path.display()))?;
    let orientation = RawSource::new(raw_path)
        .ok()
        .and_then(|source| rawler::get_decoder(&source).ok()?.raw_metadata(&source, &params).ok())
        .and_then(|metadata| metadata.exif.orientation);
    fit_jpeg(&apply_orientation(developed, orientation), max_bytes)
}

fn fit_jpeg(image: &DynamicImage, max_bytes: usize) -> Result<Vec<u8>, String> {
    let rgb = image.to_rgb8();
    for quality in EXPORT_QUALITIES {
        let encoded = encode_jpeg(&rgb, quality)?;
        if encoded.len() <= max_bytes {
            return Ok(encoded);
        }
    }
    let mut scale = 0.85;
    loop {
        let (width, height) = ((image.width() as f64 * scale) as u32, (image.height() as f64 * scale) as u32);
        let encoded = encode_jpeg(&image.resize(width, height, image::imageops::FilterType::Lanczos3).to_rgb8(), EXPORT_FALLBACK_QUALITY)?;
        if encoded.len() <= max_bytes || width < 64 {
            return Ok(encoded);
        }
        scale *= 0.85;
    }
}

fn encode_jpeg(rgb: &image::RgbImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut encoded = Vec::new();
    JpegEncoder::new_with_quality(&mut encoded, quality).encode_image(rgb).map_err(|e| e.to_string())?;
    Ok(encoded)
}

/// Rotates or flips `image` so that an EXIF-oriented picture displays upright.
fn apply_orientation(image: DynamicImage, orientation: Option<u16>) -> DynamicImage {
    match orientation {
        Some(2) => image.fliph(),
        Some(3) => image.rotate180(),
        Some(4) => image.flipv(),
        Some(5) => image.rotate90().fliph(),
        Some(6) => image.rotate90(),
        Some(7) => image.rotate270().fliph(),
        Some(8) => image.rotate270(),
        _ => image,
    }
}

/// Writes `image` as a JPEG next to its final path, then moves it into place, so a reader never
/// sees a half-written file.
fn write_jpeg(image: &DynamicImage, path: &Path, quality: u8) -> Result<(), String> {
    let dir = path.parent().expect("cache files live in a directory");
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let partial = path.with_extension("partial");
    let file = File::create(&partial).map_err(|e| e.to_string())?;
    JpegEncoder::new_with_quality(BufWriter::new(file), quality)
        .encode_image(&image.to_rgb8())
        .map_err(|e| e.to_string())?;
    std::fs::rename(&partial, path).map_err(|e| e.to_string())
}

/// Reads camera settings from a RAW file's EXIF data.
pub fn metadata(raw_path: &Path) -> Result<PhotoMetadata, String> {
    let source = RawSource::new(raw_path).map_err(|e| format!("{}: {e}", raw_path.display()))?;
    let decoder = rawler::get_decoder(&source).map_err(|e| e.to_string())?;
    let raw = decoder
        .raw_metadata(&source, &RawDecodeParams::default())
        .map_err(|e| e.to_string())?;
    let exif = raw.exif;
    let camera = format!("{} {}", raw.make, raw.model).trim().to_owned();
    Ok(PhotoMetadata {
        camera: (!camera.is_empty()).then_some(camera),
        lens: exif.lens_model,
        focal_length: exif.focal_length.map(|f| format!("{}mm", round(ratio(f), 0))),
        aperture: exif.fnumber.map(|f| format!("ƒ/{}", round(ratio(f), 1))),
        shutter: exif.exposure_time.map(format_shutter),
        iso: exif
            .iso_speed_ratings
            .map(u32::from)
            .or(exif.iso_speed)
            .or(exif.recommended_exposure_index)
            .map(|iso| format!("ISO {iso}")),
        taken_at: exif.date_time_original,
    })
}

fn ratio(value: Rational) -> f64 {
    if value.d == 0 { 0.0 } else { f64::from(value.n) / f64::from(value.d) }
}

/// Formats a number with at most `decimals` decimals and no trailing zeros.
fn round(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_owned() } else { text }
}

/// Formats an exposure time the way cameras show it: "1/250s" below a second, "2.5s" above.
fn format_shutter(time: Rational) -> String {
    let seconds = ratio(time);
    if seconds > 0.0 && seconds < 1.0 {
        format!("1/{}s", (1.0 / seconds).round())
    } else {
        format!("{}s", round(seconds, 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shutter_is_shown_as_a_fraction_below_one_second() {
        assert_eq!(format_shutter(Rational { n: 1, d: 250 }), "1/250s");
        assert_eq!(format_shutter(Rational { n: 10, d: 4000 }), "1/400s");
        assert_eq!(format_shutter(Rational { n: 5, d: 2 }), "2.5s");
    }

    #[test]
    fn a_picture_too_big_for_the_limit_is_shrunk_until_it_fits() {
        let noise = image::RgbImage::from_fn(800, 600, |x, y| image::Rgb([(x * 7 + y * 13) as u8, (x * y) as u8, (x ^ y) as u8]));
        let noisy = DynamicImage::ImageRgb8(noise);
        let full_quality = encode_jpeg(&noisy.to_rgb8(), 95).unwrap().len();

        let fitted = fit_jpeg(&noisy, full_quality / 4).unwrap();

        assert!(fitted.len() <= full_quality / 4);
        assert!(image::load_from_memory(&fitted).unwrap().width() < 800);
    }

    #[test]
    fn orientation_6_turns_a_landscape_preview_portrait() {
        let landscape = DynamicImage::new_rgb8(30, 20);
        let upright = apply_orientation(landscape, Some(6));
        assert_eq!((upright.width(), upright.height()), (20, 30));
    }

    /// Uses a sample from the git-ignored `demo_photos` folder; skipped when none is present.
    #[test]
    fn a_fuji_raf_yields_a_thumbnail_a_preview_and_metadata() {
        let Some(raf) = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../demo_photos"))
            .ok()
            .and_then(|mut entries| entries.find_map(|e| e.ok().map(|e| e.path())))
        else {
            return;
        };
        let cache = std::env::temp_dir().join(format!("consensus-images-{}", std::process::id()));

        let images = ensure(&cache, 1, &raf).unwrap();
        let thumbnail = image::open(&images.thumbnail).unwrap();
        let preview = image::open(&images.preview).unwrap();
        let meta = metadata(&raf).unwrap();
        std::fs::remove_dir_all(&cache).unwrap();

        assert_eq!(thumbnail.width().max(thumbnail.height()), THUMBNAIL_EDGE);
        assert!(preview.width().max(preview.height()) >= 1280);
        assert!(meta.camera.is_some_and(|camera| camera.contains("X100F")));
        assert!(meta.shutter.is_some());

        let jpeg = export_jpeg(&raf, 5_000_000).unwrap();
        assert!(jpeg.len() <= 5_000_000);
        let exported = image::load_from_memory(&jpeg).unwrap();
        assert!(exported.width().max(exported.height()) > 4000);
    }
}
