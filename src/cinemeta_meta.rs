//! Un singur titlu din Cinemeta, după id-ul IMDb: la „Publică”, serverul ia el
//! numele, anul și posterul, nu le crede din pagină.

use serde::Deserialize;

use crate::cinemeta::{Match, Meta, cinemeta_url};

#[derive(Deserialize)]
struct Answer {
    meta: Option<Meta>,
}

/// `None` dacă Cinemeta nu știe de id.
pub async fn lookup(
    client: &reqwest::Client,
    base: &str,
    kind: &str,
    imdb_id: &str,
) -> anyhow::Result<Option<Meta>> {
    let file = format!("{imdb_id}.json");
    let url = cinemeta_url(base, &["meta", kind, &file])?;
    let answer = client.get(url).send().await?;
    if answer.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let answer: Answer = serde_json::from_str(&answer.error_for_status()?.text().await?)?;
    Ok(answer.meta.filter(|meta| meta.id == imdb_id))
}

impl Meta {
    pub fn to_match(&self) -> Match {
        Match {
            imdb_id: self.id.clone(),
            name: self.name.clone(),
            poster: self.poster.clone(),
            year: self.year(),
        }
    }

    /// Primul an din „2008-2013”.
    pub fn year(&self) -> Option<u16> {
        let first = self.release_info.get(..4)?;
        first.parse().ok()
    }
}
