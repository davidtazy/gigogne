//! Scénarios d'acceptation de `gigogne init` (`features/guide`), dans un vrai dépôt Git.

#![allow(clippy::unwrap_used)]

mod support;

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
    assert!(text.contains(&format!("read `{guide}`")), "{text}");
}

#[then("ce guide explique comment écrire la carte et les scénarios")]
fn guide_explains(p: &mut Project) {
    let guide = p.read(GUIDE);
    assert!(guide.contains(".gigogne/domains.yml") && guide.contains("```yaml\ndomains:"));
    for text in [".feature", "```gherkin", "# language: fr", "@INVOICE-1"] {
        assert!(guide.contains(text), "{text}");
    }
}

#[then("le guide explique comment relier les tests existants à des scénarios")]
fn guide_explains_existing_tests(p: &mut Project) {
    let section = p.section("Behaviours without a scenario");
    // Le nom d'un test, avant et après avoir reçu l'identifiant de son scénario.
    for text in ["@INVOICE-1", "`test_discount`", "`test_invoice_1_discount`"] {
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
    let section = p.section("For each evolution");
    assert_contains(
        &section,
        &[
            "`[name = value]`",
            "the exact name of the variable in the code",
        ],
    );
}

#[then("le guide demande de ranger les scénarios dans « features/ », par domaine")]
fn guide_says_where_scenarios_go(p: &mut Project) {
    let section = p.section("For each evolution");
    assert_contains(&section, &["`features/<domain>/`"]);
}

#[then("le guide demande de créer « .gigogne/vocabulary.md » avec le développeur")]
fn guide_wants_a_vocabulary(p: &mut Project) {
    let section = p.section("Once: the common language");
    assert_contains(&section, &["`.gigogne/vocabulary.md`", "have it validated"]);
}

#[then("il demande de le mettre à jour à chaque évolution")]
fn guide_keeps_the_vocabulary_current(p: &mut Project) {
    let section = p.section("For each evolution");
    assert_contains(&section, &["**Update the map and the common language**"]);
}

#[then("le guide demande d'écrire d'abord les scénarios du comportement actuel")]
fn guide_starts_with_current_behaviour(p: &mut Project) {
    let section = p.section("Behaviours without a scenario");
    assert_contains(
        &section,
        &["**before changing the code**", "current behaviour"],
    );
}

#[then("il les limite à ce que l'évolution va modifier")]
fn guide_limits_the_scenarios(p: &mut Project) {
    let section = p.section("Behaviours without a scenario");
    assert_contains(&section, &["Only what the evolution will modify"]);
}

#[then("il réserve la reprise d'un domaine entier à une demande du développeur")]
fn guide_needs_a_request_for_a_whole_domain(p: &mut Project) {
    let section = p.section("Behaviours without a scenario");
    assert_contains(
        &section,
        &["a whole domain only if the developer asks for it"],
    );
}

#[then("le guide demande d'écrire l'intention et de donner la page avant de coder")]
fn guide_presents_the_plan_before_the_code(p: &mut Project) {
    let section = p.section("For each evolution");
    let steps = [
        "**Write the intent**",
        "`.gigogne/changes/",
        "`gigogne build main --plan`",
        "wait for the developer's approval",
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
    assert_eq!(example["scenarios"][0], "INVOICE-1");
    assert!(example["goal"].is_string());
}

#[then("il demande de proposer un découpage si le budget mental est dépassé")]
fn guide_splits_what_is_too_big(p: &mut Project) {
    let section = p.section("For each evolution");
    assert_contains(
        &section,
        &["If the mental budget is exceeded, propose a split"],
    );
}

#[given("une évolution qui répète la même modification à plusieurs endroits")]
fn repeated_change(_: &mut Project) {}

/// Aucun agent n'est lancé : on lit ce que le guide lui demande avant de coder.
#[when("l'agent prépare cette évolution en suivant le guide")]
fn agent_prepares(p: &mut Project) {
    let section = p.section("For each evolution");
    let (_, preparation) = section.split_once("**Present the evolution").unwrap();
    p.answer = preparation.split("**Code").next().unwrap().to_owned();
}

#[then("il propose d'abord un refactor à part, puis l'évolution")]
fn refactor_comes_first(p: &mut Project) {
    let words = [
        "the same modification is repeated",
        "**a separate refactor, then the evolution**",
    ];
    assert_contains(&p.answer, &words);
}

#[then("ce refactor ne change aucun scénario, et tous réussissent encore")]
fn refactor_changes_no_behaviour(p: &mut Project) {
    let words = ["changes no scenario, and all of them still pass"];
    assert_contains(&p.answer, &words);
}

#[then("c'est le développeur qui choisit")]
fn developer_chooses(p: &mut Project) {
    // Le conseil sur les fonctions, ou celui sur le refactor, que l'on vient de lire.
    let advice = p.answer.split_once("**a separate refactor");
    let advice = advice.map_or(p.answer.as_str(), |(_, refactor)| refactor);
    assert_contains(advice, &["to the developer, who chooses"]);
}

const SEND_PAGE: &str = "Giving the page to the developer";

#[then("le guide demande d'envoyer le fichier de la page, avant et après le code")]
fn guide_sends_the_page_itself(p: &mut Project) {
    assert_contains(
        &p.section(SEND_PAGE),
        &["**Send the file** `.gigogne/page.html`"],
    );
    let section = p.section("For each evolution");
    let (before, after) = section.split_once("**Code").unwrap();
    assert_contains(before, &["send the page"]);
    assert_contains(after, &["**Send the page to the developer**"]);
}

#[then("il n'accepte le chemin seul que si l'agent ne peut pas envoyer de fichier")]
fn guide_keeps_the_path_as_a_fallback(p: &mut Project) {
    let words = ["Give only its path if you cannot send a file"];
    assert_contains(&p.section(SEND_PAGE), &words);
}

#[then("il précise qu'une image ne remplace pas la page")]
fn guide_refuses_a_picture_alone(p: &mut Project) {
    assert_contains(
        &p.section(SEND_PAGE),
        &["An image does not replace the page"],
    );
}

#[then("le guide demande de reposer la question si le développeur n'a pas choisi de découpage")]
fn guide_never_guesses_the_split(p: &mut Project) {
    let words = ["If the answer does not say which split is chosen, ask again"];
    assert_contains(&p.section("For each evolution"), &words);
}

const LINKS: &str = "Linking scenarios to components";

#[then("le guide demande de relier chaque scénario aux composants que son test vérifie")]
fn guide_links_scenarios(p: &mut Project) {
    let words = [
        "**Link each scenario**",
        "that its test verifies",
        "`@domain.component`",
    ];
    assert_contains(&p.section(LINKS), &words);
    // L'exemple de scénario porte un lien vers un composant de l'exemple de carte.
    let guide = p.read(GUIDE);
    let (_, example) = guide.split_once("```gherkin").unwrap();
    assert_contains(example.split("```").next().unwrap(), &["@billing.invoice"]);
}

#[then("il demande de faire valider ces liens par le développeur")]
fn guide_has_the_links_validated(p: &mut Project) {
    assert_contains(&p.section(LINKS), &["**Have these links validated**"]);
}

#[then("il interdit d'ajouter un lien seulement pour faire disparaître une alerte")]
fn guide_refuses_false_links(p: &mut Project) {
    let words = ["Adding a link only to make a warning disappear."];
    assert_contains(&p.section("Forbidden"), &words);
}

#[then("le guide demande de lancer « gigogne check » avant de donner la page")]
fn guide_checks_before_the_page(p: &mut Project) {
    let section = p.section("For each evolution");
    let check = section.find("`gigogne check`").expect("gigogne check");
    let page = section.find("**Send the page to the developer**").unwrap();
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
    let section = p.section("Once: the map");
    assert_contains(&section, &["Keep `.` for a small script"]);
}

#[then("le guide demande de résumer au développeur tout changement de la carte")]
fn guide_wants_map_changes_told(p: &mut Project) {
    let section = p.section("For each evolution");
    let (_, delivery) = section
        .split_once("**Send the page to the developer**")
        .unwrap();
    assert_contains(delivery, &["Summarise any change of the map"]);
}

const ARCHITECTURE: &str = "Evolving the architecture";

#[then("le guide dit quels signes doivent faire douter d'une frontière")]
fn guide_lists_the_signs(p: &mut Project) {
    let signs = [
        "an \"and\"",
        "always change together",
        "two meanings",
        "Shared grows",
    ];
    assert_contains(&p.section(ARCHITECTURE), &signs);
}

#[then("il demande de proposer le changement au développeur")]
fn guide_lets_the_developer_decide(p: &mut Project) {
    assert_contains(
        &p.section(ARCHITECTURE),
        &["**Propose**", "wait for approval"],
    );
}

#[then("le guide demande de ne changer aucun comportement en même temps")]
fn guide_separates_architecture_changes(p: &mut Project) {
    let words = ["a separate evolution", "without changing any behaviour"];
    assert_contains(&p.section(ARCHITECTURE), &words);
}

#[then("il demande de noter la décision et sa raison")]
fn guide_records_the_decision(p: &mut Project) {
    assert_contains(
        &p.section(ARCHITECTURE),
        &["**Record the decision and its reason**"],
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

const SKILLS: &str = ".gigogne/skills";

#[then(
    "« .gigogne/skills » contient « domain-analysis », « coupling-analysis » et « review-fidelity »"
)]
fn skills_are_installed(p: &mut Project) {
    for skill in ["domain-analysis", "coupling-analysis", "review-fidelity"] {
        // Le même texte que dans le dépôt de Gigogne, d'où vient le binaire.
        let origin = format!("{}/.agents/skills/{skill}", env!("CARGO_MANIFEST_DIR"));
        let origin = fs::read_to_string(format!("{origin}/SKILL.md")).unwrap();
        assert_eq!(p.read(&format!("{SKILLS}/{skill}/SKILL.md")), origin);
    }
}

#[then("il contient aussi leur origine et leurs licences")]
fn skills_tell_their_origin(p: &mut Project) {
    let readme = p.read(&format!("{SKILLS}/README.md"));
    let files = p.files();
    let skills = files
        .keys()
        .filter_map(|file| file.strip_suffix("/SKILL.md"));
    for skill in skills.map(|folder| folder.rsplit('/').next().unwrap()) {
        let row = readme.lines().find(|l| l.contains(&format!("`{skill}`")));
        let row = row.unwrap_or_else(|| panic!("{skill} absent de : {readme}"));
        assert_contains(row, &["https://github.com/", "licenses/"]);
        let (_, license) = row.split_once("`licenses/").unwrap();
        let license = license.split('`').next().unwrap();
        let license = p.read(&format!("{SKILLS}/licenses/{license}"));
        assert_contains(&license, &["Copyright"]);
    }
}

const OLD_SKILL: &str = ".gigogne/skills/domain-analysis/SKILL.md";

#[given("un projet avec un ancien skill de Gigogne")]
fn project_with_an_old_skill(p: &mut Project) {
    installed(p);
    fs::write(p.root().join(OLD_SKILL), "ancien skill\n").unwrap();
}

#[then("ce skill est mis à jour")]
fn skill_is_updated(p: &mut Project) {
    assert_eq!(p.previous[OLD_SKILL], "ancien skill\n");
    skills_are_installed(p);
}

#[then("la réponse le dit")]
fn answer_names_the_skill(p: &mut Project) {
    let mut lines = p.answer.lines();
    let line = lines.find(|line| line.contains(OLD_SKILL)).unwrap();
    assert_contains(line, &["mis à jour"]);
}

/// Le guide donne le chemin d'un skill, et ce fichier est installé.
#[track_caller]
fn assert_opens(p: &Project, text: &str, skill: &str) {
    let file = format!("{SKILLS}/{skill}/SKILL.md");
    assert_contains(text, &[&format!("open `{file}`")]);
    p.read(&file);
}

#[then("le guide demande d'ouvrir « domain-analysis » avant de proposer la carte")]
fn guide_opens_domain_analysis(p: &mut Project) {
    let section = p.section("Once: the map");
    let before = section.split("propose this map").next().unwrap();
    assert_opens(p, before, "domain-analysis");
}

#[then("il demande d'ouvrir « coupling-analysis » quand une frontière semble fausse")]
fn guide_opens_coupling_analysis(p: &mut Project) {
    let section = p.section(ARCHITECTURE);
    let (_, doubt) = section.split_once("Doubt a boundary when").unwrap();
    assert_opens(p, doubt, "coupling-analysis");
}

#[then("il demande d'ouvrir « review-fidelity » après avoir écrit le test d'un scénario")]
fn guide_opens_review_fidelity(p: &mut Project) {
    let section = p.section("For each evolution");
    let (_, code) = section.split_once("**Code, one scenario").unwrap();
    let code = code.split("**Update the map").next().unwrap();
    let (_, written) = code.split_once("Once this test is written").unwrap();
    assert_opens(p, written, "review-fidelity");
}

#[then("il précise que le guide l'emporte sur les skills")]
fn guide_wins_over_skills(p: &mut Project) {
    assert_contains(&p.section("Skills"), &["this guide wins"]);
}

#[given(
    regex = r"^un projet de (?:quelques|nombreux) fichiers sources, dont un sert à deux domaines$"
)]
#[given("un script dans un langage que Gigogne ne sait pas lire")]
#[given("un script dont la carte range les fonctions")]
#[given("un script dont la carte range les fonctions, qui a maintenant de nombreux fichiers")]
fn project_of_this_size(_: &mut Project) {}

