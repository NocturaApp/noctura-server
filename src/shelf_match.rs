//! Fiecare titlu din catalog, căutat în Cinemeta: întâi în ce ținem minte
//! (`matches.rs`), apoi în rețea. Cinemeta căzută nu e o potrivire ratată: titlul
//! rămâne cu id-ul `noctura:…` și se caută din nou la citirea următoare.

use std::path::Path;
use std::time::Duration;

use crate::catalog::Catalog;
use crate::cinemeta::search;
use crate::matches::{Known, Matches};

/// O pauză mică între căutări, ca o bibliotecă mare să nu încarce Cinemeta.
const PAUSE: Duration = Duration::from_millis(200);

pub async fn match_titles(
    catalog: &mut Catalog,
    client: &reqwest::Client,
    base: &str,
    matches: &Path,
) -> anyhow::Result<()> {
    if base.is_empty() {
        return Ok(());
    }
    let matches = Matches::open(matches)?;
    for shown in &mut catalog.titles {
        let (kind, title, year) = (shown.kind, shown.name.clone(), shown.year);
        match matches.get(kind, &title, year)? {
            Known::Found(found) => shown.matched(found),
            Known::Missing => {}
            Known::Unknown => match search(client, base, kind, &title, year).await {
                Ok(found) => {
                    matches.save(kind, &title, year, found.as_ref())?;
                    if let Some(found) = found {
                        shown.matched(found);
                    }
                    tokio::time::sleep(PAUSE).await;
                }
                // Restul titlurilor ar da aceeași eroare; încercăm la citirea următoare.
                Err(error) => {
                    eprintln!("noctura-server: Cinemeta nu răspunde: {error:#}");
                    return Ok(());
                }
            },
        }
    }
    Ok(())
}
