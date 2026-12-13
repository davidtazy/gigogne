//! Domaine Extraction : lire la carte et ranger les fichiers d'un projet.

pub mod inventory;
pub mod map;

use std::collections::BTreeMap;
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
    Ok(read_map(&inventory.root)?.classify(&inventory.files))
}

/// Les fichiers d'un commit, rangés selon la carte actuelle du projet. Un fichier disparu
/// qu'elle ne couvre plus garde le composant que lui donnait la carte de ce commit.
#[derive(Debug)]
pub struct Snapshot {
    pub classification: Classification,
    /// Empreinte Git du contenu de chaque fichier.
    pub hashes: BTreeMap<String, String>,
}

/// Prend l'instantané d'un commit du projet qui contient `path`.
pub fn snapshot(path: &Path, revision: &str) -> Result<Snapshot, Box<dyn Error>> {
    let root = inventory::project_root(path)?;
    let hashes = inventory::read_commit(&root, revision)?;
    let files: Vec<_> = hashes.keys().cloned().collect();
    let mut classification = read_map(&root)?.classify(&files);
    if let Some(hash) = hashes.get(MAP_FILE) {
        // Une ancienne carte illisible est ignorée : ses fichiers restent visibles, non rangés.
        if let Ok(former) = ProjectMap::parse(&inventory::read_blob(&root, hash)?) {
            classification.recover(&former, &inventory::read(&root)?.files);
        }
    }
    Ok(Snapshot {
        classification,
        hashes,
    })
}

/// La carte actuelle du projet, ou un domaine unique s'il n'en a pas.
pub fn read_map(root: &Path) -> Result<ProjectMap, Box<dyn Error>> {
    match fs::read_to_string(root.join(MAP_FILE)) {
        Ok(yaml) => Ok(ProjectMap::parse(&yaml).map_err(|e| format!("{MAP_FILE} : {e}"))?),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let name = root.file_name().unwrap_or_default();
            Ok(ProjectMap::single_domain(&name.to_string_lossy()))
        }
        Err(e) => Err(format!("{MAP_FILE} : {e}").into()),
    }
}
