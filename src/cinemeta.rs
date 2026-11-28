//! Titlul ghicit din nume, căutat în Cinemeta (catalogul de metadate al lui
//! Stremio): dă id-ul IMDb (`tt…`), numele corect și posterul. Cu id-ul IMDb,
//! Stremio arată pagina obișnuită a filmului și găsește singur subtitrările.
//! Pagina „Adaugă” arată toată lista, ca editorul să aleagă altul.

use serde::{Deserialize, Serialize};

use crate::cinemeta_pick::pick;

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub imdb_id: String,
    pub name: String,
    pub poster: String,
    /// Anul din Cinemeta: un titlu ales de mână poate fi din alt an decât fișierul.
    pub year: Option<u16>,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    metas: Vec<Meta>,
}

/// Un rezultat Cinemeta, trimis așa și paginii „Adaugă”.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Meta {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub poster: String,
    /// „2010” la filme, „2008-2013” la seriale.
    #[serde(default, rename = "releaseInfo")]
    pub release_info: String,
}

/// Rezultatele cu id IMDb; `kind` e `movie` sau `series`.
pub async fn search_list(
    client: &reqwest::Client,
    base: &str,
    kind: &str,
    title: &str,
) -> anyhow::Result<Vec<Meta>> {
    let search = format!("search={title}.json");
    let url = cinemeta_url(base, &["catalog", kind, "top", &search])?;
    let answer = client.get(url).send().await?.error_for_status()?;
    let answer: Answer = serde_json::from_str(&answer.text().await?)?;
    let mut found = Vec::new();
    for meta in answer.metas {
        if meta.id.starts_with("tt") {
            found.push(meta);
        }
    }
    Ok(found)
}

pub async fn search(
    client: &reqwest::Client,
    base: &str,
    kind: &str,
    title: &str,
    year: Option<u16>,
) -> anyhow::Result<Option<Match>> {
    let metas = search_list(client, base, kind, title).await?;
    Ok(pick(&metas, title, year).map(|meta| meta.to_match()))
}

/// Segmentele se pun cu `extend`, deci un titlu cu „/” sau „?” nu strică adresa.
pub fn cinemeta_url(base: &str, parts: &[&str]) -> anyhow::Result<reqwest::Url> {
    let mut url = reqwest::Url::parse(base)?;
    url.path_segments_mut()
        .map_err(|_| anyhow::anyhow!("adresa Cinemeta nu e bună: {base}"))?
        .extend(parts);
    Ok(url)
}
