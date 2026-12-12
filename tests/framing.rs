//! Scénarios d'acceptation du domaine Cadrage (`features/framing`).

use cucumber::{World, given, then, when};
use gigogne::comparison::Status;
use gigogne::framing::scenarios::{FeatureFile, LineStatus, ScenarioChanges, compare};

#[derive(Debug, Default, World)]
struct Project {
    v1: Vec<FeatureFile>,
    v2: Vec<FeatureFile>,
    changes: ScenarioChanges,
}

impl Project {
    /// Les lignes de ce statut, dans le seul scénario changé.
    fn lines(&self, id: &str, status: LineStatus) -> Vec<&str> {
        assert_eq!(self.changes.scenarios.len(), 1);
        let delta = &self.changes.scenarios[0];
        assert_eq!(delta.scenario.id.as_deref(), Some(id));
        let lines = delta.lines.iter().filter(|line| line.status == status);
        lines.map(|line| line.text.as_str()).collect()
    }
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

#[given(regex = r"^« ([^»]+) » qui perd l'étape « ([^»]+) » entre « v1 » et « v2 »$")]
fn step_removed(p: &mut Project, id: String, line: String) {
    let after = feature("achat.feature", &id, "10 €");
    let mut before = after.clone();
    before.content += &format!("    {line}\n");
    p.v1.push(before);
    p.v2.push(after);
}

#[given(regex = r"^« ([^»]+) » renommé de « ([^»]+) » en « ([^»]+) »$")]
fn scenario_renamed(p: &mut Project, id: String, before: String, after: String) {
    let titled = |title: &str| {
        let mut file = feature("achat.feature", &id, "10 €");
        file.content = file
            .content
            .replace("Scénario: Payer", &format!("Scénario: {title}"));
        file
    };
    p.v1.push(titled(&before));
    p.v2.push(titled(&after));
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

#[then(regex = r"^« ([A-Z]+-\d+) » montre « ([^»]+) » retiré et « ([^»]+) » ajouté$")]
fn shows_replacement(p: &mut Project, id: String, removed: String, added: String) {
    assert_eq!(
        p.lines(&id, LineStatus::Removed),
        [format!("Alors je vois « {removed} »")]
    );
    assert_eq!(
        p.lines(&id, LineStatus::Added),
        [format!("Alors je vois « {added} »")]
    );
}

#[then("ses autres lignes sont inchangées")]
fn other_lines_unchanged(p: &mut Project) {
    assert_eq!(
        p.lines("PANIER-1", LineStatus::Unchanged),
        ["Quand je paie"]
    );
}

#[then(regex = r"^« ([A-Z]+-\d+) » montre « ([^»]+) » retiré$")]
fn shows_removal(p: &mut Project, id: String, line: String) {
    assert_eq!(p.lines(&id, LineStatus::Removed), [line]);
    assert!(p.lines(&id, LineStatus::Added).is_empty());
}

#[then(regex = r"^« ([A-Z]+-\d+) » montre l'ancien et le nouveau titre$")]
fn shows_both_titles(p: &mut Project, id: String) {
    assert_eq!(
        p.lines(&id, LineStatus::Removed),
        ["Titre : Livraison offerte"]
    );
    assert_eq!(
        p.lines(&id, LineStatus::Added),
        ["Titre : Livraison payante"]
    );
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/framing")
        .await;
}
