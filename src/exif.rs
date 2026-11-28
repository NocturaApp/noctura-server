//! Data și camera unei poze, din blocul EXIF (o structură TIFF): primul director
//! (IFD0) are marca și modelul camerei, iar subdirectorul EXIF are data la care
//! s-a făcut poza. Citim doar aceste câmpuri text; restul nu ne trebuie, deci
//! n-avem nevoie de o bibliotecă întreagă de EXIF.

use crate::exif_reader::Reader;

const MAKE: u16 = 0x010f;
const MODEL: u16 = 0x0110;
const DATE: u16 = 0x0132;
const EXIF_IFD: u16 = 0x8769;
const DATE_TAKEN: u16 = 0x9003;

#[derive(Debug, Default, PartialEq)]
pub struct Exif {
    /// „2024-08-15 18:30:02”, ca să se poată ordona.
    pub taken: Option<String>,
    pub camera: Option<String>,
}

pub fn read(raw: &[u8]) -> Exif {
    // Unele blocuri încep cu „Exif\0\0”, ca în fișierul JPEG.
    let tiff = raw.strip_prefix(b"Exif\0\0").unwrap_or(raw);
    let little = match tiff.get(..2) {
        Some(b"II") => true,
        Some(b"MM") => false,
        _ => return Exif::default(),
    };
    let reader = Reader {
        tiff: tiff.to_vec(),
        little,
    };
    let Some(first) = reader.u32(4) else {
        return Exif::default();
    };
    let make = reader.text(first, MAKE).unwrap_or_default();
    let model = reader.text(first, MODEL).unwrap_or_default();
    // Modelul conține des și marca („Canon EOS 80D”); n-o scriem de două ori.
    let camera = match model.starts_with(&make) {
        true => model,
        false => format!("{make} {model}").trim().to_string(),
    };
    let sub = reader.number(first, EXIF_IFD);
    let date = sub
        .and_then(|sub| reader.text(sub, DATE_TAKEN))
        .or_else(|| reader.text(first, DATE));
    Exif {
        taken: date.map(|date| tidy_date(&date)),
        camera: Some(camera).filter(|c| !c.is_empty()),
    }
}

/// EXIF scrie „2024:08:15 18:30:02”; păstrăm forma, doar cu cratime la dată.
fn tidy_date(date: &str) -> String {
    let mut tidy = date.to_string();
    if tidy.len() >= 10 && tidy.is_char_boundary(10) {
        tidy.replace_range(..10, &date[..10].replace(':', "-"));
    }
    tidy
}
