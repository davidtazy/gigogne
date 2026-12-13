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
    /// Ce que la dernière installation a répondu.
    answer: String,
}

impl Project {
    fn new() -> Self {
        let project = Self {
            dir: TempDir::new().unwrap(),
            previous: BTreeMap::new(),
            answer: String::new(),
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

    /// Une partie du guide, sans ses retours à la ligne.
    fn section(&self, title: &str) -> String {
        let guide = self.read(GUIDE);
        let (_, section) = guide
            .split_once(&format!("\n## {title}\n"))
            .unwrap_or_else(|| panic!("section « {title} » absente"));
        let section = section.split("\n## ").next().unwrap();
        section.split_whitespace().collect::<Vec<_>>().join(" ")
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
    p.answer = String::from_utf8(output.stdout).unwrap();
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
    let section = p.section("Les comportements sans scénario");
    // Le nom d'un test, avant et après avoir reçu l'identifiant de son scénario.
    for text in ["@FACTURE-1", "`test_remise`", "`test_facture_1_remise`"] {
        assert!(section.contains(text), "{text}");
    }
}

#[track_caller]
fn assert_contains(text: &str, words: &[&str]) {
    for word in words {
        assert!(text.contains(word), "« {word} » absent de : {text}");
    }
}

#[then("l'exemple de scénario du guide contient une valeur nommée")]
fn example_has_a_named_value(p: &mut Project) {
    let guide = p.read(GUIDE);
    let (_, example) = guide.split_once("```gherkin").unwrap();
    let example = example.split("```").next().unwrap();
    assert_contains(example, &["[discount_rate = 10 %]"]);
}

#[then("le guide demande de reprendre le nom utilisé dans le code")]
fn guide_wants_names_of_the_code(p: &mut Project) {
    let section = p.section("À chaque évolution");
    assert_contains(
        &section,
        &[
            "`[nom = valeur]`",
            "le nom exact de la variable dans le code",
        ],
    );
}

#[then("le guide demande de ranger les scénarios dans « features/ », par domaine")]
fn guide_says_where_scenarios_go(p: &mut Project) {
    let section = p.section("À chaque évolution");
    assert_contains(&section, &["`features/<domaine>/`"]);
}

#[then("le guide demande de créer « .gigogne/vocabulary.md » avec le développeur")]
fn guide_wants_a_vocabulary(p: &mut Project) {
    let section = p.section("Une fois : le langage commun");
    assert_contains(&section, &["`.gigogne/vocabulary.md`", "fais-le valider"]);
}

#[then("il demande de le mettre à jour à chaque évolution")]
fn guide_keeps_the_vocabulary_current(p: &mut Project) {
    let section = p.section("À chaque évolution");
    assert_contains(&section, &["**Mets à jour la carte et le langage commun**"]);
}

#[then("le guide demande d'écrire d'abord les scénarios du comportement actuel")]
fn guide_starts_with_current_behaviour(p: &mut Project) {
    let section = p.section("Les comportements sans scénario");
    assert_contains(
        &section,
        &["**avant de changer le code**", "comportement actuel"],
    );
}

#[then("il les limite à ce que l'évolution va modifier")]
fn guide_limits_the_scenarios(p: &mut Project) {
    let section = p.section("Les comportements sans scénario");
    assert_contains(&section, &["Seulement ce que l'évolution va modifier"]);
}

#[then("il réserve la reprise d'un domaine entier à une demande du développeur")]
fn guide_needs_a_request_for_a_whole_domain(p: &mut Project) {
    let section = p.section("Les comportements sans scénario");
    assert_contains(
        &section,
        &["un domaine entier que si le développeur le demande"],
    );
}

#[then("le guide demande d'écrire l'intention et de donner la page avant de coder")]
fn guide_presents_the_plan_before_the_code(p: &mut Project) {
    let section = p.section("À chaque évolution");
    let steps = [
        "**Écris l'intention**",
        "`.gigogne/changes/",
        "`gigogne build main --plan`",
        "attends son accord",
        "**Code",
    ];
    let mut rest = section.as_str();
    for step in steps {
        (_, rest) = rest
            .split_once(step)
            .unwrap_or_else(|| panic!("« {step} » absent, ou pas à sa place : {section}"));
    }
    // L'exemple d'intention du guide se lit comme une vraie intention.
    let guide = p.read(GUIDE);
    let (_, example) = guide.split_once("```json").unwrap();
    let example: serde_json::Value =
        serde_json::from_str(example.split("```").next().unwrap()).unwrap();
    assert_eq!(example["expected"][0], "billing.invoice");
    assert_eq!(example["scenarios"][0], "FACTURE-1");
    assert!(example["goal"].is_string());
}

#[then("il demande de proposer un découpage si le budget mental est dépassé")]
fn guide_splits_what_is_too_big(p: &mut Project) {
    let section = p.section("À chaque évolution");
    assert_contains(
        &section,
        &["Si le budget mental est dépassé, propose un découpage"],
    );
}

#[given("une évolution qui répète la même modification à plusieurs endroits")]
fn repeated_change(_: &mut Project) {}

/// Aucun agent n'est lancé : on lit ce que le guide lui demande avant de coder.
#[when("l'agent prépare cette évolution en suivant le guide")]
fn agent_prepares(p: &mut Project) {
    let section = p.section("À chaque évolution");
    let (_, preparation) = section.split_once("**Présente l'évolution").unwrap();
    p.answer = preparation.split("**Code").next().unwrap().to_owned();
}

#[then("il propose d'abord un refactor à part, puis l'évolution")]
fn refactor_comes_first(p: &mut Project) {
    let words = [
        "la même modification se répète",
        "**un refactor à part, puis l'évolution**",
    ];
    assert_contains(&p.answer, &words);
}

#[then("ce refactor ne change aucun scénario, et tous réussissent encore")]
fn refactor_changes_no_behaviour(p: &mut Project) {
    let words = ["ne change aucun scénario, et tous réussissent encore"];
    assert_contains(&p.answer, &words);
}

#[then("c'est le développeur qui choisit")]
fn developer_chooses(p: &mut Project) {
    let (_, refactor) = p.answer.split_once("**un refactor à part").unwrap();
    assert_contains(refactor, &["au développeur, qui choisit"]);
}

const SEND_PAGE: &str = "Donner la page au développeur";

#[then("le guide demande d'envoyer le fichier de la page, avant et après le code")]
fn guide_sends_the_page_itself(p: &mut Project) {
    assert_contains(
        &p.section(SEND_PAGE),
        &["**Envoie le fichier** `.gigogne/page.html`"],
    );
    let section = p.section("À chaque évolution");
    let (before, after) = section.split_once("**Code").unwrap();
    assert_contains(before, &["envoie la page"]);
    assert_contains(after, &["**Envoie la page au développeur**"]);
}

#[then("il n'accepte le chemin seul que si l'agent ne peut pas envoyer de fichier")]
fn guide_keeps_the_path_as_a_fallback(p: &mut Project) {
    let words = ["Donne seulement son chemin si tu ne peux pas envoyer de fichier"];
    assert_contains(&p.section(SEND_PAGE), &words);
}

#[then("il précise qu'une image ne remplace pas la page")]
fn guide_refuses_a_picture_alone(p: &mut Project) {
    assert_contains(
        &p.section(SEND_PAGE),
        &["Une image ne remplace pas la page"],
    );
}

#[then("le guide demande de reposer la question si le développeur n'a pas choisi de découpage")]
fn guide_never_guesses_the_split(p: &mut Project) {
    let words = ["Si sa réponse ne dit pas quel découpage il choisit, repose la question"];
    assert_contains(&p.section("À chaque évolution"), &words);
}

const LINKS: &str = "Relier les scénarios aux composants";

#[then("le guide demande de relier chaque scénario aux composants que son test vérifie")]
fn guide_links_scenarios(p: &mut Project) {
    let words = [
        "**Relie chaque scénario**",
        "que son test vérifie",
        "`@domaine.composant`",
    ];
    assert_contains(&p.section(LINKS), &words);
    // L'exemple de scénario porte un lien vers un composant de l'exemple de carte.
    let guide = p.read(GUIDE);
    let (_, example) = guide.split_once("```gherkin").unwrap();
    assert_contains(example.split("```").next().unwrap(), &["@billing.invoice"]);
}

#[then("il demande de faire valider ces liens par le développeur")]
fn guide_has_the_links_validated(p: &mut Project) {
    assert_contains(&p.section(LINKS), &["**Fais valider ces liens**"]);
}

#[then("il interdit d'ajouter un lien seulement pour faire disparaître une alerte")]
fn guide_refuses_false_links(p: &mut Project) {
    let words = ["Ajouter un lien seulement pour faire disparaître une alerte."];
    assert_contains(&p.section("Interdits"), &words);
}

#[then("le guide demande de lancer « gigogne check » avant de donner la page")]
fn guide_checks_before_the_page(p: &mut Project) {
    let section = p.section("À chaque évolution");
    let check = section.find("`gigogne check`").expect("gigogne check");
    let page = section.find("**Envoie la page au développeur**").unwrap();
    assert!(check < page, "{section}");
}

#[then("l'exemple de carte du guide cite les fichiers du Socle un par un")]
fn example_map_lists_shared_files(p: &mut Project) {
    let guide = p.read(GUIDE);
    let (_, example) = guide.split_once("```yaml\ndomains:").unwrap();
    let (_, shared) = example
        .split("```")
        .next()
        .unwrap()
        .split_once("shared:")
        .unwrap();
    let (_, paths) = shared.split_once("paths: [").unwrap();
    let paths: Vec<_> = paths.split(']').next().unwrap().split(", ").collect();
    assert!(paths.len() > 1 && !paths.contains(&"."), "{paths:?}");
}

#[then("le guide réserve le chemin « . » aux petits scripts")]
fn guide_keeps_the_root_for_scripts(p: &mut Project) {
    let section = p.section("Une fois : la carte");
    assert_contains(&section, &["Réserve `.` à un petit script"]);
}

#[then("le guide demande de résumer au développeur tout changement de la carte")]
fn guide_wants_map_changes_told(p: &mut Project) {
    let section = p.section("À chaque évolution");
    let (_, delivery) = section
        .split_once("**Envoie la page au développeur**")
        .unwrap();
    assert_contains(delivery, &["Résume-lui tout changement de la carte"]);
}

const ARCHITECTURE: &str = "Faire évoluer l'architecture";

#[then("le guide dit quels signes doivent faire douter d'une frontière")]
fn guide_lists_the_signs(p: &mut Project) {
    let signs = [
        "un « et »",
        "changent toujours ensemble",
        "deux sens",
        "le Socle grossit",
    ];
    assert_contains(&p.section(ARCHITECTURE), &signs);
}

#[then("il demande de proposer le changement au développeur")]
fn guide_lets_the_developer_decide(p: &mut Project) {
    assert_contains(
        &p.section(ARCHITECTURE),
        &["**Propose**", "attends son accord"],
    );
}

#[then("le guide demande de ne changer aucun comportement en même temps")]
fn guide_separates_architecture_changes(p: &mut Project) {
    let words = ["évolution à part", "sans changer aucun comportement"];
    assert_contains(&p.section(ARCHITECTURE), &words);
}

#[then("il demande de noter la décision et sa raison")]
fn guide_records_the_decision(p: &mut Project) {
    assert_contains(
        &p.section(ARCHITECTURE),
        &["**Note la décision et sa raison**"],
    );
}

#[given("un projet avec une carte et un ancien guide")]
fn project_with_map_and_old_guide(p: &mut Project) {
    fs::create_dir(p.root().join(".gigogne")).unwrap();
    fs::write(p.root().join(".gigogne/domains.yml"), "domains:\n").unwrap();
    fs::write(p.root().join(GUIDE), "ancien guide\n").unwrap();
}

#[then("la réponse dit que le guide est mis à jour")]
fn answer_says_updated(p: &mut Project) {
    assert_ne!(p.read(GUIDE), p.previous[GUIDE]);
    assert_contains(&p.answer, &["Le guide de Gigogne est mis à jour."]);
}

#[then("elle ne demande pas de proposer une carte")]
fn answer_does_not_ask_for_a_map(p: &mut Project) {
    assert!(!p.answer.contains("carte"), "{}", p.answer);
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
