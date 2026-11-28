//! Scrierea în bucketul S3: un film publicat din pagina „Adaugă” urcă în bucăți
//! (multipart, câte `PART` octeți), ca să meargă și pentru filme de zeci de GB;
//! ștergerea scoate un obiect. Adresele sunt semnate aici și expiră repede.

use std::path::Path;
use std::time::Duration;

use rusty_s3::S3Action;
use rusty_s3::actions::CreateMultipartUpload;
use tokio::io::AsyncReadExt;

use crate::s3::S3;

/// 64 MB: peste minimul S3 (5 MB) și destul de puțin pentru memorie.
const PART: u64 = 64 * 1024 * 1024;
const SIGNED_FOR: Duration = Duration::from_secs(3600);

impl S3 {
    pub async fn upload(
        &self,
        client: &reqwest::Client,
        key: &str,
        file: &Path,
    ) -> anyhow::Result<()> {
        let create = self
            .bucket
            .create_multipart_upload(Some(&self.credentials), key);
        let answer = client
            .post(create.sign(SIGNED_FOR))
            .send()
            .await?
            .error_for_status()?;
        let created = CreateMultipartUpload::parse_response(&answer.text().await?)?;
        let upload_id = created.upload_id();
        let sent = self.send_parts(client, key, upload_id, file).await;
        let etags = match sent {
            Ok(etags) => etags,
            Err(error) => {
                // Bucățile urcate deja nu rămân plătite degeaba în bucket.
                let abort =
                    self.bucket
                        .abort_multipart_upload(Some(&self.credentials), key, upload_id);
                let _ = client.delete(abort.sign(SIGNED_FOR)).send().await;
                return Err(error);
            }
        };
        let complete = self.bucket.complete_multipart_upload(
            Some(&self.credentials),
            key,
            upload_id,
            etags.iter().map(String::as_str),
        );
        let url = complete.sign(SIGNED_FOR);
        client
            .post(url)
            .body(complete.body())
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    /// ETag-ul fiecărei bucăți, în ordine (bucata 1 e prima).
    async fn send_parts(
        &self,
        client: &reqwest::Client,
        key: &str,
        upload_id: &str,
        file: &Path,
    ) -> anyhow::Result<Vec<String>> {
        let mut file = tokio::fs::File::open(file).await?;
        let mut etags = Vec::new();
        loop {
            let mut part = Vec::new();
            (&mut file).take(PART).read_to_end(&mut part).await?;
            // Un fișier gol urcă tot ca o bucată, goală: S3 cere măcar una.
            if part.is_empty() && !etags.is_empty() {
                return Ok(etags);
            }
            let number = u16::try_from(etags.len() + 1)?;
            let action = self
                .bucket
                .upload_part(Some(&self.credentials), key, number, upload_id);
            let answer = client
                .put(action.sign(SIGNED_FOR))
                .body(part)
                .send()
                .await?
                .error_for_status()?;
            let etag = answer
                .headers()
                .get("etag")
                .and_then(|value| value.to_str().ok());
            etags.push(etag.unwrap_or_default().to_string());
        }
    }

    pub async fn delete(&self, client: &reqwest::Client, key: &str) -> anyhow::Result<()> {
        let action = self.bucket.delete_object(Some(&self.credentials), key);
        client
            .delete(action.sign(SIGNED_FOR))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    /// Cheia din bucket pentru o cale ca „Sintel (2010)/Sintel (2010).mp4”.
    pub fn key_for(&self, relative: &str) -> String {
        match self.prefix.is_empty() || self.prefix.ends_with('/') {
            true => format!("{}{relative}", self.prefix),
            false => format!("{}/{relative}", self.prefix),
        }
    }
}
