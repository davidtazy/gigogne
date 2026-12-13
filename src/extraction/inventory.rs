//! L'inventaire : les fichiers d'un projet, tels que Git les connaît.

use std::collections::BTreeMap;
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
    let root = project_root(path)?;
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

/// Racine du projet qui contient `path`.
pub fn project_root(path: &Path) -> Result<PathBuf, InventoryError> {
    let top = git(path, &["rev-parse", "--show-toplevel"])?;
    Ok(PathBuf::from(top.trim_end_matches(['\r', '\n'])))
}

/// Comment nommer un commit au développeur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Revision {
    Branch(String),
    /// Le commit tel que demandé, ou son numéro court : « HEAD » ne dit rien.
    Commit(String),
}

pub fn name(root: &Path, revision: &str) -> Result<Revision, InventoryError> {
    let full = git(
        root,
        &[
            "rev-parse",
            "--symbolic-full-name",
            "--verify",
            "--end-of-options",
            revision,
        ],
    )?;
    if let Some(branch) = full.trim_end().strip_prefix("refs/heads/") {
        return Ok(Revision::Branch(branch.to_owned()));
    }
    let commit = match revision {
        "HEAD" => git(root, &["rev-parse", "--short", "HEAD"])?
            .trim_end()
            .to_owned(),
        _ => revision.to_owned(),
    };
    Ok(Revision::Commit(commit))
}

/// Les fichiers d'un commit, avec l'empreinte Git de leur contenu.
pub fn read_commit(
    root: &Path,
    revision: &str,
) -> Result<BTreeMap<String, String>, InventoryError> {
    let commit = format!("{revision}^{{commit}}");
    let commit = git(
        root,
        &["rev-parse", "--verify", "--end-of-options", &commit],
    )
    .map_err(|_| {
        InventoryError(format!(
            "Le commit « {revision} » est introuvable. \
                 Lance « git log --oneline » pour voir ceux qui existent."
        ))
    })?;
    let listed = git(
        root,
        &["ls-tree", "-r", "-z", "--full-tree", commit.trim_end()],
    )?;
    // Chaque entrée a la forme « mode type empreinte<tabulation>chemin ».
    Ok(listed
        .split('\0')
        .filter_map(|entry| entry.split_once('\t'))
        .filter_map(|(info, file)| Some((file.to_owned(), info.rsplit(' ').next()?.to_owned())))
        .collect())
}
/// Contenu d'un fichier, d'après son empreinte Git.
pub fn read_blob(root: &Path, hash: &str) -> Result<String, InventoryError> {
    git(root, &["cat-file", "blob", hash])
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
