//! Le résultat de chaque scénario, d'après les rapports JUnit des outils de test.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use roxmltree::{Document, Node};

use super::scenarios::{self, FeatureFile, Scenario, ScenarioChanges};
use crate::extraction::inventory;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed,
    /// Aucun test ne le vérifie, ou ils ont tous été ignorés.
    Untested,
    /// Testé, mais avant le dernier changement du code.
    Outdated,
}

/// Un rapport de tests au format JUnit.
#[derive(Debug, Clone)]
pub struct Report {
    pub name: String,
    /// Fichier changé depuis le rapport, qui ne prouve donc plus rien.
    pub outdated_by: Option<String>,
    tests: Vec<Test>,
}

#[derive(Debug, Clone)]
struct Test {
    /// Nom et classe du test.
    name: String,
    /// Noms des suites qui le contiennent.
    suites: String,
    /// `None` : le test a été ignoré.
    passed: Option<bool>,
}

#[derive(Debug, Default)]
pub struct Results {
    pub outcomes: Vec<(Scenario, Outcome)>,
    pub reports: Vec<Report>,
    /// Identifiants des scénarios dont l'évolution a modifié un test.
    pub changed_tests: BTreeSet<String>,
}

impl Report {
    pub fn parse(name: &str, xml: &str) -> Result<Self, String> {
        let refuse = |reason: &str| format!("« {name} » n'est pas un rapport JUnit : {reason}.");
        let document = Document::parse(xml).map_err(|e| refuse(&e.to_string()))?;
        let root = document.root_element().tag_name().name();
        if !["testsuites", "testsuite"].contains(&root) {
            return Err(refuse(&format!("il commence par « {root} »")));
        }
        let cases = document
            .descendants()
            .filter(|n| n.has_tag_name("testcase"));
        Ok(Self {
            name: name.to_owned(),
            outdated_by: None,
            tests: cases.map(Test::new).collect(),
        })
    }

    /// Compare le rapport, écrit à `written`, aux fichiers du projet. La documentation et les
    /// fichiers de Gigogne ne comptent pas : ils ne changent pas le code testé.
    #[must_use]
    pub fn checked_against(mut self, written: SystemTime, files: &[(String, SystemTime)]) -> Self {
        let code = files
            .iter()
            .filter(|(file, _)| !file.starts_with(".gigogne/") && !file.ends_with(".md"));
        let latest = code.max_by_key(|(_, modified)| *modified);
        self.outdated_by = latest
            .filter(|(_, modified)| *modified > written)
            .map(|(file, _)| file.clone());
        self
    }
}

impl Test {
    fn new(case: Node) -> Self {
        let attribute = |node: Node, name| node.attribute(name).unwrap_or_default().to_owned();
        let suites = case
            .ancestors()
            .skip(1)
            .map(|suite| attribute(suite, "name"));
        let has = |names: &[&str]| {
            let mut children = case.children();
            children.any(|child| names.contains(&child.tag_name().name()))
        };
        Self {
            name: format!(
                "{}\n{}",
                attribute(case, "name"),
                attribute(case, "classname")
            ),
            suites: suites.collect::<Vec<_>>().join("\n"),
            passed: if has(&["failure", "error"]) {
                Some(false)
            } else if has(&["skipped"]) {
                None
            } else {
                Some(true)
            },
        }
    }
}

impl Results {
    pub fn new(scenarios: Vec<Scenario>, reports: Vec<Report>) -> Self {
        let judged: Vec<_> = scenarios
            .iter()
            .map(|scenario| judge(scenario, &scenarios, &reports))
            .collect();
        Self {
            outcomes: scenarios.into_iter().zip(judged).collect(),
            reports,
            changed_tests: BTreeSet::new(),
        }
    }

    pub fn outcome(&self, scenario: &Scenario) -> Option<Outcome> {
        let mut outcomes = self.outcomes.iter();
        outcomes.find(|(s, _)| s == scenario).map(|(_, o)| *o)
    }

    /// Les comportements existants : les scénarios que l'évolution n'a pas changés.
    pub fn existing(&self, changes: &ScenarioChanges) -> Vec<(&Scenario, Outcome)> {
        let changed =
            |scenario: &Scenario| changes.scenarios.iter().any(|d| d.scenario == *scenario);
        self.outcomes
            .iter()
            .filter(|(scenario, _)| !changed(scenario))
            .map(|(scenario, outcome)| (scenario, *outcome))
            .collect()
    }

    /// Les scénarios en échec que l'évolution n'a pas changés.
    pub fn regressions(&self, changes: &ScenarioChanges) -> Vec<&Scenario> {
        let existing = self.existing(changes).into_iter();
        existing
            .filter(|(_, outcome)| *outcome == Outcome::Failed)
            .map(|(scenario, _)| scenario)
            .collect()
    }
}

