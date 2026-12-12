//! Scénarios d'acceptation du domaine Cadrage (`features/framing`).

use cucumber::{World, given, then, when};
use gigogne::comparison::Status;
use gigogne::framing::scenarios::{FeatureFile, ScenarioChanges, compare};

#[derive(Debug, Default, World)]
struct Project {
    v1: Vec<FeatureFile>,
    v2: Vec<FeatureFile>,
    changes: ScenarioChanges,
}

/// Un fichier qui contient un seul scénario, avec le montant attendu.
fn feature(path: &str, id: &str, amount: &str) -> FeatureFile {
    let content = format!(
        "# language: fr\nFonctionnalité: Panier\n\n  @{id}\n  Scénario: Payer\n    \
         Quand je paie\n    Alors je vois « {amount} »\n"
    );
    FeatureFile {
        path: path.into(),
        content,
    }
}

#[given(regex = r"^le scénario « ([^»]+) » (ajouté|supprimé) entre « v1 » et « v2 »$")]
fn scenario_changed(p: &mut Project, id: String, change: String) {
    let commit = if change == "ajouté" {
        &mut p.v2
    } else {
        &mut p.v1
    };
    commit.push(feature("achat.feature", &id, "10 €"));
}

#[given(regex = r"^« ([^»]+) » qui attend « ([^»]+) » dans « v1 » et « ([^»]+) » dans « v2 »$")]
fn value_changed(p: &mut Project, id: String, before: String, after: String) {
    p.v1.push(feature("achat.feature", &id, &before));
    p.v2.push(feature("achat.feature", &id, &after));
}

#[given(regex = r"^« ([^»]+) » déplacé, sans autre changement, entre « v1 » et « v2 »$")]
fn scenario_moved(p: &mut Project, id: String) {
    p.v1.push(feature("ancien.feature", &id, "10 €"));
    p.v2.push(feature("nouveau/lieu.feature", &id, "10 €"));
}

#[given(regex = r"^« ([^»]+) » illisible dans « v2 »$")]
fn unreadable_file(p: &mut Project, path: String) {
    p.v2.push(FeatureFile {
        path,
        content: "Ceci n'est pas une fonctionnalité".into(),
    });
}

#[when("je demande les scénarios entre « v1 » et « v2 »")]
fn ask_for_scenarios(p: &mut Project) {
    p.changes = compare(&p.v1, &p.v2);
}

#[then(regex = r"^« ([A-Z]+-\d+) » est (ajouté|modifié|supprimé)$")]
fn scenario_has_status(p: &mut Project, id: String, status: String) {
    let expected = match status.as_str() {
        "ajouté" => Status::Added,
        "modifié" => Status::Modified,
        _ => Status::Deleted,
    };
    let found: Vec<_> = p
        .changes
        .scenarios
        .iter()
        .map(|d| (d.scenario.id.as_deref(), d.status))
        .collect();
    assert_eq!(found, [(Some(id.as_str()), expected)]);
}

#[then("aucun scénario n'a changé")]
fn nothing_changed(p: &mut Project) {
    assert_eq!(p.changes, ScenarioChanges::default());
}

#[then(regex = r"^« ([^»]+) » est signalé comme illisible$")]
fn file_is_reported(p: &mut Project, path: String) {
    let files: Vec<_> = p.changes.unreadable.iter().map(|u| &u.file).collect();
    assert_eq!(files, [&path]);
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/framing")
        .await;
}
