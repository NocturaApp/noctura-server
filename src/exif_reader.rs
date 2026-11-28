//! Cititul de jos al blocului EXIF (`exif.rs`): numere în ordinea octeților
//! din antet („II” sau „MM”) și câmpurile unui director TIFF. Orice deplasare
//! greșită dă `None`, nu o eroare: o poză cu EXIF stricat se arată oricum.

/// Blocul e mic (cel mult 64 KB), deci îl ținem copiat, fără împrumuturi.
pub struct Reader {
    pub tiff: Vec<u8>,
    pub little: bool,
}

impl Reader {
    fn u16(&self, at: usize) -> Option<u16> {
        let bytes: [u8; 2] = self.tiff.get(at..at + 2)?.try_into().ok()?;
        Some(if self.little {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        })
    }

    pub fn u32(&self, at: usize) -> Option<usize> {
        let bytes: [u8; 4] = self.tiff.get(at..at + 4)?.try_into().ok()?;
        let number = if self.little {
            u32::from_le_bytes(bytes)
        } else {
            u32::from_be_bytes(bytes)
        };
        Some(number as usize)
    }

    /// Locul câmpului `tag` în directorul de la `dir`: 12 octeți pe câmp.
    fn entry(&self, dir: usize, tag: u16) -> Option<usize> {
        let count = self.u16(dir)? as usize;
        for index in 0..count.min(500) {
            let at = dir + 2 + index * 12;
            if self.u16(at)? == tag {
                return Some(at);
            }
        }
        None
    }

    /// Un câmp numeric (de pildă deplasarea subdirectorului EXIF).
    pub fn number(&self, dir: usize, tag: u16) -> Option<usize> {
        self.u32(self.entry(dir, tag)? + 8)
    }

    /// Un câmp text (ASCII): până la 4 octeți stă pe loc, altfel la o deplasare.
    pub fn text(&self, dir: usize, tag: u16) -> Option<String> {
        let at = self.entry(dir, tag)?;
        let length = self.u32(at + 4)?.min(256);
        let start = if length <= 4 {
            at + 8
        } else {
            self.u32(at + 8)?
        };
        let bytes = self.tiff.get(start..start + length)?;
        let text = String::from_utf8_lossy(bytes);
        let text = text.trim_matches(|letter: char| letter == '\0' || letter.is_whitespace());
        Some(text.to_string()).filter(|text| !text.is_empty())
    }
}