/// Aucun agent n'est lancé : on lit ce que le guide lui demande pour la carte.
#[when("l'agent prépare la carte en suivant le guide")]
fn agent_prepares_the_map(p: &mut Project) {
    let section = p.section("Once: the map");
    let (_, choice) = section
        .split_once("### Files or functions")
        .expect("le guide ne parle pas du choix");
    p.answer = choice.to_owned();
}

/// Ce que le guide conseille pour un projet de cette taille.
fn advice<'a>(p: &'a Project, size: &str) -> &'a str {
    let (_, advice) = p.answer.split_once(size).unwrap();
    advice.split(" - **").next().unwrap()
}

#[then("il conseille de ranger les fonctions de ce fichier, et dit pourquoi")]
fn small_project_maps_functions(p: &mut Project) {
    assert_contains(&p.answer, &["about five source files"]);
    let words = ["recommend assigning functions", "Say why"];
    assert_contains(advice(p, "**Small project**"), &words);
}

#[then("il présente aussi le rangement par fichier")]
fn both_ways_are_shown(p: &mut Project) {
    let words = ["Also present the other way", "one file per domain"];
    assert_contains(advice(p, "**Small project**"), &words);
}

#[then("il range le fichier entier")]
fn unknown_language_maps_the_file(p: &mut Project) {
    let (_, unknown) = p.answer.split_once("cannot read the language").unwrap();
    p.answer = unknown.to_owned();
    assert_contains(&p.answer, &["assign the whole file"]);
}