fn judge(scenario: &Scenario, all: &[Scenario], reports: &[Report]) -> Outcome {
    let (mut passed, mut outdated) = (false, false);
    for report in reports {
        if report.outdated_by.is_some() {
            // On ne sait pas : le test a pu être ajouté, corrigé ou cassé depuis.
            outdated = true;
            continue;
        }
        for test in report.tests.iter().filter(|t| t.verifies(scenario, all)) {
            match test.passed {
                Some(false) => return Outcome::Failed,
                Some(true) => passed = true,
                None => {}
            }
        }
    }
    if outdated {
        Outcome::Outdated
    } else if passed {
        Outcome::Passed
    } else {
        Outcome::Untested
    }
}

impl Test {
    fn verifies(&self, scenario: &Scenario, all: &[Scenario]) -> bool {
        // Un test qui nomme un identifiant ne compte que pour lui.
        if all.iter().any(|s| self.has_id(s)) {
            return self.has_id(scenario);
        }
        // Même inconnu, comme celui d'un scénario supprimé.
        let around = self.name.replace(&scenario.title, "");
        if !mentions(&self.name, &scenario.title) || names_an_id(&around) {
            return false;
        }
        let same_title = all.iter().filter(|s| s.title == scenario.title);
        same_title.count() == 1
            || mentions(&self.suites, &scenario.feature)
            || mentions(&self.name, &scenario.feature)
    }

    /// `PANIER-1` s'écrit `panier_1` dans un nom de fonction.
    fn has_id(&self, scenario: &Scenario) -> bool {
        let plain = |text: &str| text.to_lowercase().replace('_', "-");
        let id = scenario.id.as_deref();
        id.is_some_and(|id| mentions(&plain(&self.name), &plain(id)))
    }
}

/// Un identifiant, comme `PANIER-1`, figure dans `text`.
fn names_an_id(text: &str) -> bool {
    let words = text.split(|c: char| !c.is_alphanumeric() && c != '-');
    words
        .filter_map(|word| word.rsplit_once('-'))
        .any(|(name, number)| {
            name.chars().any(char::is_uppercase)
                && !name.chars().any(char::is_lowercase)
                && !number.is_empty()
                && number.chars().all(|c| c.is_ascii_digit())
        })
}

/// `words` figure dans `text` sans être un morceau d'un nom ou d'un titre plus long.
fn mentions(text: &str, words: &str) -> bool {
    !words.is_empty()
        && text.match_indices(words).any(|(start, _)| {
            let before = text[..start].trim_end_matches(' ').chars().next_back();
            let after = text[start + words.len()..]
                .trim_start_matches(' ')
                .chars()
                .next();
            ![before, after]
                .into_iter()
                .flatten()
                .any(char::is_alphanumeric)
        })
}

/// Les résultats des scénarios d'un commit du projet qui contient `path`.
pub fn read(path: &Path, revision: &str, reports: &[PathBuf]) -> Result<Results, Box<dyn Error>> {
    let inventory = inventory::read(path)?;
    let commit = inventory::read_commit(&inventory.root, revision)?;
    if commit != inventory::read_commit(&inventory.root, "HEAD")? {
        return Err(format!(
            "Un rapport de tests décrit le code actuel, pas « {revision} ». \
             Compare jusqu'à HEAD, ou retire --tests."
        )
        .into());
    }

    let own: Vec<_> = reports
        .iter()
        .filter_map(|r| r.canonicalize().ok())
        .collect();
    let files: Vec<_> = inventory
        .files
        .into_iter()
        .filter_map(|file| {
            let full = inventory.root.join(&file);
            let metadata = full.symlink_metadata().ok()?;
            let counts = !metadata.is_dir() && !own.contains(&full.canonicalize().ok()?);
            counts.then_some((file, metadata.modified().ok()?))
        })
        .collect();
    let reports = reports.iter().map(|report| {
        let name = report.display().to_string();
        let unreadable = |e| {
            format!(
                "« {name} » est illisible ({e}). Lance d'abord les tests avec un rapport JUnit."
            )
        };
        let xml = fs::read_to_string(report).map_err(unreadable)?;
        let written = fs::metadata(report)
            .and_then(|m| m.modified())
            .map_err(unreadable)?;
        Ok(Report::parse(&name, &xml)?.checked_against(written, &files))
    });
    let reports = reports.collect::<Result<Vec<_>, String>>()?;

    let mut features = Vec::new();
    for (path, hash) in commit
        .into_iter()
        .filter(|(path, _)| path.ends_with(".feature"))
    {
        let content = inventory::read_blob(&inventory.root, &hash)?;
        features.push(FeatureFile { path, content });
    }
    // Par rapport à un projet vide, tous les scénarios sont présents.
    let all = scenarios::compare(&[], &features).scenarios;
    let all = all.into_iter().map(|delta| delta.scenario).collect();
    Ok(Results::new(all, reports))
}
#[cfg(test)]
mod tests {
    use super::*;
    use Outcome::{Failed, Passed, Untested};

