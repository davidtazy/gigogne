//! L'inventaire face à de vrais dépôts Git temporaires.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::process::Command;

use gigogne::extraction::inventory;
use tempfile::TempDir;

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git").arg("-C").arg(root).args(args).status();
    assert!(status.unwrap().success(), "git {args:?}");
}

fn write(root: &Path, file: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "contenu").unwrap();
}

fn repository(files: &[&str]) -> TempDir {
    let dir = TempDir::new().unwrap();
    git(dir.path(), &["init", "-q"]);
    for file in files {
        write(dir.path(), file);
    }
    dir
}

#[test]
fn lists_tracked_and_new_files_in_order() {
    let repo = repository(&["b.rs", "src/été.rs"]);
    git(repo.path(), &["add", "b.rs"]);
    write(repo.path(), "a b.rs");

    let files = inventory::read(repo.path()).unwrap().files;

    assert_eq!(files, ["a b.rs", "b.rs", "src/été.rs"]);
}

#[test]
fn leaves_out_ignored_files() {
    let repo = repository(&["main.rs", "target/out.o"]);
    fs::write(repo.path().join(".gitignore"), "/target\n").unwrap();

    let files = inventory::read(repo.path()).unwrap().files;

    assert_eq!(files, [".gitignore", "main.rs"]);
}

#[test]
fn leaves_out_files_deleted_but_still_tracked() {
    let repo = repository(&["kept.rs", "deleted.rs"]);
    git(repo.path(), &["add", "."]);
    fs::remove_file(repo.path().join("deleted.rs")).unwrap();

    let files = inventory::read(repo.path()).unwrap().files;

    assert_eq!(files, ["kept.rs"]);
}

#[test]
fn covers_the_whole_project_from_a_subfolder() {
    let repo = repository(&["root.rs", "src/main.rs"]);

    let inventory = inventory::read(&repo.path().join("src")).unwrap();

    assert_eq!(inventory.files, ["root.rs", "src/main.rs"]);
    assert_eq!(inventory.root, repo.path().canonicalize().unwrap());
}

#[test]
fn explains_what_to_do_outside_a_repository() {
    let dir = TempDir::new().unwrap();

    let error = inventory::read(dir.path()).unwrap_err().to_string();

    assert!(error.contains("git init"), "{error}");
}
