//! Scénarios d'acceptation des résultats de tests (`features/results`).

#![allow(clippy::unwrap_used)]

use std::time::{Duration, SystemTime};

use cucumber::{World, given, then, when};
use gigogne::framing::results::{Outcome, Report, Results};
use gigogne::framing::scenarios::{Scenario, ScenarioChanges};

#[derive(Debug, Default, World)]
struct Project {
    scenarios: Vec<Scenario>,
    /// Les cas de test du rapport, en XML.
    cases: String,
    /// Fichier modifié après le rapport.
    modified: Option<String>,
    results: Results,
}

impl Project {
    fn add_scenario(&mut self, id: &str) {
        self.scenarios.push(Scenario {
            id: Some(id.to_owned()),
            title: "Payer".into(),
            feature: "Panier".into(),
            text: vec!["Quand je paie".into()],
            components: Vec::new(),
        });
    }

    fn add_case(&mut self, id: &str, result: &str) {
        let failure = if result == "échoué" {
            "<failure/>"
        } else {
            ""
        };
        self.cases += &format!("<testcase name=\"{id} · Payer\">{failure}</testcase>");
    }

    fn outcome(&self, id: &str) -> Outcome {
        let mut outcomes = self.results.outcomes.iter();
        let found = outcomes.find(|(s, _)| s.id.as_deref() == Some(id));
        found.unwrap().1
    }
}

#[given(regex = r"^le scénario « ([^»]+) »(?:, que l'évolution n'a pas changé)?$")]
fn a_scenario(p: &mut Project, id: String) {
    p.add_scenario(&id);
}

#[given(regex = r"^un rapport où le test de « ([^»]+) » a (réussi|échoué)$")]
fn one_test(p: &mut Project, id: String, result: String) {
    if p.scenarios.is_empty() {
        p.add_scenario(&id);
    }
    p.add_case(&id, &result);
}

#[given(regex = r"^un rapport où un test de « ([^»]+) » a réussi et un autre a échoué$")]
fn two_tests(p: &mut Project, id: String) {
    p.add_case(&id, "échoué");
    p.add_case(&id, "réussi");
}

#[given(regex = r"^un rapport sans test de « ([^»]+) »$")]
fn no_test(p: &mut Project, _id: String) {
    p.add_case("AUTRE-1", "réussi");
}

#[given(regex = r"^« ([^»]+) » modifié après ce rapport$")]
fn file_modified_later(p: &mut Project, file: String) {
    p.modified = Some(file);
}

#[when("je demande les résultats")]
fn ask_for_results(p: &mut Project) {
    let written = SystemTime::UNIX_EPOCH;
    let files: Vec<_> = p
        .modified
        .iter()
        .map(|file| (file.clone(), written + Duration::from_secs(1)))
        .collect();
    let xml = format!("<testsuite name=\"tests\">{}</testsuite>", p.cases);
    let report = Report::parse("rapport.xml", &xml).unwrap();
    let report = report.checked_against(written, &files);
    p.results = Results::new(p.scenarios.clone(), vec![report]);
}

#[then(regex = r"^« ([^»]+) » est (réussi|échoué|non testé|à relancer)$")]
fn scenario_outcome(p: &mut Project, id: String, outcome: String) {
    let expected = match outcome.as_str() {
        "réussi" => Outcome::Passed,
        "échoué" => Outcome::Failed,
        "non testé" => Outcome::Untested,
        _ => Outcome::Outdated,
    };
    assert_eq!(p.outcome(&id), expected);
}

#[then(regex = r"^« ([^»]+) » est signalé comme échoué$")]
fn regression_is_reported(p: &mut Project, id: String) {
    // L'évolution n'a changé aucun scénario.
    let regressions = p.results.regressions(&ScenarioChanges::default());
    let ids: Vec<_> = regressions.iter().map(|s| s.id.as_deref()).collect();
    assert_eq!(ids, [Some(id.as_str())]);
}

#[then(regex = r"^« ([^»]+) » est cité comme raison$")]
fn file_is_the_reason(p: &mut Project, file: String) {
    assert_eq!(p.results.reports[0].outdated_by, Some(file));
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/results")
        .await;
}