    fn scenario(id: Option<&str>, feature: &str, title: &str) -> Scenario {
        Scenario {
            id: id.map(str::to_owned),
            title: title.into(),
            feature: feature.into(),
            text: Vec::new(),
        }
    }

    fn outcomes(scenarios: &[Scenario], xml: &str) -> Vec<Outcome> {
        let report = Report::parse("rapport.xml", xml).unwrap();
        let results = Results::new(scenarios.to_vec(), vec![report]);
        results
            .outcomes
            .iter()
            .map(|(_, outcome)| *outcome)
            .collect()
    }

    fn case(name: &str) -> String {
        format!("<testsuite name='s'><testcase name='{name}'/></testsuite>")
    }

    #[test]
    fn the_identifier_is_found_however_the_test_is_named() {
        let basket = [scenario(Some("PANIER-1"), "Panier", "Payer")];
        for name in ["PANIER-1 · Payer", "test_panier_1_paie", "[PANIER-1]"] {
            assert_eq!(outcomes(&basket, &case(name)), [Passed], "{name}");
        }
        for name in ["PANIER-10", "test_panier_12", "GRANDPANIER-1", "autre"] {
            assert_eq!(outcomes(&basket, &case(name)), [Untested], "{name}");
        }
    }

    #[test]
    fn without_an_identifier_in_the_test_the_title_is_used() {
        let scenarios = [
            scenario(Some("PANIER-1"), "Panier", "Payer"),
            scenario(None, "Panier", "Payer en deux fois"),
        ];
        // Le nom que donne cucumber.
        let long = "Rule: Prix: Scenario: Payer en deux fois: features/a.feature:4:5";
        assert_eq!(outcomes(&scenarios, &case(long)), [Untested, Passed]);
        let short = "Rule: Prix: Scenario: Payer: features/a.feature:4:5";
        assert_eq!(outcomes(&scenarios, &case(short)), [Passed, Untested]);
    }

    #[test]
    fn a_title_shared_by_two_features_needs_the_name_of_the_feature() {
        let scenarios = [
            scenario(Some("PANIER-1"), "Panier", "Annuler"),
            scenario(Some("COMPTE-1"), "Compte", "Annuler"),
        ];
        let named = "<testsuite name='Feature: Compte: a.feature'>\
            <testcase name='Scenario: Annuler: a:1:1'><failure/></testcase></testsuite>";
        assert_eq!(outcomes(&scenarios, named), [Untested, Failed]);
        assert_eq!(outcomes(&scenarios, &case("Annuler")), [Untested, Untested]);
        // Un test qui nomme un scénario ne compte que pour lui.
        let identified = case("COMPTE-1 · Annuler");
        assert_eq!(outcomes(&scenarios, &identified), [Untested, Passed]);
    }

    #[test]
    fn skipped_tests_prove_nothing_and_errors_are_failures() {
        let basket = [scenario(Some("PANIER-1"), "Panier", "Payer")];
        let with = |child: &str| {
            format!(
                "<testsuites><testsuite><testcase name='PANIER-1'>{child}</testcase></testsuite></testsuites>"
            )
        };
        assert_eq!(outcomes(&basket, &with("<skipped/>")), [Untested]);
        assert_eq!(outcomes(&basket, &with("<error message='x'/>")), [Failed]);
        assert_eq!(
            outcomes(&basket, &with("<system-out>failure</system-out>")),
            [Passed]
        );
    }

    #[test]
    fn a_file_that_is_not_a_junit_report_is_refused() {
        for text in ["pas du xml", "<html><body/></html>"] {
            let error = Report::parse("rapport.xml", text).unwrap_err();
            assert!(
                error.contains("rapport.xml") && error.contains("JUnit"),
                "{error}"
            );
        }
    }

    #[test]
    fn documentation_and_gigogne_files_do_not_outdate_a_report() {
        let written = SystemTime::UNIX_EPOCH;
        let later = written + std::time::Duration::from_secs(1);
        let checked = |file: &str, time| {
            let report = Report::parse("r.xml", &case("a")).unwrap();
            report
                .checked_against(written, &[(file.into(), time)])
                .outdated_by
        };
        assert_eq!(checked("docs/plan.md", later), None);
        assert_eq!(checked(".gigogne/changes/a.json", later), None);
        assert_eq!(checked("src/a.rs", written), None);
        assert_eq!(checked("src/a.rs", later), Some("src/a.rs".into()));
    }
}
