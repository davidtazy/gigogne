//! Scénarios d'acceptation de la description des travaux (`features/summary`), avec la vraie
//! commande dans un vrai dépôt Git.

#![allow(clippy::unwrap_used)]

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use cucumber::{World, given, then, when};
use tempfile::TempDir;

const INTENT: &str = ".gigogne/changes/vat.json";
const SUMMARY: &str = ".gigogne/summaries/vat.json";
const PLANNED: &str = "Calculer la TVA";

#[derive(Debug, World)]
#[world(init = Self::new)]
struct Project {
    dir: TempDir,
    answer: String,
}

impl Project {
    /// Un projet sur « main », puis une branche à comparer.
    fn new() -> Self {
        let project = Self {
            dir: TempDir::new().unwrap(),
            answer: String::new(),
        };
        project.git(&["init", "-q", "-b", "main"]);
        project.write("facture.py", "total = 1\n");
        project.commit();
        project.git(&["switch", "-q", "-c", "vat"]);
        project
    }

    fn root(&self) -> &Path {
        self.dir.path()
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

    fn write(&self, file: &str, content: &str) {
        let path = self.root().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn commit(&self) {
        self.git(&["add", "."]);
        self.git(&["commit", "-q", "-m", "x"]);
    }

    /// Une évolution codée, avec son intention et la description de ce qui est fait.
    fn evolution(&self, summary: &str) {
        self.plan(PLANNED);
        self.write("facture.py", "total = 2\n");
        self.write(SUMMARY, summary);
        self.commit();
    }

    fn plan(&self, work: &str) {
        let intent = format!(r#"{{ "goal": "Facturer la TVA", "work": ["{work}"] }}"#);
        self.write(INTENT, &intent);
        self.commit();
    }

    /// Les lignes sous ce titre, jusqu'à la prochaine ligne vide.
    fn block(&self, title: &str) -> Vec<&str> {
        let mut lines = self.answer.lines();
        assert!(
            lines.any(|line| line.starts_with(title)),
            "« {title} » absent de : {}",
            self.answer
        );
        lines.take_while(|line| !line.is_empty()).collect()
    }
}

#[given(regex = r"^une intention qui décrit les travaux « ([^»]+) »$")]
fn planned_work(p: &mut Project, work: String) {
    p.plan(&work);
}

#[given(regex = r"^une évolution dont l'agent dit avoir fait « ([^»]+) »$")]
fn work_done(p: &mut Project, work: String) {
    let left = "Les anciennes factures";
    p.evolution(&format!(
        r#"{{ "done": ["{work}"], "not_done": ["{left}"] }}"#
    ));
}

#[given("une évolution dont la description des travaux faits est illisible")]
fn unreadable_summary(p: &mut Project) {
    p.evolution("{ oups");
}

#[when("je compare la branche à « main »")]
fn compare(p: &mut Project) {
    let output = Command::new(env!("CARGO_BIN_EXE_gigogne"))
        .args(["diff", "main"])
        .current_dir(p.root())
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    p.answer = String::from_utf8(output.stdout).unwrap();
}

#[then(regex = r"^je lis « ([^»]+) » dans les travaux prévus$")]
fn planned_work_is_shown(p: &mut Project, work: String) {
    assert_eq!(p.block("TRAVAUX PRÉVUS"), [format!("  - {work}")]);
}

#[then(regex = r"^je lis « ([^»]+) » dans les travaux faits$")]
fn work_done_is_shown(p: &mut Project, work: String) {
    assert_eq!(p.block("TRAVAUX FAITS"), [format!("  - {work}")]);
    assert_eq!(p.block("PAS FAIT"), ["  - Les anciennes factures"]);
}

#[then("les travaux prévus n'ont pas changé")]
fn planned_work_is_kept(p: &mut Project) {
    planned_work_is_shown(p, PLANNED.into());
}

#[then("un avertissement cite le fichier")]
fn unreadable_summary_is_named(p: &mut Project) {
    let lines = p.block("ILLISIBLE");
    assert!(lines[0].contains(SUMMARY), "{lines:?}");
}

#[then("les écarts sont quand même calculés")]
fn gaps_are_known(p: &mut Project) {
    let gaps = p.answer.lines().find(|line| line.starts_with("ÉCARTS"));
    assert!(!gaps.unwrap().contains("non calculés"), "{gaps:?}");
}

#[tokio::main]
async fn main() {
    support::run::<Project>("features/summary").await;
}
