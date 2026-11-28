//! Testul asistentului de la prima pornire: folderul ales se scrie în
//! `noctura-server.toml` fără să strice ce era deja acolo (add-on-ul), iar
//! fișierul se citește apoi ca orice configurare.

use crate::settings::{Mode, Settings};
use crate::setup_place::write;

#[test]
fn the_chosen_folder_joins_the_old_settings() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("server").join("noctura-server.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "[addon]\nmode = \"public\"\n").unwrap();
    let mut new = toml::Table::new();
    new.insert("folder".to_string(), "/srv/filme \"noi\"".into());
    write(&path, new).unwrap();
    let settings = Settings::read(&path).unwrap();
    assert_eq!(
        settings.folder.unwrap().to_str(),
        Some("/srv/filme \"noi\"")
    );
    assert_eq!(settings.addon.mode, Mode::Public);
}