#[then("il propose au développeur de demander une évolution de Gigogne pour ce langage")]
fn unknown_language_can_be_requested(p: &mut Project) {
    let words = ["propose to the developer to request an evolution of Gigogne for this language"];
    assert_contains(&p.answer, &words);
}

#[then("il garde le rangement par fichier")]
fn larger_project_maps_files(p: &mut Project) {
    assert_contains(advice(p, "**Larger project**"), &["keep whole files"]);
}

#[then("il propose de séparer ce fichier en deux")]
fn larger_project_splits_the_file(p: &mut Project) {
    assert_contains(
        advice(p, "**Larger project**"),
        &["propose to split this file"],
    );
}

#[given("un projet sans carte où Gigogne vient d'être installé")]
fn just_installed(p: &mut Project) {
    install(p);
    project_without_map(p);
}

#[given("un projet sans carte")]
fn project_without_map(p: &mut Project) {
    assert!(!p.root().join(".gigogne/domains.yml").exists());
}

#[when("l'agent reçoit une demande d'évolution et suit le guide")]
fn agent_receives_a_request(p: &mut Project) {
    let section = p.section("For each evolution");
    p.answer = section.split("1. **").next().unwrap().to_owned();
}

#[then("il propose d'abord la carte et le langage commun")]
fn map_comes_first(p: &mut Project) {
    let words = ["If the map or the common language is missing, propose them first"];
    assert_contains(&p.answer, &words);
}

