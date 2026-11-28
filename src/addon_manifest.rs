//! Manifestul add-on-ului: două cataloage (filme și seriale), pagini doar pentru
//! titlurile fără id IMDb (pe celelalte le arată Cinemeta) și variante de redare
//! pentru amândouă, deci filmele serverului apar și pe pagina obișnuită din Stremio.

use crate::addon_json::{CatalogInfo, Manifest, Resource};

pub const MOVIES: &str = "noctura-movies";
pub const SERIES: &str = "noctura-series";
const TYPES: [&str; 2] = ["movie", "series"];

pub fn manifest() -> Manifest {
    let resource = |name, id_prefixes| Resource {
        name,
        types: TYPES,
        id_prefixes,
    };
    Manifest {
        id: "app.noctura.server",
        version: env!("CARGO_PKG_VERSION"),
        name: "Noctura Server",
        description: "Movies and series from your own Noctura Server.",
        resources: vec![
            resource("catalog", vec![]),
            resource("meta", vec!["noctura:"]),
            resource("stream", vec!["tt", "noctura:"]),
        ],
        types: TYPES,
        catalogs: vec![
            CatalogInfo {
                kind: "movie",
                id: MOVIES,
                name: "Noctura",
            },
            CatalogInfo {
                kind: "series",
                id: SERIES,
                name: "Noctura",
            },
        ],
        id_prefixes: ["tt", "noctura:"],
    }
}
