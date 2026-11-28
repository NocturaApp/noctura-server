//! Bucketul S3 (AWS, R2, B2, MinIO): lista filmelor și adrese pre-semnate pentru
//! citire. `rusty-s3` doar semnează adresele; cererile le face `reqwest`. Cheile
//! nu pleacă niciodată de pe server. În modul public clientul primește o adresă
//! care expiră; în modul privat nici atât (vezi `s3_relay.rs`). Scrierea e în
//! `s3_write.rs`.

use std::time::Duration;

use rusty_s3::actions::ListObjectsV2;
use rusty_s3::{Bucket, Credentials, S3Action, UrlStyle};

use crate::media_scan::{Found, Place, is_video};
use crate::settings::S3Settings;

/// Cât ține o adresă de film în modul public: destul pentru un film lung cu pauze.
pub const PLAY_FOR: Duration = Duration::from_secs(6 * 3600);

#[derive(Clone)]
pub struct S3 {
    pub(crate) bucket: Bucket,
    pub(crate) credentials: Credentials,
    pub(crate) prefix: String,
}

impl S3 {
    /// Adresele în stil „path” (`endpoint/bucket/cheie`) merg la toți furnizorii.
    pub fn new(settings: &S3Settings) -> anyhow::Result<S3> {
        let endpoint = settings.endpoint.parse()?;
        let bucket = Bucket::new(
            endpoint,
            UrlStyle::Path,
            settings.bucket.clone(),
            settings.region.clone(),
        )?;
        let credentials = Credentials::new(&settings.access_key, &settings.secret_key);
        let prefix = settings.prefix.clone();
        Ok(S3 {
            bucket,
            credentials,
            prefix,
        })
    }

    /// Adresa pre-semnată pentru citirea unui obiect, cu `Range` cu tot.
    pub fn play_url(&self, key: &str) -> String {
        self.read_url(key, PLAY_FOR)
    }

    pub fn read_url(&self, key: &str, valid_for: Duration) -> String {
        let action = self.bucket.get_object(Some(&self.credentials), key);
        action.sign(valid_for).to_string()
    }

    /// Toate filmele din bucket, pagină cu pagină (câte 1000 de obiecte).
    pub async fn list(&self, client: &reqwest::Client) -> anyhow::Result<Vec<Found>> {
        let mut found = Vec::new();
        let mut next: Option<String> = None;
        loop {
            let mut action = self.bucket.list_objects_v2(Some(&self.credentials));
            action.with_prefix(self.prefix.as_str());
            if let Some(token) = &next {
                action.with_continuation_token(token.as_str());
            }
            let url = action.sign(Duration::from_secs(60));
            let answer = client.get(url.as_str()).send().await?.error_for_status()?;
            let page = ListObjectsV2::parse_response(&answer.text().await?)?;
            for object in page.contents {
                let path = object.key.strip_prefix(&self.prefix).unwrap_or(&object.key);
                if is_video(path) {
                    let found_path = path.trim_start_matches('/').to_string();
                    let size = object.size.unwrap_or(0);
                    let place = Place::S3(object.key.clone());
                    found.push(Found::new(found_path, size, place));
                }
            }
            next = page.next_continuation_token;
            if next.is_none() {
                return Ok(found);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_play_address_is_signed_without_the_secret() {
        let settings = S3Settings {
            endpoint: "https://s3.example.org".into(),
            region: "auto".into(),
            bucket: "filme".into(),
            prefix: String::new(),
            access_key: "cheie-publica".into(),
            secret_key: "cheie-secreta".into(),
        };
        let url = S3::new(&settings).unwrap().play_url("Sintel.2010.mp4");
        assert!(url.starts_with("https://s3.example.org/filme/Sintel.2010.mp4?"));
        assert!(url.contains("X-Amz-Signature="));
        assert!(!url.contains("cheie-secreta"));
    }
}
