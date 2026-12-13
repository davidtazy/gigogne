//! Scénarios d'acceptation de `gigogne check` (`features/check`), dans un vrai dépôt Git.

#![allow(clippy::unwrap_used)]

mod support;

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

#[given(regex = r"^un scénario relié à « ([^»]+) », absent de la carte$")]
fn scenario_with_an_unknown_component(p: &mut Project, component: String) {
    let feature = feature("FACTURE-1", "une facture");
    // Un lien juste, à côté, ne doit pas être signalé.
    let links = format!("@billing.invoice @{component}\nFonctionnalité");
    p.write(BILLING, &feature.replace("Fonctionnalité", &links));
}

#[given("un domaine « Courrier » sans fichier de scénarios")]
fn domain_without_feature_file(p: &mut Project) {
    fs::remove_file(p.dir.path().join(MAILING)).unwrap();
    let map = MAP.replace("[src/mail, features/mailing]", "[src/mail]");
    p.write(".gigogne/domains.yml", &map);
}

#[given("un scénario de « Facturation » relié à un composant de « Courrier »")]
fn scenario_linked_to_another_domain(p: &mut Project) {
    let feature = feature("FACTURE-1", "une facture envoyée");
    p.write(
        BILLING,
        &feature.replace("Fonctionnalité", "@mailing.mailer\nFonctionnalité"),
    );
}

#[given("un projet dont la carte et les scénarios sont à jour")]
fn project_up_to_date(_: &mut Project) {}

#[when("je contrôle le projet")]
#[when("je lance « gigogne check »")]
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

#[then("il échoue et cite ce scénario")]
fn fails_and_names_the_scenario(p: &mut Project) {
    let block = p.block("COMPOSANT INTROUVABLE");
    assert!(block.contains("heating.inconnu"), "{block}");
    assert!(block.contains("FACTURE-1"), "{block}");
    assert!(!block.contains("billing.invoice"), "{block}");
    assert!(!p.output.as_ref().unwrap().status.success());
}

#[then("« Courrier » n'est pas signalé comme sans scénario")]
fn domain_is_protected(p: &mut Project) {
    // Rien d'autre ne cloche : le silence ne vient pas d'une autre erreur.
    everything_is_up_to_date(p);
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

const SCRIPT: &str = "def total():\n    return 1\n\ndef send():\n    return 2\n";

#[given("un script « facture.py » dont la carte range chaque fonction")]
fn script_with_mapped_functions(p: &mut Project) {
    let map = MAP
        .replace(
            "[src/billing,",
            "[facture.py, 'facture.py#total', src/billing,",
        )
        .replace("[src/mail,", "['facture.py#send', src/mail,");
    p.write(".gigogne/domains.yml", &map);
    p.write("facture.py", SCRIPT);
    // À ce stade, tout est rangé : seule la suite du scénario crée une dérive.
    check(p);
    everything_is_up_to_date(p);
}

#[given("une nouvelle fonction « refund », absente de la carte")]
fn new_function(p: &mut Project) {
    p.write(
        "facture.py",
        &format!("{SCRIPT}\ndef refund():\n    return 3\n"),
    );
}

#[given("la fonction « total » renommée en « compute_total »")]
fn renamed_function(p: &mut Project) {
    p.write("facture.py", &SCRIPT.replace("total", "compute_total"));
}

#[then(regex = r"^il échoue et cite « ([^»]+) » comme (non rangé|introuvable)$")]
fn fails_and_names(p: &mut Project, function: String, problem: String) {
    let title = match problem.as_str() {
        "introuvable" => "CHEMIN INTROUVABLE",
        _ => "NON RANGÉ",
    };
    let block = p.block(title);
    let cited: Vec<_> = block.lines().skip(1).collect();
    assert!(cited.len() == 1 && cited[0].contains(&function), "{block}");
    assert!(!p.output.as_ref().unwrap().status.success());
}

#[tokio::main]
async fn main() {
    support::run::<Project>("features/check").await;
}
