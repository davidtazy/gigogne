//! Scénarios d'acceptation du domaine Restitution (`features/rendering`).

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use cucumber::{World, given, then, when};
use gigogne::comparison::compare;
use gigogne::extraction::Snapshot;
use gigogne::extraction::map::ProjectMap;
use gigogne::framing::results::{Report, Results};
use gigogne::framing::scenarios::{self, FeatureFile};
use gigogne::rendering::page_data::{
    PageComponent, PageData, PageLineStatus, PageOutcome, PageScenario, PageStatus,
};

#[derive(Debug, Default, World)]
struct Project {
    /// Composant, dossier couvert.
    covered: Vec<(String, String)>,
    /// Fichier, empreinte de son contenu.
    v1: BTreeMap<String, String>,
    v2: BTreeMap<String, String>,
    features_v1: Vec<FeatureFile>,
    features_v2: Vec<FeatureFile>,
    reports: Vec<Report>,
    page: PageData,
}

impl Project {
    fn snapshot(&self, hashes: &BTreeMap<String, String>) -> Snapshot {
        let mut yaml = String::from("domains:\n  projet:\n    name: Projet\n    components:\n");
        for (component, path) in &self.covered {
            yaml += &format!("      {component}: {{ name: {component}, paths: [{path}] }}\n");
        }
        let map = if self.covered.is_empty() {
            ProjectMap::single_domain("projet")
        } else {
            ProjectMap::parse(&yaml).unwrap()
        };
        let files: Vec<_> = hashes.keys().cloned().collect();
        Snapshot {
            classification: map.classify(&files),
            hashes: hashes.clone(),
        }
    }

    /// Le seul scénario changé.
    fn scenario(&self, id: &str) -> &PageScenario {
        let [feature] = self.page.scenarios.features.as_slice() else {
            panic!("une fonctionnalité attendue : {:?}", self.page.scenarios);
        };
        assert_eq!(feature.name, "Panier");
        assert_eq!(feature.scenarios.len(), 1);
        assert_eq!(feature.scenarios[0].id.as_deref(), Some(id));
        &feature.scenarios[0]
    }

    fn component(&self, name: &str) -> &PageComponent {
        let mut components = self.page.domains.iter().flat_map(|d| &d.components);
        let found = components.find(|c| c.name == name);
        found.unwrap_or_else(|| panic!("« {name} » absent de {:?}", self.page))
    }
}
#[given(regex = r"^(?:une carte )?où « ([^»]+) » couvre « ([^»]+) »$")]
fn component_covers(p: &mut Project, component: String, path: String) {
    p.covered.push((component, path));
}

#[given(regex = r"^« ([^»]+) » (ajouté|supprimé|modifié) entre « v1 » et « v2 »$")]
fn file_changed(p: &mut Project, file: String, change: String) {
    if is_scenario(&file) {
        assert_eq!(change, "ajouté");
        p.features_v2.push(feature(&file, &["Quand je paie"]));
        return;
    }
    if change != "ajouté" {
        p.v1.insert(file.clone(), "avant".into());
    }
    if change != "supprimé" {
        p.v2.insert(file, "après".into());
    }
}

#[given(regex = r"^« ([^»]+) » identique dans « v1 » et « v2 »$")]
fn file_unchanged(p: &mut Project, file: String) {
    if is_scenario(&file) {
        p.features_v1.push(feature(&file, &["Quand je paie"]));
        p.features_v2 = p.features_v1.clone();
        return;
    }
    p.v1.insert(file.clone(), "identique".into());
    p.v2.insert(file, "identique".into());
}

/// `PANIER-1` est un scénario, `src/total.rs` un fichier.
fn is_scenario(name: &str) -> bool {
    !name.contains('.')
}

/// Un fichier qui contient un seul scénario.
fn feature(id: &str, steps: &[&str]) -> FeatureFile {
    let steps = steps.join("\n    ");
    FeatureFile {
        path: "panier.feature".into(),
        content: format!(
            "# language: fr\nFonctionnalité: Panier\n  @{id}\n  Scénario: Payer\n    {steps}\n"
        ),
    }
}

#[given(
    regex = r"^« ([^»]+) » ajouté entre « v1 » et « v2 », avec les étapes « ([^»]+) » et « ([^»]+) »$"
)]
fn scenario_added(p: &mut Project, id: String, first: String, second: String) {
    p.features_v2.push(feature(&id, &[&first, &second]));
}

#[given(regex = r"^« ([^»]+) » qui attend « ([^»]+) » dans « v1 » et « ([^»]+) » dans « v2 »$")]
fn value_changed(p: &mut Project, id: String, before: String, after: String) {
    p.features_v1
        .push(feature(&id, &[&format!("Alors je vois {before}")]));
    p.features_v2
        .push(feature(&id, &[&format!("Alors je vois {after}")]));
}

#[given(regex = r"^« ([^»]+) » illisible dans « v2 »$")]
fn unreadable_file(p: &mut Project, path: String) {
    p.features_v2.push(FeatureFile {
        path,
        content: "Ceci n'est pas une fonctionnalité".into(),
    });
}

