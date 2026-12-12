//! L'inventaire face à de vrais dépôts Git temporaires.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::process::Command;

use gigogne::extraction::{MAP_FILE, inventory, snapshot};
use tempfile::TempDir;

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .arg("-C")
        .arg(root)
        .args(args)
        .status();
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

fn commit_all(root: &Path, tag: &str) {
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", tag]);
    git(root, &["tag", tag]);
}

#[test]
fn a_snapshot_reveals_which_contents_changed() {
    let repo = repository(&["same.rs", "src/été changé.rs"]);
    commit_all(repo.path(), "v1");
    fs::write(repo.path().join("src/été changé.rs"), "autre contenu").unwrap();
    commit_all(repo.path(), "v2");

    let before = snapshot(repo.path(), "v1").unwrap().hashes;
    let after = snapshot(repo.path(), "v2").unwrap().hashes;

    assert_eq!(before.len(), 2);
    assert_eq!(before["same.rs"], after["same.rs"]);
    assert_ne!(before["src/été changé.rs"], after["src/été changé.rs"]);
}

#[test]
fn a_snapshot_covers_the_whole_project_from_a_subfolder() {
    let repo = repository(&["root.rs", "src/main.rs"]);
    commit_all(repo.path(), "v1");

    let snapshot = snapshot(&repo.path().join("src"), "v1").unwrap();

    assert!(snapshot.hashes.contains_key("root.rs"));
    assert!(snapshot.hashes.contains_key("src/main.rs"));
}

#[test]
fn a_revision_is_never_taken_for_a_git_option() {
    let repo = repository(&["main.rs"]);
    commit_all(repo.path(), "v1");

    let error = snapshot(repo.path(), "--all").unwrap_err().to_string();

    assert!(error.contains("« --all » est introuvable"), "{error}");
}

#[test]
fn a_snapshot_outside_a_repository_explains_what_to_do() {
    let dir = TempDir::new().unwrap();

    let error = snapshot(dir.path(), "v1").unwrap_err().to_string();

    assert!(error.contains("git init"), "{error}");
}

#[test]
fn an_unreadable_former_map_is_ignored() {
    let repo = repository(&["fax/send.rs"]);
    let map = repo.path().join(MAP_FILE);
    fs::create_dir_all(map.parent().unwrap()).unwrap();
    fs::write(&map, "domains: illisible").unwrap();
    commit_all(repo.path(), "v1");
    fs::remove_file(&map).unwrap();
    write(repo.path(), "src/main.rs");
    let current = "domains: { d: { name: D, components: { c: { name: C, paths: [src] } } } }";
    fs::write(&map, current).unwrap();

    let snapshot = snapshot(repo.path(), "v1").unwrap();

    assert_eq!(snapshot.classification.unmapped, [MAP_FILE, "fax/send.rs"]);
}
