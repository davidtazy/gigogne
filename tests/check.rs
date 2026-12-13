//! Scénarios d'acceptation de `gigogne check` (`features/check`), dans un vrai dépôt Git.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::process::{Command, Output};

use cucumber::{World, given, then, when};
use tempfile::TempDir;

/// Deux domaines, un scénario chacun, et une valeur nommée qui existe dans le code.
const MAP: &str = "\
domains:
  billing:
    name: Facturation
    components:
      invoice: { name: Facture, paths: [src/billing, features/billing] }
  mailing:
    name: Courrier
    components:
      mailer: { name: Envoi, paths: [src/mail, features/mailing] }
  shared:
    name: Socle
    components:
      project: { name: Projet, paths: [.gigogne] }
";
const BILLING: &str = "features/billing/facture.feature";
const MAILING: &str = "features/mailing/envoi.feature";

fn feature(id: &str, step: &str) -> String {
    format!("# language: fr\nFonctionnalité: F\n\n  @{id}\n  Scénario: S\n    Étant donné {step}\n")
}

#[derive(Debug, World)]
#[world(init = Self::new)]
struct Project {
    dir: TempDir,
    output: Option<Output>,
}

impl Project {
    /// Un projet à jour : chaque scénario y introduit sa propre dérive.
    fn new() -> Self {
        let project = Self {
            dir: TempDir::new().unwrap(),
            output: None,
        };
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(project.dir.path())
            .status();
        assert!(status.unwrap().success());
        project.write(".gigogne/domains.yml", MAP);
        project.write("src/billing/total.rs", "const MAX_WATTS: u32 = 1000;\n");
        project.write("src/mail/send.rs", "");
        project.write(BILLING, &feature("FACTURE-1", "[MAX_WATTS = 1000 W]"));
        project.write(MAILING, &feature("COURRIER-1", "une lettre"));
        project
    }

    fn write(&self, file: &str, content: &str) {
        let path = self.dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn answer(&self) -> String {
        String::from_utf8(self.output.as_ref().unwrap().stdout.clone()).unwrap()
    }

    /// La partie de la réponse qui commence par ce titre.
    #[track_caller]
    fn block(&self, title: &str) -> String {
        let answer = self.answer();
        let block = answer.split("\n\n").find(|b| b.starts_with(title));
        block
            .unwrap_or_else(|| panic!("« {title} » absent de : {answer}"))
            .to_owned()
    }
}

#[given("une carte qui cite « src/fax », un dossier supprimé")]
fn map_with_a_missing_folder(p: &mut Project) {
    p.write(
        ".gigogne/domains.yml",
        &MAP.replace("[src/mail,", "[src/mail, src/fax,"),
    );
}

#[given(regex = r"^un fichier « ([^»]+) » que la carte ne couvre pas$")]
fn unmapped_file(p: &mut Project, file: String) {
    p.write(&file, "");
}

#[given("un scénario qui contient « [max_wats = 1000 W] »")]
fn scenario_with_a_wrong_name(p: &mut Project) {
    p.write(BILLING, &feature("FACTURE-1", "[max_wats = 1000 W]"));
}

#[given("un code où « max_wats » n'existe pas")]
fn code_without_the_name(p: &mut Project) {
    let code = fs::read_to_string(p.dir.path().join("src/billing/total.rs")).unwrap();
    assert!(!code.contains("max_wats"));
}

#[given("un domaine « Courrier » sans scénario")]
fn domain_without_scenario(p: &mut Project) {
    p.write(MAILING, "");
}

#[given("un projet dont la carte et les scénarios sont à jour")]
fn project_up_to_date(_: &mut Project) {}

#[when("je contrôle le projet")]
fn check(p: &mut Project) {
    let output = Command::new(env!("CARGO_BIN_EXE_gigogne"))
        .arg("check")
        .current_dir(p.dir.path())
        .output();
    p.output = Some(output.unwrap());
}

#[then(regex = r"^« ([^»]+) » est signalé comme introuvable$")]
fn reported_as_missing(p: &mut Project, name: String) {
    let title = if name.contains('/') {
        "CHEMIN INTROUVABLE"
    } else {
        "NOM INTROUVABLE"
    };
    let block = p.block(title);
    assert!(block.contains(&name), "{block}");
}

#[then(regex = r"^« ([^»]+) » est signalé comme non rangé$")]
fn reported_as_unmapped(p: &mut Project, file: String) {
    let block = p.block("NON RANGÉ");
    assert!(block.contains(&file), "{block}");
}

#[then(regex = r"^« ([^»]+) » est signalé comme sans scénario$")]
fn reported_without_scenario(p: &mut Project, domain: String) {
    let block = p.block("SANS SCÉNARIO");
    assert!(block.contains(&domain), "{block}");
    assert!(!block.contains("Facturation") && !block.contains("Socle"));
}

#[then("la réponse dit que tout est à jour")]
fn everything_is_up_to_date(p: &mut Project) {
    assert_eq!(p.answer(), "La carte et les scénarios suivent le code.\n");
}

#[then(regex = r"^le contrôle (échoue|réussit)$")]
fn exit_status(p: &mut Project, expected: String) {
    let output = p.output.as_ref().unwrap();
    assert_eq!(output.status.success(), expected == "réussit");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/check")
        .await;
}
