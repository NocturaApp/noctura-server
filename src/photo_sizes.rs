//! Miniatura și varianta pentru ecran ale unei poze noi, făcute o singură dată, la
//! încărcare: browserul cere apoi doar fișiere mici, iar originalul abia când îl
//! deschizi. Poza se întoarce după EXIF (un telefon ținut vertical), iar data și
//! camera se citesc din același bloc (`exif.rs`). Rulează pe un fir de fundal.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageReader};

use crate::exif::{Exif, read};

pub const THUMB: u32 = 360;
pub const MEDIUM: u32 = 1600;

pub struct Made {
    pub width: u32,
    pub height: u32,
    pub exif: Exif,
}

pub fn make_sizes(original: &Path, thumb: &Path, medium: &Path) -> anyhow::Result<Made> {
    let mut decoder = ImageReader::open(original)?
        .with_guessed_format()?
        .into_decoder()?;
    let exif = match decoder.exif_metadata()? {
        Some(raw) => read(&raw),
        None => Exif::default(),
    };
    let orientation = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder)?;
    picture.apply_orientation(orientation);
    save(&picture.thumbnail(THUMB, THUMB), thumb)?;
    match picture.width() > MEDIUM || picture.height() > MEDIUM {
        true => save(&picture.thumbnail(MEDIUM, MEDIUM), medium)?,
        false => save(&picture, medium)?,
    }
    Ok(Made {
        width: picture.width(),
        height: picture.height(),
        exif,
    })
}

/// JPEG fără transparență: o poză PNG cu fundal transparent iese pe negru.
fn save(picture: &DynamicImage, path: &Path) -> anyhow::Result<()> {
    let rgb = DynamicImage::ImageRgb8(picture.to_rgb8());
    let mut file = BufWriter::new(File::create(path)?);
    JpegEncoder::new_with_quality(&mut file, 82).encode_image(&rgb)?;
    Ok(())
}
