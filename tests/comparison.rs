//! Scénarios d'acceptation du domaine Comparaison (`features/comparison`).

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use cucumber::{World, given, then, when};
use gigogne::comparison::flows::{self, FlowDelta};
use gigogne::comparison::paths::{self, PathDelta};
use gigogne::comparison::{ComponentDelta, Delta, Status, compare};
use gigogne::extraction::Snapshot;
use gigogne::extraction::map::{Classification, ProjectMap};

#[derive(Debug, Default, World)]
struct Project {
    /// Composant, dossier couvert.
    covered: Vec<(String, String)>,
    /// Fichier, empreinte de son contenu.
    v1: BTreeMap<String, String>,
    v2: BTreeMap<String, String>,
    delta: Delta,
    /// Expéditeur, destinataire et, s'il y a un flux, ses données.
    flows_v1: Vec<(String, String, Option<String>)>,
    flows_v2: Vec<(String, String, Option<String>)>,
    changes: Vec<FlowDelta>,
    /// Composant et chemin, dans la carte de départ et dans celle de la branche.
    map_v1: Vec<(String, String)>,
    map_v2: Vec<(String, String)>,
    moved: Vec<PathDelta>,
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

#[given(
    regex = r"^(?:que )?« ([^»]+) » (?:n'envoie rien|envoie « ([^»]+) ») à « ([^»]+) » dans « (v1|v2) »$"
)]
fn domain_sends(p: &mut Project, from: String, data: String, to: String, version: String) {
    let flows = if version == "v1" {
        &mut p.flows_v1
    } else {
        &mut p.flows_v2
    };
    flows.push((from, to, (!data.is_empty()).then_some(data)));
}

/// Une carte sans fichier, dont les identifiants sont les noms.
fn map_with(flows: &[(String, String, Option<String>)]) -> Classification {
    let mut yaml = String::from("domains:\n");
    for (from, to, data) in flows {
        let sends = data
            .as_ref()
            .map(|data| format!("sends: {{ {to}: {data} }}, "));
        let sends = sends.unwrap_or_default();
        yaml += &format!("  {from}: {{ name: {from}, {sends}components: {{}} }}\n");
        yaml += &format!("  {to}: {{ name: {to}, components: {{}} }}\n");
    }
    ProjectMap::parse(&yaml).unwrap().classify(&[])
}

#[when("je compare les flux de « v1 » et « v2 »")]
fn compare_flows(p: &mut Project) {
    p.changes = flows::compare(&map_with(&p.flows_v1), &map_with(&p.flows_v2));
}

#[then(
    regex = r"^le flux de « ([^»]+) » à « ([^»]+) » est (ajouté|supprimé|modifié)(?:, de « ([^»]+) » à « ([^»]+) »)?$"
)]
fn flow_changed(
    p: &mut Project,
    from: String,
    to: String,
    status: String,
    former: String,
    data: String,
) {
    let [flow] = p.changes.as_slice() else {
        panic!("un seul flux changé attendu : {:?}", p.changes);
    };
    let expected = match status.as_str() {
        "ajouté" => Status::Added,
        "supprimé" => Status::Deleted,
        _ => Status::Modified,
    };
    assert_eq!((&flow.from.name, &flow.to.name), (&from, &to));
    assert_eq!(flow.status, expected);
    assert_eq!(flow.former.clone().unwrap_or_default(), former);
    if !data.is_empty() {
        assert_eq!(flow.data, data);
    }
}

#[then("aucun flux n'a changé")]
fn no_flow_changed(p: &mut Project) {
    assert!(p.changes.is_empty(), "{:?}", p.changes);
}

#[given(regex = r"^un composant (\S+) qui couvre « ([^»]+) »$")]
fn a_component_covers(p: &mut Project, component: String, path: String) {
    p.map_v1.push((component, path));
}

#[given(regex = r"^un chemin « ([^»]+) » rangé dans (\S+)$")]
fn a_path_belongs(p: &mut Project, path: String, component: String) {
    p.map_v1.push((component, path));
}

#[given("une branche qui modifie seulement du code")]
fn only_code_changes(p: &mut Project) {
    p.map_v1.push(("Facture".into(), "src/billing".into()));
    p.map_v2 = p.map_v1.clone();
}

#[when(regex = r"^la branche le remplace par « ([^»]+) »$")]
fn branch_replaces_path(p: &mut Project, path: String) {
    p.map_v2.push((p.map_v1[0].0.clone(), path));
    compare_paths(p);
}

#[when(regex = r"^la branche le range dans (\S+)$")]
fn branch_moves_path(p: &mut Project, component: String) {
    p.map_v2.push((component, p.map_v1[0].1.clone()));
    compare_paths(p);
}

#[when("je demande le constat")]
fn compare_paths(p: &mut Project) {
    // Les deux cartes ont les mêmes composants, avec ou sans chemin.
    let map = |paths: &[(String, String)]| {
        let mut yaml = String::from("domains:\n  d:\n    name: D\n    components:\n");
        for name in ["Projet", "Facture", "Envoi"] {
            let own = paths.iter().filter(|(component, _)| component == name);
            let own: Vec<_> = own.map(|(_, path)| path.as_str()).collect();
            let own = own.join(", ");
            yaml += &format!("      {name}: {{ name: {name}, paths: [{own}] }}\n");
        }
        ProjectMap::parse(&yaml).unwrap()
    };
    p.moved = paths::compare(&map(&p.map_v1), &map(&p.map_v2));
}

/// Les changements de chaque composant : nom, chemins retirés, chemins ajoutés.
fn moves(p: &Project) -> Vec<(&str, String, String)> {
    let moves = p.moved.iter();
    let moves = moves.map(|m| (&*m.component, m.removed.join(", "), m.added.join(", ")));
    moves.collect()
}

#[then(regex = r"^le constat montre « ([^»]+) » retiré et « ([^»]+) » ajouté à (\S+)$")]
fn paths_replaced(p: &mut Project, removed: String, added: String, component: String) {
    assert_eq!(moves(p), [(component.as_str(), removed, added)]);
}

#[then(regex = r"^le constat montre « ([^»]+) » retiré de (\S+) et ajouté à (\S+)$")]
fn path_moved(p: &mut Project, path: String, from: String, to: String) {
    let mut moves = moves(p);
    moves.sort_by_key(|(name, ..)| *name != from);
    let nothing = String::new;
    assert_eq!(
        moves,
        [
            (from.as_str(), path.clone(), nothing()),
            (to.as_str(), nothing(), path)
        ]
    );
}

#[then("il ne parle pas des chemins de la carte")]
fn no_path_changed(p: &mut Project) {
    assert!(p.moved.is_empty(), "{:?}", p.moved);
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/comparison")
        .await;
}