#[given(regex = r"^un rapport où le test de « ([^»]+) » a échoué$")]
fn failed_test(p: &mut Project, id: String) {
    let xml = format!("<testsuite><testcase name=\"{id}\"><failure/></testcase></testsuite>");
    p.reports.push(Report::parse("rapport.xml", &xml).unwrap());
}

#[given("aucun rapport de tests")]
fn no_report(p: &mut Project) {
    assert!(p.reports.is_empty());
}

#[given(regex = r"^un rapport « ([^»]+) », périmé par « ([^»]+) »$")]
fn outdated_report(p: &mut Project, name: String, file: String) {
    let mut report = Report::parse(&name, "<testsuite/>").unwrap();
    report.outdated_by = Some(file);
    p.reports.push(report);
}
#[when("je demande les données de la page entre « v1 » et « v2 »")]
fn ask_for_page_data(p: &mut Project) {
    let (before, after) = (p.snapshot(&p.v1), p.snapshot(&p.v2));
    let delta = compare(&before, &after);
    let changes = scenarios::compare(&p.features_v1, &p.features_v2);
    let all = scenarios::compare(&[], &p.features_v2).scenarios;
    let all = all.into_iter().map(|delta| delta.scenario).collect();
    let results = (!p.reports.is_empty()).then(|| Results::new(all, p.reports.clone()));
    p.page = PageData::new("v1", "v2", &delta, &after.classification)
        .with_scenarios(&changes, results.as_ref());
}

#[then(regex = r"^« ([^»]+) » y est modifié, avec le fichier modifié « ([^»]+) »$")]
fn component_lists_file(p: &mut Project, name: String, file: String) {
    let component = p.component(&name);
    assert_eq!(component.status, PageStatus::Modified);
    assert_eq!(component.files.modified, [file]);
}

#[then(regex = r"^« ([^»]+) » y est inchangé, avec (\d+) fichiers?$")]
fn component_unchanged(p: &mut Project, name: String, count: usize) {
    let component = p.component(&name);
    assert_eq!(component.status, PageStatus::Unchanged);
    assert_eq!(component.file_count, count);
}

#[then(regex = r"^« ([^»]+) » y est non rangé et supprimé$")]
fn file_unmapped_and_deleted(p: &mut Project, file: String) {
    assert_eq!(p.page.unmapped.deleted, [file]);
}

#[then(regex = r"^« ([^»]+) » y est ajouté, avec ses 2 étapes$")]
fn scenario_is_complete(p: &mut Project, id: String) {
    let scenario = p.scenario(&id);
    assert_eq!(scenario.status, PageStatus::Added);
    let lines: Vec<_> = scenario
        .lines
        .iter()
        .map(|line| line.text.as_str())
        .collect();
    assert_eq!(lines, ["Quand je paie", "Alors je reçois un reçu"]);
}

#[then(regex = r"^« ([^»]+) » y est modifié, avec « ([^»]+) » retiré et « ([^»]+) » ajouté$")]
fn scenario_shows_before_and_after(p: &mut Project, id: String, before: String, after: String) {
    let scenario = p.scenario(&id);
    assert_eq!(scenario.status, PageStatus::Modified);
    let lines = scenario.lines.iter();
    let lines: Vec<_> = lines.map(|line| (line.status, line.text.clone())).collect();
    let expected = [
        (PageLineStatus::Removed, format!("Alors je vois {before}")),
        (PageLineStatus::Added, format!("Alors je vois {after}")),
    ];
    assert_eq!(lines, expected);
}

#[then(regex = r"^« ([^»]+) » y est signalé comme illisible$")]
fn file_is_unreadable(p: &mut Project, path: String) {
    let unreadable = p.page.scenarios.unreadable.iter();
    let files: Vec<_> = unreadable.map(|u| u.file.as_str()).collect();
    assert_eq!(files, [path]);
}

#[then(regex = r"^« ([^»]+) » y est échoué$")]
fn scenario_failed(p: &mut Project, id: String) {
    assert_eq!(p.scenario(&id).outcome, Some(PageOutcome::Failed));
}

#[then(regex = r"^« ([^»]+) » y est sans résultat$")]
fn scenario_without_result(p: &mut Project, id: String) {
    assert_eq!(p.scenario(&id).outcome, None);
    assert!(p.page.results.is_none());
}

#[then(regex = r"^« ([^»]+) » y est une régression$")]
fn scenario_is_a_regression(p: &mut Project, id: String) {
    let results = p.page.results.as_ref().expect("résultats absents");
    let ids: Vec<_> = results
        .regressions
        .iter()
        .map(|r| r.id.as_deref())
        .collect();
    assert_eq!(ids, [Some(id.as_str())]);
}

#[then(regex = r"^« ([^»]+) » y est périmé, à cause de « ([^»]+) »$")]
fn report_is_outdated(p: &mut Project, name: String, file: String) {
    let results = p.page.results.as_ref().expect("résultats absents");
    let outdated = results.outdated.iter().map(|o| (&o.report, &o.file));
    assert_eq!(outdated.collect::<Vec<_>>(), [(&name, &file)]);
}
#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/rendering")
        .await;
}
