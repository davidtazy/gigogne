//! Domaine Extraction : lire la carte et ranger les fichiers d'un projet.

pub mod inventory;
pub mod map;

use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use map::{Classification, ProjectMap};

/// Emplacement de la carte, depuis la racine du projet.
pub const MAP_FILE: &str = ".gigogne/domains.yml";

/// Range les fichiers du projet qui contient `path`.
pub fn read_project(path: &Path) -> Result<Classification, Box<dyn Error>> {
    let inventory = inventory::read(path)?;
    let map = match fs::read_to_string(inventory.root.join(MAP_FILE)) {
        Ok(yaml) => ProjectMap::parse(&yaml).map_err(|e| format!("{MAP_FILE} : {e}"))?,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let name = inventory.root.file_name().unwrap_or_default();
            ProjectMap::single_domain(&name.to_string_lossy())
        }
        Err(e) => return Err(format!("{MAP_FILE} : {e}").into()),
    };
    Ok(map.classify(&inventory.files))
}