#[then("une fois qu'ils sont validés, il reprend la demande sans attendre qu'on la répète")]
fn request_goes_on(p: &mut Project) {
    let words = [
        "Once they are validated",
        "go on with the developer's request",
        "do not wait for it to be repeated",
    ];
    assert_contains(&p.answer, &words);
}

#[then("la réponse dit que l'agent lira le guide grâce à AGENTS.md")]
fn answer_says_the_agent_is_told(p: &mut Project) {
    assert_contains(&p.answer, &["AGENTS.md dit à ton agent de lire le guide"]);
}

#[then("elle invite à demander directement une évolution, sans parler de la carte")]
fn answer_asks_for_an_evolution(p: &mut Project) {
    assert_contains(&p.answer, &["demande-lui directement une évolution"]);
    assert!(!p.answer.contains("carte"), "{}", p.answer);
}

#[when("l'agent prépare une évolution en suivant le guide")]
fn agent_writes_the_intent(p: &mut Project) {
    let section = p.section("For each evolution");
    let (_, intent) = section.split_once("**Write the intent**").unwrap();
    p.answer = intent.split("**Present").next().unwrap().to_owned();
}

#[then("il décrit les travaux prévus en phrases simples, sans parler du code")]
fn planned_work_is_described(p: &mut Project) {
    let words = [
        r#""work": ["#,
        "plain sentences",
        "without naming files, functions or libraries",
    ];
    assert_contains(&p.answer, &words);
}

