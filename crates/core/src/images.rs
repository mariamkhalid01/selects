//! Thumbnails and perceptual fingerprints.

use crate::error::{Error, Result};
use image::{imageops::FilterType, DynamicImage, GenericImageView, ImageDecoder, ImageReader};
use sha2::{Digest, Sha256};
use std::io::Cursor;
use std::path::Path;

pub const THUMB_EDGE: u32 = 720;
const EXTENSIONS: &[&str] =
    &["png", "jpg", "jpeg", "gif", "webp", "tif", "tiff", "bmp", "heic", "heif"];
/// Refuse to decode absurd files rather than exhaust memory (about 180 megapixels).
const MAX_PIXELS: u64 = 180_000_000;

pub fn supported(ext: &str) -> bool {
    EXTENSIONS.contains(&ext)
}

pub fn mime(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "tif" | "tiff" => "image/tiff",
        "bmp" => "image/bmp",
        "heic" | "heif" => "image/heic",
        _ => "application/octet-stream",
    }
}

pub struct Analysis {
    pub width: u32,
    pub height: u32,
    pub hash: String,
    pub fingerprint: Vec<u8>,
}

pub fn hash_bytes(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn hash_file(path: &Path) -> Result<String> {
    std::fs::read(path).map(|b| hash_bytes(&b)).map_err(|e| Error::io(&e, path))
}

/// Width and height from the file header, without decoding pixels.
pub fn dimensions(path: &Path) -> Option<(u32, u32)> {
    ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_dimensions().ok()
}

fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    let bad = |e: &dyn std::fmt::Display| Error::Unsupported(format!("Couldn’t read this image: {e}"));
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|e| bad(&e))?;
    let mut decoder = reader.into_decoder().map_err(|e| bad(&e))?;
    let (w, h) = decoder.dimensions();
    if w as u64 * h as u64 > MAX_PIXELS {
        return Err(Error::Unsupported("This image is too large to preview.".into()));
    }
    let orientation = decoder.orientation().map_err(|e| bad(&e))?;
    let mut img = DynamicImage::from_decoder(decoder).map_err(|e| bad(&e))?;
    img.apply_orientation(orientation);
    Ok(img)
}

/// Decode once, then write the thumbnail and compute everything else needed from the pixels.
/// `pixels` is the file to decode when it differs from the original (converted HEIC).
pub fn analyse(original: &Path, pixels: Option<&Path>, out: &Path) -> Result<Analysis> {
    let bytes = std::fs::read(original).map_err(|e| Error::io(&e, original))?;
    let hash = hash_bytes(&bytes);
    let img = match pixels {
        Some(p) => decode(&std::fs::read(p).map_err(|e| Error::io(&e, p))?)?,
        None => decode(&bytes)?,
    };
    drop(bytes);
    let (width, height) = img.dimensions();
    let small = if width.max(height) > THUMB_EDGE {
        // Fast box reduction first, then a sharp final pass: text stays legible.
        let mid = if width.max(height) > THUMB_EDGE * 3 {
            img.thumbnail(THUMB_EDGE * 2, THUMB_EDGE * 2)
        } else {
            img
        };
        mid.resize(THUMB_EDGE, THUMB_EDGE, FilterType::CatmullRom)
    } else {
        img
    };
    let fingerprint = fingerprint(&small);
    let has_alpha = small.color().has_alpha() && small.to_rgba8().pixels().any(|p| p[3] < 255);
    let mut buf = vec![];
    if has_alpha {
        small
            .write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
            .map_err(|e| Error::Internal(e.to_string()))?;
    } else {
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 86);
        small.to_rgb8().write_with_encoder(enc).map_err(|e| Error::Internal(e.to_string()))?;
    }
    // Write then rename, so an interrupted run never leaves half a thumbnail behind.
    let tmp = out.with_extension("tmp");
    std::fs::write(&tmp, &buf).map_err(|e| Error::io(&e, &tmp))?;
    std::fs::rename(&tmp, out).map_err(|e| Error::io(&e, out))?;
    Ok(Analysis { width, height, hash, fingerprint })
}

pub fn shrink(from: &Path, to: &Path, edge: u32) -> Result<()> {
    let img = decode(&std::fs::read(from).map_err(|e| Error::io(&e, from))?)?;
    img.thumbnail(edge, edge).save(to).map_err(|e| Error::Internal(e.to_string()))
}

/// 256-bit difference hash: robust to scaling and small edits, sensitive to layout.
fn fingerprint(img: &DynamicImage) -> Vec<u8> {
    let g = img.resize_exact(17, 16, FilterType::Triangle).to_luma8();
    let mut out = vec![0u8; 32];
    for y in 0..16u32 {
        for x in 0..16u32 {
            // A small margin keeps flat areas from flipping on compression noise.
            if g.get_pixel(x, y)[0] as i32 > g.get_pixel(x + 1, y)[0] as i32 + 1 {
                let bit = (y * 16 + x) as usize;
                out[bit / 8] |= 1 << (bit % 8);
            }
        }
    }
    out
}

pub fn distance(a: &[u8], b: &[u8]) -> u32 {
    if a.len() != b.len() {
        return u32::MAX;
    }
    a.iter().zip(b).map(|(x, y)| (x ^ y).count_ones()).sum()
}
