//! La commande `gigogne map`, lancée comme le ferait un agent.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const MAP: &str = "\
domains:
  billing:
    name: Facturation
    components:
      invoice: { name: Facture, paths: [src/billing] }
      refund: { name: Remboursement, paths: [src/billing/refund] }
";

/// Un dépôt Git « sauvegarde », dans un dossier temporaire.
fn project(files: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().join("sauvegarde");
    fs::create_dir(&root).unwrap();
    let git = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["init", "-q"])
        .status();
    assert!(git.unwrap().success());
    for (file, content) in files {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    (dir, root)
}

fn gigogne_map(root: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gigogne"))
        .arg("map")
        .current_dir(root)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn a_script_gives_a_single_line() {
    let (_dir, root) = project(&[("backup.sh", "")]);

    let output = gigogne_map(&root);

    assert_eq!(stdout(&output), "sauvegarde  1 fichier\n");
    assert!(output.status.success());
}

#[test]
fn a_mapped_project_shows_domains_components_and_leftovers() {
    let (_dir, root) = project(&[
        (".gigogne/domains.yml", MAP),
        ("src/billing/total.rs", ""),
        ("src/billing/tax.rs", ""),
        ("src/billing/refund/partial.rs", ""),
    ]);

    let output = gigogne_map(&root);

    assert_eq!(
        stdout(&output),
        "\
Facturation      3 fichiers
  Facture        2 fichiers
  Remboursement  1 fichier

NON RANGÉ  1 fichier
  .gigogne/domains.yml
"
    );
    assert!(output.status.success());
}

#[test]
fn an_invalid_map_names_the_file_and_fails() {
    let (_dir, root) = project(&[(".gigogne/domains.yml", "domains: {}")]);

    let output = gigogne_map(&root);

    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.starts_with(".gigogne/domains.yml : aucun domaine"),
        "{error}"
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}