#[given("une évolution codée")]
fn coded_evolution(p: &mut Project) {
    installed(p);
}

#[when("l'agent prépare la page du résultat en suivant le guide")]
fn agent_describes_the_result(p: &mut Project) {
    let section = p.section("For each evolution");
    let (_, summary) = section
        .split_once("**Describe what you did**")
        .expect("le guide ne demande pas de décrire les travaux faits");
    p.answer = summary.split("**Commit, then").next().unwrap().to_owned();
}

#[then("il décrit les travaux faits et ce qui n'a pas été fait")]
fn work_done_is_described(p: &mut Project) {
    let words = [".gigogne/summaries/", r#""done": ["#, r#""not_done": ["#];
    assert_contains(&p.answer, &words);
}

#[then("il ne modifie pas l'intention")]
fn intent_is_kept(p: &mut Project) {
    assert_contains(&p.answer, &["do not touch the intent"]);
}

#[when("l'agent code une nouvelle fonction en suivant le guide")]
fn agent_adds_a_function(p: &mut Project) {
    let section = p.section("For each evolution");
    let (_, after) = section.split_once("**Code, one scenario").unwrap();
    p.answer = after.to_owned();
}

#[then("il la range dans la carte, sans renommer les autres")]
fn new_function_is_mapped(p: &mut Project) {
    let words = ["If the map assigns functions, add each new one to it"];
    assert_contains(&p.answer, &words);
    let words = ["never rename a function for Gigogne"];
    assert_contains(&p.section("Once: the map"), &words);
}

#[then("il le dit au développeur")]
fn new_function_is_told(p: &mut Project) {
    let (_, delivery) = p.answer.split_once("**Send the page").unwrap();
    let words = ["Summarise any change of the map", "path, function or flow"];
    assert_contains(delivery, &words);
}

#[when("l'agent fait évoluer l'architecture en suivant le guide")]
fn agent_evolves_the_architecture(p: &mut Project) {
    p.answer = p.section(ARCHITECTURE);
}

#[then("il propose de revenir au rangement par fichier")]
fn grown_script_goes_back_to_files(p: &mut Project) {
    let words = [
        "the map assigns functions, but the project has outgrown about five source files",
        "propose to go back to whole files",
    ];
    assert_contains(&p.answer, &words);
}

#[tokio::main]
async fn main() {
    support::run::<Project>("features/guide").await;
}
