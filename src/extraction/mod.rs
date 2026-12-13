//! Domaine Extraction : lire la carte et ranger les fichiers d'un projet, ou leurs fonctions.

pub mod functions;
pub mod inventory;
pub mod map;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use inventory::Inventory;
use map::{Classification, ProjectMap};

/// Emplacement de la carte, depuis la racine du projet.
pub const MAP_FILE: &str = ".gigogne/domains.yml";

/// Range les fichiers du projet qui contient `path`.
pub fn read_project(path: &Path) -> Result<Classification, Box<dyn Error>> {
    let inventory = inventory::read(path)?;
    let map = read_map(&inventory.root)?;
    Ok(map.classify(&list(&inventory, &map)?))
}

/// Les fichiers actuels du projet. Ceux dont la carte range les fonctions sont suivis de leurs
/// fonctions : `facture.py`, `facture.py#total`.
pub fn list(inventory: &Inventory, map: &ProjectMap) -> Result<Vec<String>, Box<dyn Error>> {
    let mut files = inventory.files.clone();
    for script in map.scripts(&inventory.files) {
        let content = fs::read(inventory.root.join(&script));
        let content = content.map_err(|e| format!("{script} : {e}"))?;
        let parts = split(&script, &String::from_utf8_lossy(&content))?;
        files.extend(parts.into_keys().filter(|part| *part != script));
    }
    files.sort_unstable();
    Ok(files)
}

/// Le texte de chaque fonction d'un fichier, et sous le nom du fichier, celui du reste.
fn split(script: &str, text: &str) -> Result<BTreeMap<String, String>, String> {
    let parts = functions::split(script, text).ok_or_else(|| {
        format!(
            "{MAP_FILE} : la carte range les fonctions de « {script} », mais Gigogne ne sait pas \
             lire ce langage. Il lit {}. Cite plutôt le fichier entier : « {script} ».",
            functions::LANGUAGES
        )
    })?;
    let functions = parts.functions.into_iter();
    let mut found: BTreeMap<_, _> = functions
        .map(|(name, text)| (format!("{script}#{name}"), text))
        .collect();
    found.insert(script.to_owned(), parts.rest);
    Ok(found)
}

/// Les fichiers d'un commit, rangés selon la carte actuelle du projet. Un fichier disparu
/// qu'elle ne couvre plus garde le composant que lui donnait la carte de ce commit.
#[derive(Debug)]
pub struct Snapshot {
    pub classification: Classification,
    /// Empreinte Git du contenu de chaque fichier, ou texte de chaque fonction.
    pub hashes: BTreeMap<String, String>,
}

/// Prend l'instantané d'un commit du projet qui contient `path`.
pub fn snapshot(path: &Path, revision: &str) -> Result<Snapshot, Box<dyn Error>> {
    let root = inventory::project_root(path)?;
    let mut hashes = inventory::read_commit(&root, revision)?;
    let files: Vec<_> = hashes.keys().cloned().collect();
    let current = inventory::read(&root)?;
    let map = read_map(&root)?;
    let former = match hashes.get(MAP_FILE) {
        // Une ancienne carte illisible est ignorée : ses fichiers restent visibles, non rangés.
        Some(hash) => ProjectMap::parse(&inventory::read_blob(&root, hash)?).ok(),
        None => None,
    };

    let mut scripts = map.scripts(&files);
    if let Some(former) = &former {
        // Un script disparu se lit comme sa carte le rangeait. Sinon, la carte actuelle décide.
        let gone = former.scripts(&files).into_iter();
        scripts.extend(gone.filter(|script| !current.files.contains(script)));
    }
    for script in scripts {
        let text = inventory::read_blob(&root, &hashes[&script])?;
        hashes.extend(split(&script, &text)?);
    }

    let files: Vec<_> = hashes.keys().cloned().collect();
    let mut classification = map.classify(&files);
    if let Some(former) = &former {
        classification.recover(former, &list(&current, &map)?);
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
