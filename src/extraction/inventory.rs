//! L'inventaire : les fichiers d'un projet, tels que Git les connaît.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug)]
pub struct Inventory {
    /// Racine du projet.
    pub root: PathBuf,
    /// Chemins relatifs à la racine, triés.
    pub files: Vec<String>,
}

#[derive(Debug)]
pub struct InventoryError(String);

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for InventoryError {}

/// Liste les fichiers du projet qui contient `path`, sauf ceux que Git ignore.
pub fn read(path: &Path) -> Result<Inventory, InventoryError> {
    let top = git(path, &["rev-parse", "--show-toplevel"])?;
    let root = PathBuf::from(top.trim_end_matches(['\r', '\n']));
    let listed = git(
        &root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    let mut files: Vec<String> = listed
        .split('\0')
        .filter(|file| !file.is_empty())
        // Un fichier supprimé reste listé par Git tant que sa suppression n'est pas commitée.
        .filter(|file| root.join(file).symlink_metadata().is_ok())
        .map(str::to_owned)
        .collect();
    files.sort_unstable();
    files.dedup();
    Ok(Inventory { root, files })
}

fn git(path: &Path, args: &[&str]) -> Result<String, InventoryError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .output()
        .map_err(|e| InventoryError(format!("impossible de lancer git : {e}")))?;
    if !output.status.success() {
        return Err(InventoryError(format!(
            "Git ne peut pas lire ce projet. S'il n'a pas encore de dépôt, lance « git init ».\n{}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
