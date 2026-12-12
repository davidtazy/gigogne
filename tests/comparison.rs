//! Scénarios d'acceptation du domaine Comparaison (`features/comparison`).

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use cucumber::{World, given, then, when};
use gigogne::comparison::{ComponentDelta, Delta, Status, compare};
use gigogne::extraction::Snapshot;
use gigogne::extraction::map::ProjectMap;

#[derive(Debug, Default, World)]
struct Project {
    /// Composant, dossier couvert.
    covered: Vec<(String, String)>,
    /// Fichier, empreinte de son contenu.
    v1: BTreeMap<String, String>,
    v2: BTreeMap<String, String>,
    delta: Delta,
}

impl Project {
    fn snapshot(&self, hashes: &BTreeMap<String, String>) -> Snapshot {
        let mut yaml = String::from("domains:\n  projet:\n    name: Projet\n    components:\n");
        for (component, path) in &self.covered {
            yaml += &format!("      {component}: {{ name: {component}, paths: [{path}] }}\n");
        }
        let files: Vec<_> = hashes.keys().cloned().collect();
        Snapshot {
            classification: ProjectMap::parse(&yaml).unwrap().classify(&files),
            hashes: hashes.clone(),
        }
    }

    fn changed(&self) -> Vec<&ComponentDelta> {
        self.delta
            .domains
            .iter()
            .flat_map(|d| &d.components)
            .collect()
    }

    fn component(&self, name: &str) -> &ComponentDelta {
        let changed = self.changed();
        let found = changed.iter().find(|c| c.name == name);
        found.unwrap_or_else(|| panic!("« {name} » absent de {:?}", self.delta))
    }
}

#[given(regex = r"^(?:une carte )?où « ([^»]+) » couvre « ([^»]+) »$")]
fn component_covers(p: &mut Project, component: String, path: String) {
    p.covered.push((component, path));
}

#[given(regex = r"^« ([^»]+) » (ajouté|supprimé|modifié) entre « v1 » et « v2 »$")]
fn file_changed(p: &mut Project, file: String, change: String) {
    if change != "ajouté" {
        p.v1.insert(file.clone(), "avant".into());
    }
    if change != "supprimé" {
        p.v2.insert(file, "après".into());
    }
}

#[given(regex = r"^« ([^»]+) » identique dans « v1 » et « v2 »$")]
fn file_unchanged(p: &mut Project, file: String) {
    p.v1.insert(file.clone(), "identique".into());
    p.v2.insert(file, "identique".into());
}

#[given(regex = r"^« ([^»]+) » déplacé vers « ([^»]+) » entre « v1 » et « v2 »$")]
fn file_moved(p: &mut Project, from: String, to: String) {
    p.v1.insert(from, "déplacé".into());
    p.v2.insert(to, "déplacé".into());
}

#[when("je compare « v1 » et « v2 »")]
fn compare_versions(p: &mut Project) {
    p.delta = compare(&p.snapshot(&p.v1), &p.snapshot(&p.v2));
}

#[then(regex = r"^« ([^»]+) » est (ajouté|supprimé)$")]
fn component_status(p: &mut Project, name: String, status: String) {
    let expected = match status.as_str() {
        "ajouté" => Status::Added,
        _ => Status::Deleted,
    };
    assert_eq!(p.component(&name).status, expected);
}

#[then(regex = r"^« ([^»]+) » est modifié, avec 1 fichier (ajouté|supprimé|modifié)$")]
fn component_modified(p: &mut Project, name: String, change: String) {
    let component = p.component(&name);
    assert_eq!(component.status, Status::Modified);
    let changes = &component.changes;
    let counts = (
        changes.added.len(),
        changes.modified.len(),
        changes.deleted.len(),
    );
    let expected = match change.as_str() {
        "ajouté" => (1, 0, 0),
        "modifié" => (0, 1, 0),
        _ => (0, 0, 1),
    };
    assert_eq!(counts, expected);
}

#[then(regex = r"^seul « ([^»]+) » apparaît$")]
fn only_component(p: &mut Project, name: String) {
    let names: Vec<_> = p.changed().iter().map(|c| c.name.clone()).collect();
    assert_eq!(names, [name]);
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/comparison")
        .await;
}
