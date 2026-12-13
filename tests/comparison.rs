//! Scénarios d'acceptation du domaine Comparaison (`features/comparison`).

#![allow(clippy::unwrap_used)]

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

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
    /// Composants et scénarios annoncés. Absent si la branche n'a pas d'intention.
    intent: Option<(Vec<String>, Vec<String>)>,
    /// Ce que répond `gigogne diff`.
    answer: String,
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
fn ask_for_the_delta(p: &mut Project) {
    if p.map_v1.is_empty() {
        diff_branch(p, &["src/billing/a"], &[]);
    } else {
        compare_paths(p);
    }
}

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

const MAP: &str = "\
domains:
  billing: { name: Facturation, components: { invoice: { name: Facture, paths: [src/billing, features] } } }
  mail: { name: Courrier, components: { send: { name: Envoi, paths: [src/mail] } } }
  shared: { name: Socle, components: { project: { name: Projet, paths: [.gigogne] } } }
";

/// Lance `gigogne diff` dans un vrai dépôt, après une branche qui change ces fichiers et
/// ajoute ces scénarios.
fn diff_branch(p: &mut Project, files: &[&str], scenarios: &[String]) {
    let dir = tempfile::TempDir::new().unwrap();
    let write = |file: &str, content: &str| {
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    };
    write(".gigogne/domains.yml", MAP);
    write("src/billing/a", "avant");
    write("src/mail/a", "avant");
    git(dir.path(), &["init", "-q"]);
    commit(dir.path(), "v1");

    for file in files {
        write(file, "après");
    }
    if !scenarios.is_empty() {
        let mut feature = String::from("# language: fr\nFonctionnalité: F\n");
        for id in scenarios {
            feature += &format!("  @{id}\n  Scénario: Titre de {id}\n    Quand j'agis\n");
        }
        write("features/f.feature", &feature);
    }
    if let Some((expected, announced)) = &p.intent {
        let intent = format!(
            r#"{{"goal": "Essayer", "expected": {expected:?}, "scenarios": {announced:?}}}"#
        );
        write(".gigogne/changes/essai.json", &intent);
    }
    commit(dir.path(), "v2");

    let output = Command::new(env!("CARGO_BIN_EXE_gigogne"))
        .args(["diff", "v1"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    p.answer = String::from_utf8(output.stdout).unwrap();
}

fn commit(root: &Path, tag: &str) {
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", tag]);
    git(root, &["tag", tag]);
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .arg("-C")
        .arg(root)
        .args(args)
        .status();
    assert!(status.unwrap().success(), "git {args:?}");
}

/// Les lignes du bloc des écarts, sans leurs espaces en trop.
fn gaps(p: &Project) -> Vec<String> {
    let block = p.answer.split("\n\n").next().unwrap();
    let mut lines = block.lines().map(|line| {
        let words: Vec<_> = line.split_whitespace().collect();
        words.join(" ")
    });
    let title = lines.next().unwrap();
    assert!(title.starts_with("ÉCARTS AVEC L'INTENTION"), "{}", p.answer);
    lines.collect()
}

#[given(regex = r"^une intention qui annonce (?:« ([^»]+) »)?(?: et )?(?:le scénario (\S+))?$")]
fn an_intent(p: &mut Project, component: String, scenario: String) {
    let one = |text: String| if text.is_empty() { vec![] } else { vec![text] };
    let component = component.replace("Facture", "billing.invoice");
    p.intent = Some((one(component), one(scenario)));
}

#[given("une branche sans intention")]
fn no_intent(p: &mut Project) {
    assert!(p.intent.is_none());
}

#[when(regex = r"^la branche (?:ne change que|change) « ([^»]+) »(?: et « ([^»]+) »)?$")]
fn branch_changes(p: &mut Project, first: String, second: String) {
    let file = |name: &str| match name {
        "Facture" => "src/billing/a",
        "Envoi" => "src/mail/a",
        _ => panic!("composant inconnu : {name}"),
    };
    let names = [first, second];
    let files = names.iter().filter(|name| !name.is_empty());
    diff_branch(p, &files.map(|name| file(name)).collect::<Vec<_>>(), &[]);
}

#[when(regex = r"^la branche ajoute (\S+) et (\S+)$")]
fn branch_adds_scenarios(p: &mut Project, first: String, second: String) {
    diff_branch(p, &[], &[first, second]);
}

#[then("« Envoi » est signalé comme non annoncé")]
fn mail_is_unannounced(p: &mut Project) {
    assert_eq!(gaps(p), ["Non annoncé Courrier / Envoi"]);
}

#[then(regex = r"^(\S+-\d+) est signalé comme non annoncé$")]
fn scenario_is_unannounced(p: &mut Project, id: String) {
    let gaps = gaps(p);
    let gaps: Vec<_> = gaps.iter().filter(|gap| gap.contains("Scénario")).collect();
    assert_eq!(gaps, [&format!("Scénario non annoncé {id} Titre de {id}")]);
}

#[then(regex = r"^(\S+) est signalé comme annoncé, mais absent$")]
fn scenario_is_missing(p: &mut Project, id: String) {
    assert_eq!(gaps(p), [format!("Scénario annoncé, absent {id}")]);
}

#[then("le constat dit qu'il n'y a aucun écart")]
fn no_gap(p: &mut Project) {
    let title = p.answer.lines().next().unwrap();
    assert_eq!(title, "ÉCARTS AVEC L'INTENTION  aucun");
}

#[then("il dit que les écarts ne peuvent pas être calculés")]
fn gaps_are_unknown(p: &mut Project) {
    let title = p.answer.lines().next().unwrap();
    assert_eq!(
        title,
        "ÉCARTS AVEC L'INTENTION  non calculés : la branche n'a pas d'intention"
    );
}

/// Deux fonctions du même script, dans deux domaines.
const SCRIPT_MAP: &str = "\
domains:
  billing:
    name: Facturation
    components:
      invoice: { name: Facture, paths: [facture.py, 'facture.py#total'] }
  mailing:
    name: Courrier
    components:
      mailer: { name: Envoi, paths: ['facture.py#send'] }
  shared:
    name: Socle
    components:
      project: { name: Projet, paths: [.gigogne] }
";

fn script(total: &str) -> String {
    format!("import os\n\ndef total():\n    return {total}\n\ndef send():\n    return 2\n")
}

#[given("un script « facture.py » où « Facture » couvre « total » et « Envoi » couvre « send »")]
fn script_in_two_domains(p: &mut Project) {
    p.covered = vec![("facture.py".into(), script("1"))];
}

#[given("un commit suivant qui ne change que le contenu de « total »")]
fn only_total_changes(p: &mut Project) {
    // Plus long qu'avant : « send » n'est plus aux mêmes lignes.
    let longer = script("1").replace("return 1", "price = 1\n    return price");
    p.covered.push(("facture.py".into(), longer));
}

#[when("je compare les deux commits")]
fn compare_commits(p: &mut Project) {
    let dir = tempfile::TempDir::new().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    fs::create_dir(root.join(".gigogne")).unwrap();
    fs::write(root.join(".gigogne/domains.yml"), SCRIPT_MAP).unwrap();
    for (position, (file, content)) in p.covered.iter().enumerate() {
        fs::write(root.join(file), content).unwrap();
        commit(root, &format!("v{}", position + 1));
    }
    let output = Command::new(env!("CARGO_BIN_EXE_gigogne"))
        .args(["diff", "v1"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    p.answer = String::from_utf8(output.stdout).unwrap();
}

#[then("« Facture » est modifié")]
fn invoice_is_modified(p: &mut Project) {
    let answer = &p.answer;
    let line = answer.lines().find(|line| line.contains("Facture "));
    assert!(
        line.is_some_and(|l| l.contains("modifié") && l.contains("1 modifié")),
        "{answer}"
    );
}

#[then("« Envoi » n'a pas changé")]
fn mailer_is_unchanged(p: &mut Project) {
    let answer = &p.answer;
    assert!(
        !answer.contains("Courrier") && !answer.contains("Envoi"),
        "{answer}"
    );
}

#[tokio::main]
async fn main() {
    support::run::<Project>("features/comparison").await;
}
