//! Subtitrările unui film de pe disc: fișierele `.srt` și `.vtt` din același folder
//! care încep cu numele filmului, ca `Sintel (2010).ro.srt`. Limba e partea dintre
//! nume și extensie; fără ea, „und” (nedeterminată, ca în standardul ISO 639).

use std::path::{Path, PathBuf};

use crate::media_scan::{Found, Place};

pub struct Sidecar {
    pub path: PathBuf,
    pub lang: String,
}

/// În ordinea numelor, ca numărul din adresă să arate mereu același fișier.
/// Din S3 nu căutăm încă: ar trebui listat bucketul la fiecare film.
pub fn sidecars(found: &Found) -> Vec<Sidecar> {
    let Place::Disk(video) = &found.place else {
        return Vec::new();
    };
    let (Some(folder), Some(stem)) = (video.parent(), video.file_stem()) else {
        return Vec::new();
    };
    let stem = stem.to_string_lossy().to_lowercase();
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if let Some(lang) = lang_of(&name, &stem) {
            found.push(Sidecar {
                path: entry.path(),
                lang,
            });
        }
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// `sintel (2010).ro.srt` cu numele `sintel (2010)` dă „ro”.
fn lang_of(name: &str, stem: &str) -> Option<String> {
    let rest = name.strip_prefix(stem)?;
    let middle = match rest.strip_suffix(".srt") {
        Some(middle) => middle,
        None => rest.strip_suffix(".vtt")?,
    };
    match middle.trim_matches('.') {
        "" => Some("und".to_string()),
        lang => Some(lang.to_string()),
    }
}

/// Unde se pune o subtitrare nouă pentru limba `lang`: lângă film, cu numele lui.
pub fn new_path(video: &Path, lang: &str, extension: &str) -> Option<PathBuf> {
    let stem = video.file_stem()?.to_string_lossy();
    Some(video.with_file_name(format!("{stem}.{lang}.{extension}")))
}

#[cfg(test)]
mod tests {
    use super::lang_of;

    #[test]
    fn the_language_is_between_the_name_and_the_extension() {
        assert_eq!(lang_of("sintel.ro.srt", "sintel").as_deref(), Some("ro"));
        assert_eq!(lang_of("sintel.srt", "sintel").as_deref(), Some("und"));
        assert_eq!(
            lang_of("sintel.en.forced.vtt", "sintel").as_deref(),
            Some("en.forced")
        );
        assert_eq!(lang_of("sintel.mp4", "sintel"), None);
        assert_eq!(lang_of("other.ro.srt", "sintel"), None);
    }
}
