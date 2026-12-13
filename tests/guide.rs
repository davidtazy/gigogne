//! Scénarios d'acceptation de `gigogne init` (`features/guide`), dans un vrai dépôt Git.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use cucumber::{World, given, then, when};
use tempfile::TempDir;

const GUIDE: &str = ".gigogne/guide.md";

#[derive(Debug, World)]
#[world(init = Self::new)]
struct Project {
    dir: TempDir,
    /// Contenu des fichiers avant la dernière installation.
    previous: BTreeMap<String, String>,
}

impl Project {
    fn new() -> Self {
        let project = Self {
            dir: TempDir::new().unwrap(),
            previous: BTreeMap::new(),
        };
        assert!(project.git(&["init", "-q"]));
        project
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn git(&self, args: &[&str]) -> bool {
        let status = Command::new("git")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .arg("-C")
            .arg(self.root())
            .args(args)
            .status();
        status.unwrap().success()
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.root().join(file)).unwrap_or_else(|e| panic!("{file} : {e}"))
    }

    /// Tous les fichiers du projet, sauf ceux de Git.
    fn files(&self) -> BTreeMap<String, String> {
        let mut files = BTreeMap::new();
        let mut folders = vec![self.root().to_owned()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.strip_prefix(self.root()).unwrap();
                let name = name.to_string_lossy().into_owned();
                if name == ".git" {
                    continue;
                } else if path.is_dir() {
                    folders.push(path);
                } else {
                    files.insert(name.clone(), self.read(&name));
                }
            }
        }
        files
    }
}

#[given("un projet")]
fn project(_: &mut Project) {}

#[given(regex = r"^un projet sans fichier (\S+)$")]
fn project_without(p: &mut Project, file: String) {
    assert!(!p.root().join(file).exists());
}

#[given(regex = r"^un (\S+) qui dit « ([^»]+) »$")]
fn file_saying(p: &mut Project, file: String, text: String) {
    fs::write(p.root().join(file), text + "\n").unwrap();
}

#[given("un projet où Gigogne est installé")]
fn installed(p: &mut Project) {
    // Avec un fichier de chaque sorte, pour que chacun puisse être abîmé.
    fs::write(p.root().join("AGENTS.md"), "Parler français\n").unwrap();
    fs::write(p.root().join("CLAUDE.md"), "Répondre court\n").unwrap();
    install(p);
}

#[when(regex = r"^j'installe Gigogne(?: de nouveau)?$")]
fn install(p: &mut Project) {
    p.previous = p.files();
    let output = Command::new(env!("CARGO_BIN_EXE_gigogne"))
        .arg("init")
        .current_dir(p.root())
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
}

#[then(regex = r"^(?:AGENTS.md|il) demande de lire (\S+)$")]
fn asks_to_read(p: &mut Project, guide: String) {
    let text = p.read("AGENTS.md");
    assert!(text.contains(&format!("lis `{guide}`")), "{text}");
}

#[then("ce guide explique comment écrire la carte et les scénarios")]
fn guide_explains(p: &mut Project) {
    let guide = p.read(GUIDE);
    assert!(guide.contains(".gigogne/domains.yml") && guide.contains("```yaml\ndomains:"));
    for text in [".feature", "```gherkin", "# language: fr", "@FACTURE-1"] {
        assert!(guide.contains(text), "{text}");
    }
}

#[then("le guide explique comment relier les tests existants à des scénarios")]
fn guide_explains_existing_tests(p: &mut Project) {
    let guide = p.read(GUIDE);
    let (_, section) = guide
        .split_once("## Une fois : les tests existants")
        .expect("section absente");
    let section = section.split("\n## ").next().unwrap();
    // Le nom d'un test, avant et après avoir reçu l'identifiant de son scénario.
    for text in ["@FACTURE-1", "`test_remise`", "`test_facture_1_remise`"] {
        assert!(section.contains(text), "{text}");
    }
}

#[then(regex = r"^(\S+) dit toujours « ([^»]+) »$")]
fn still_says(p: &mut Project, file: String, text: String) {
    assert!(p.read(&file).starts_with(&(text + "\n")));
}

#[then("il renvoie à AGENTS.md")]
fn refers_to_agents(p: &mut Project) {
    assert!(p.read("CLAUDE.md").lines().any(|line| line == "@AGENTS.md"));
}

#[then("aucun fichier du projet n'a changé")]
fn nothing_changed(p: &mut Project) {
    assert!(p.previous.contains_key(GUIDE));
    assert_eq!(p.files(), p.previous);
}

#[then(regex = r"^Git ignore (\S+)$")]
fn git_ignores(p: &mut Project, file: String) {
    assert!(p.git(&["check-ignore", "-q", &file]));
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/guide")
        .await;
}
