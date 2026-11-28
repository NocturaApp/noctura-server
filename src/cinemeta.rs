//! Titlul ghicit din nume, căutat în Cinemeta (catalogul de metadate al lui
//! Stremio): dă id-ul IMDb (`tt…`), numele corect și posterul. Cu id-ul IMDb,
//! Stremio arată pagina obișnuită a filmului și găsește singur subtitrările.

use serde::Deserialize;

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub imdb_id: String,
    pub name: String,
    pub poster: String,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    metas: Vec<Meta>,
}

#[derive(Deserialize)]
struct Meta {
    id: String,
    name: String,
    #[serde(default)]
    poster: String,
    /// „2010” la filme, „2008-2013” la seriale.
    #[serde(default, rename = "releaseInfo")]
    release_info: String,
}

/// `kind` e `movie` sau `series`. Cu anul cunoscut, câștigă primul rezultat din
/// același an; altfel, primul rezultat.
pub async fn search(
    client: &reqwest::Client,
    base: &str,
    kind: &str,
    title: &str,
    year: Option<u16>,
) -> anyhow::Result<Option<Match>> {
    let mut url = reqwest::Url::parse(base)?;
    let search = format!("search={title}.json");
    url.path_segments_mut()
        .map_err(|_| anyhow::anyhow!("adresa Cinemeta nu e bună: {base}"))?
        .extend(["catalog", kind, "top", &search]);
    let answer = client.get(url).send().await?.error_for_status()?;
    let answer: Answer = serde_json::from_str(&answer.text().await?)?;
    let imdb: Vec<Meta> = answer
        .metas
        .into_iter()
        .filter(|meta| meta.id.starts_with("tt"))
        .collect();
    let same_year = |meta: &&Meta| match year {
        Some(year) => meta.release_info.starts_with(&year.to_string()),
        None => true,
    };
    let best = imdb.iter().find(same_year).or(imdb.first());
    Ok(best.map(|meta| Match {
        imdb_id: meta.id.clone(),
        name: meta.name.clone(),
        poster: meta.poster.clone(),
    }))
}
