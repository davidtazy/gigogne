//! Scénarios d'acceptation de `gigogne build` (`features/cli`), dans un vrai dépôt Git.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use cucumber::{World, given, then, when};
use tempfile::TempDir;

const PAGE: &str = ".gigogne/page.html";

#[derive(Debug, Default, World)]
struct Project {
    dir: Option<TempDir>,
    output: Option<Output>,
    /// La page avant la dernière demande.
    previous: String,
}

impl Project {
    fn root(&self) -> &Path {
        self.dir.as_ref().unwrap().path()
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .arg("-C")
            .arg(self.root())
            .args(args)
            .status();
        assert!(status.unwrap().success(), "git {args:?}");
    }

    fn page(&self) -> String {
        fs::read_to_string(self.root().join(PAGE)).expect("page absente")
    }
}

/// Trois commits : `v2` ajoute `two.sh`, `v3` ajoute `three.sh`.
#[given("une page déjà générée entre « v1 » et « v2 »")]
fn page_already_built(p: &mut Project) {
    p.dir = Some(TempDir::new().unwrap());
    p.git(&["init", "-q"]);
    for (tag, file) in [("v1", "one.sh"), ("v2", "two.sh"), ("v3", "three.sh")] {
        fs::write(p.root().join(file), "").unwrap();
        p.git(&["add", file]);
        p.git(&["commit", "-q", "-m", tag]);
        p.git(&["tag", tag]);
    }
    build(p, "v1".into(), "v2".into());
    p.previous = p.page();
    assert!(p.previous.contains("two.sh"));
}

#[when(regex = r"^je génère la page entre « ([^»]+) » et « ([^»]+) »$")]
fn build(p: &mut Project, before: String, after: String) {
    let output = Command::new(env!("CARGO_BIN_EXE_gigogne"))
        .args(["build", &before, &after])
        .current_dir(p.root())
        .output();
    p.output = Some(output.unwrap());
}

#[then("la page montre l'évolution de « v2 » à « v3 »")]
fn page_shows_last_change(p: &mut Project) {
    let page = p.page();
    assert!(page.contains(r#""before":"v2","after":"v3""#));
    assert!(page.contains("three.sh"));
    assert!(!page.contains("two.sh"));
}

#[then(regex = r"^une erreur nomme « ([^»]+) »$")]
fn error_names(p: &mut Project, revision: String) {
    let output = p.output.as_ref().unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        error.contains(&format!("Le commit « {revision} » est introuvable")),
        "{error}"
    );
}

#[then("la page précédente est intacte")]
fn page_is_intact(p: &mut Project) {
    assert_eq!(p.page(), p.previous);
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/cli")
        .await;
}
