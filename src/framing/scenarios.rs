//! Les scénarios ajoutés, modifiés ou supprimés entre deux commits.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gherkin::{Feature, GherkinEnv, Step, Table};

use crate::comparison::Status;
use crate::extraction::inventory::{self, InventoryError};

/// Un scénario, tel que le développeur le lit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    /// Identifiant stable, comme `PANIER-1`.
    pub id: Option<String>,
    pub title: String,
    pub feature: String,
    /// Tout ce qui lui donne son sens, ligne par ligne : étiquettes, règle, contexte,
    /// étapes et exemples.
    pub text: Vec<String>,
    /// Composants de la carte qu'il protège, comme `billing.invoice`. C'est une déclaration : les
    /// changer ne change pas ce que dit le scénario.
    pub components: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ScenarioDelta {
    pub status: Status,
    /// Sa dernière version connue.
    pub scenario: Scenario,
    /// L'avant et l'après, ligne par ligne. Vide si le scénario n'est pas modifié.
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub status: LineStatus,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineStatus {
    Added,
    Removed,
    Unchanged,
}

/// Un fichier de scénarios que Gigogne n'a pas su lire.
#[derive(Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub file: String,
    pub reason: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ScenarioChanges {
    pub scenarios: Vec<ScenarioDelta>,
    pub unreadable: Vec<Unreadable>,
}

/// Un fichier de scénarios.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureFile {
    pub path: String,
    pub content: String,
}

/// Compare les fichiers de scénarios de deux commits.
pub fn compare(before: &[FeatureFile], after: &[FeatureFile]) -> ScenarioChanges {
    let (before, after) = (Reading::new(before), Reading::new(after));
    let shared = before.shared_ids().chain(after.shared_ids()).collect();
    let (former, current) = (before.by_key(&shared), after.by_key(&shared));

    let mut scenarios = Vec::new();
    for (key, (file, scenario)) in &current {
        let mut lines = Vec::new();
        let status = match former.iter().find(|(k, _)| k == key) {
            Some((_, (_, old))) if old.same_meaning(scenario) => continue,
            Some((_, (_, old))) => {
                lines = before_and_after(old, scenario);
                Status::Modified
            }
            // Illisible au départ : on ne sait pas si le scénario est nouveau.
            None if before.unreadable.contains_key(*file) => continue,
            None => Status::Added,
        };
        scenarios.push(ScenarioDelta {
            status,
            scenario: (*scenario).clone(),
            lines,
        });
    }
    for (key, (file, scenario)) in &former {
        let known = current.iter().any(|(k, _)| k == key);
        // Illisible à l'arrivée : on ne sait pas si le scénario a disparu.
        if !known && !after.unreadable.contains_key(*file) {
            scenarios.push(ScenarioDelta {
                status: Status::Deleted,
                scenario: (*scenario).clone(),
                lines: Vec::new(),
            });
        }
    }

    let mut unreadable = before.unreadable;
    unreadable.extend(after.unreadable);
    let unreadable = unreadable.into_iter();
    ScenarioChanges {
        scenarios,
        unreadable: unreadable
            .map(|(file, reason)| Unreadable { file, reason })
            .collect(),
    }
}

/// Les lignes de deux versions d'un scénario, celles qui sont retirées avant celles qui les
/// remplacent.
fn before_and_after(old: &Scenario, new: &Scenario) -> Vec<Line> {
    let line = |status, text: &str| Line {
        status,
        text: text.to_owned(),
    };
    let mut lines = Vec::new();
    if old.title != new.title {
        for (status, title) in [
            (LineStatus::Removed, &old.title),
            (LineStatus::Added, &new.title),
        ] {
            lines.push(line(status, &format!("Titre : {title}")));
        }
    }

    let (old, new) = (old.text.join("\n"), new.text.join("\n"));
    let (old, new): (Vec<_>, Vec<_>) = (old.lines().collect(), new.lines().collect());
    // common[i][j] : nombre de lignes que old[i..] et new[j..] ont en commun, dans l'ordre.
    let mut common = vec![vec![0; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i] == new[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            lines.push(line(LineStatus::Unchanged, new[j]));
            i += 1;
            j += 1;
        } else if i < old.len() && (j == new.len() || common[i + 1][j] >= common[i][j + 1]) {
            lines.push(line(LineStatus::Removed, old[i]));
            i += 1;
        } else {
            lines.push(line(LineStatus::Added, new[j]));
            j += 1;
        }
    }
    lines
}

/// Les scénarios changés entre deux commits du projet qui contient `path`.
pub fn read_changes(
    path: &Path,
    before: &str,
    after: &str,
) -> Result<ScenarioChanges, InventoryError> {
    let root = inventory::project_root(path)?;
    let former = inventory::read_commit(&root, before)?;
    let current = inventory::read_commit(&root, after)?;
    Ok(compare(
        &changed_files(&root, &former, &current)?,
        &changed_files(&root, &current, &former)?,
    ))
}

/// Tous les scénarios d'un commit du projet qui contient `path`.
pub fn read_all(path: &Path, revision: &str) -> Result<Vec<Scenario>, InventoryError> {
    let root = inventory::project_root(path)?;
    let commit = inventory::read_commit(&root, revision)?;
    let files = changed_files(&root, &commit, &BTreeMap::new())?;
    // Par rapport à un projet vide, tous les scénarios sont présents.
    let all = compare(&[], &files).scenarios;
    Ok(all.into_iter().map(|delta| delta.scenario).collect())
}

/// Les fichiers de scénarios d'un commit, sauf ceux qui sont identiques dans l'autre.
fn changed_files(
    root: &Path,
    commit: &BTreeMap<String, String>,
    other: &BTreeMap<String, String>,
) -> Result<Vec<FeatureFile>, InventoryError> {
    commit
        .iter()
        .filter(|(path, hash)| path.ends_with(".feature") && other.get(*path) != Some(hash))
        .map(|(path, hash)| {
            Ok(FeatureFile {
                path: path.clone(),
                content: inventory::read_blob(root, hash)?,
            })
        })
        .collect()
}

/// Ce qui distingue un scénario des autres. Le rang départage deux scénarios de même nom.
type Key = (Option<String>, String, usize);

/// Les scénarios d'un commit, avec leur fichier.
#[derive(Default)]
struct Reading {
    scenarios: Vec<(String, Scenario)>,
    /// Fichier, raison.
    unreadable: BTreeMap<String, String>,
}

impl Reading {
    fn new(files: &[FeatureFile]) -> Self {
        let mut reading = Self::default();
        for FeatureFile { path, content } in files {
            let content = content.trim_start_matches('\u{feff}').replace("\r\n", "\n");
            if content.trim().is_empty() {
                continue;
            }
            match Feature::parse(&content, GherkinEnv::default()) {
                Ok(feature) => {
                    let found = read_feature(&feature).into_iter();
                    reading.scenarios.extend(found.map(|s| (path.clone(), s)));
                }
                Err(e) => {
                    reading
                        .unreadable
                        .insert(path.clone(), explain(&e.to_string()));
                }
            }
        }
        reading
    }

    /// Les identifiants portés par plusieurs scénarios, comme un numéro de ticket.
    fn shared_ids(&self) -> impl Iterator<Item = String> {
        let mut seen = BTreeSet::new();
        let ids = self.scenarios.iter().filter_map(|(_, s)| s.id.as_ref());
        ids.filter(move |id| !seen.insert(*id)).cloned()
    }

    fn by_key(&self, shared: &BTreeSet<String>) -> Vec<(Key, (&String, &Scenario))> {
        let mut ranks = BTreeMap::new();
        self.scenarios
            .iter()
            .map(|(file, scenario)| {
                let (id, name) = match &scenario.id {
                    Some(id) if !shared.contains(id) => (Some(id.clone()), String::new()),
                    id => (
                        id.clone(),
                        format!("{}\n{}", scenario.feature, scenario.title),
                    ),
                };
                let rank = ranks.entry((id.clone(), name.clone())).or_insert(0);
                *rank += 1;
                ((id, name, *rank), (file, scenario))
            })
            .collect()
    }
}

impl Scenario {
    fn same_meaning(&self, other: &Self) -> bool {
        self.title == other.title && self.text == other.text
    }

    fn new(feature: &Feature, rule: Option<&gherkin::Rule>, scenario: &gherkin::Scenario) -> Self {
        let mut tags = scenario.tags.clone();
        let id = tags.iter().position(|tag| is_id(tag));
        let id = id.map(|i| tags.remove(i));
        tags.extend(rule.iter().flat_map(|r| r.tags.clone()));
        tags.extend(feature.tags.clone());
        let (mut components, tags): (Vec<_>, Vec<_>) =
            tags.into_iter().partition(|tag| is_component(tag));
        components.sort_unstable();
        components.dedup();

        let mut text: Vec<_> = tags.iter().map(|tag| format!("@{tag}")).collect();
        text.extend(rule.map(|r| format!("{} : {}", r.keyword.trim(), r.name)));
        let contexts = [
            &feature.background,
            &rule.and_then(|r| r.background.clone()),
        ];
        for step in contexts.into_iter().flatten().flat_map(|c| &c.steps) {
            push_step(&mut text, step);
        }
        text.extend(scenario.description.clone());
        for step in &scenario.steps {
            push_step(&mut text, step);
        }
        for examples in &scenario.examples {
            let name = examples.name.as_deref().unwrap_or_default();
            text.push(format!("{} : {name}", examples.keyword.trim()));
            text.extend(examples.tags.iter().map(|tag| format!("@{tag}")));
            push_table(&mut text, examples.table.as_ref());
        }
        Self {
            id,
            title: scenario.name.clone(),
            feature: feature.name.clone(),
            text,
            components,
        }
    }
}

fn read_feature(feature: &Feature) -> Vec<Scenario> {
    let alone = feature.scenarios.iter().map(|s| (None, s));
    let ruled = feature
        .rules
        .iter()
        .flat_map(|rule| rule.scenarios.iter().map(move |s| (Some(rule), s)));
    alone
        .chain(ruled)
        .map(|(rule, scenario)| Scenario::new(feature, rule, scenario))
        .collect()
}

fn push_step(text: &mut Vec<String>, step: &Step) {
    text.push(format!("{} {}", step.keyword.trim(), step.value));
    text.extend(step.docstring.clone());
    push_table(text, step.table.as_ref());
}

fn push_table(text: &mut Vec<String>, table: Option<&Table>) {
    let rows = table.into_iter().flat_map(|table| &table.rows);
    text.extend(rows.map(|cells| format!("| {} |", cells.join(" | "))));
}

/// Le message de la bibliothèque, « Error at 5:4: … », s'adresse à ses auteurs : on n'en garde
/// que la ligne, qui est approximative.
fn explain(error: &str) -> String {
    let line = error
        .strip_prefix("Error at ")
        .and_then(|rest| rest.split(':').next())
        .filter(|line| line.parse::<usize>().is_ok());
    let place = line.map_or(String::new(), |line| format!(" vers la ligne {line}"));
    format!("erreur de syntaxe Gherkin{place}")
}

/// `PANIER-1` : des majuscules, un tiret, un numéro.
fn is_id(tag: &str) -> bool {
    tag.rsplit_once('-').is_some_and(|(name, number)| {
        name.chars().any(char::is_uppercase)
            && !name.chars().any(char::is_lowercase)
            && !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit())
    })
}

/// Les scénarios, la documentation et les fichiers de Gigogne décrivent le code sans en être.
pub fn is_code(file: &str) -> bool {
    !file.ends_with(".feature") && !file.ends_with(".md") && !file.starts_with(".gigogne/")
}

/// `billing.invoice` : l'identifiant d'un domaine, un point, celui d'un composant.
fn is_component(tag: &str) -> bool {
    let is_name = |name: &str| {
        name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
    };
    tag.split_once('.')
        .is_some_and(|(domain, component)| is_name(domain) && is_name(component))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Status::{Added, Deleted, Modified};

    fn file(path: &str, content: &str) -> FeatureFile {
        FeatureFile {
            path: path.into(),
            content: format!("# language: fr\nFonctionnalité: Panier\n{content}"),
        }
    }

    /// Statut et nom de chaque scénario changé.
    fn changes(before: &str, after: &str) -> Vec<(Status, String)> {
        listed(&compare(
            &[file("panier.feature", before)],
            &[file("panier.feature", after)],
        ))
    }

    fn listed(changes: &ScenarioChanges) -> Vec<(Status, String)> {
        assert_eq!(changes.unreadable, []);
        let named = |d: &ScenarioDelta| d.scenario.id.clone().unwrap_or(d.scenario.title.clone());
        changes
            .scenarios
            .iter()
            .map(|d| (d.status, named(d)))
            .collect()
    }

    const TOTAL: &str = "@PANIER-1\nScénario: Total\n  Quand je paie\n  Alors je vois 10 €\n";

    #[test]
    fn everything_that_gives_a_scenario_its_meaning_counts() {
        let modified = [(Modified, "PANIER-1".to_owned())];
        let context = format!("Contexte:\n  Étant donné un client fidèle\n{TOTAL}");
        assert_eq!(changes(TOTAL, &context), modified);
        // Une étiquette peut désactiver un scénario.
        assert_eq!(changes(TOTAL, &format!("@ignore {TOTAL}")), modified);
        let ruled = |rule: &str| format!("Règle: {rule}\n{TOTAL}");
        assert_eq!(changes(&ruled("TTC"), &ruled("HT")), modified);
        let table = |value: &str| format!("{TOTAL}    | prix |\n    | {value} |\n");
        assert_eq!(changes(&table("4"), &table("5")), modified);
        let text = |value: &str| format!("{TOTAL}    \"\"\"\n    {value}\n    \"\"\"\n");
        assert_eq!(changes(&text("a"), &text("b")), modified);
    }

    #[test]
    fn unchanged_lines_keep_their_place_around_the_changes() {
        use LineStatus::{Added, Removed, Unchanged};
        let before = "@PANIER-1\nScénario: T\n  Étant donné a\n  Quand b\n  Alors c\n  Et d\n";
        let after =
            "@PANIER-1\nScénario: T\n  Étant donné a\n  Et e\n  Quand b\n  Alors f\n  Et d\n";

        let changed = compare(&[file("a", before)], &[file("a", after)]);

        let lines: Vec<_> = changed.scenarios[0]
            .lines
            .iter()
            .map(|line| (line.status, line.text.as_str()))
            .collect();
        assert_eq!(
            lines,
            [
                (Unchanged, "Étant donné a"),
                (Added, "Et e"),
                (Unchanged, "Quand b"),
                (Removed, "Alors c"),
                (Added, "Alors f"),
                (Unchanged, "Et d"),
            ]
        );
    }

    #[test]
    fn only_the_changed_line_of_a_long_text_is_shown() {
        let text = |value: &str| format!("{TOTAL}    \"\"\"\n    début\n    {value}\n    \"\"\"\n");
        let changed = compare(&[file("a", &text("x"))], &[file("a", &text("y"))]);
        let lines = changed.scenarios[0].lines.iter();
        let removed: Vec<_> = lines
            .filter(|line| line.status == LineStatus::Removed)
            .map(|line| line.text.trim())
            .collect();
        assert_eq!(removed, ["x"]);
    }

    #[test]
    fn links_to_components_are_kept_apart_from_the_meaning() {
        let linked = format!("@billing.invoice @tax.rates @ignore @v1.2 {TOTAL}");
        let found = compare(&[], &[file("panier.feature", &linked)]);
        let scenario = &found.scenarios[0].scenario;
        assert_eq!(scenario.id.as_deref(), Some("PANIER-1"));
        assert_eq!(scenario.components, ["billing.invoice", "tax.rates"]);
        assert_eq!(scenario.text[..2], ["@ignore", "@v1.2"]);
        assert_eq!(changes(TOTAL, &format!("@billing.invoice {TOTAL}")), []);
    }

    #[test]
    fn layout_and_comments_do_not_count() {
        let indented = "\n@PANIER-1\n\n  # à relire\n  Scénario: Total\n\n      Quand je paie\n      Alors je vois 10 €\n";
        assert_eq!(changes(TOTAL, indented), []);
        assert_eq!(changes(TOTAL, &TOTAL.replace('\n', "\r\n")), []);
    }

    #[test]
    fn examples_count() {
        let outline = |value: &str| {
            format!(
                "@PANIER-2\nPlan du scénario: Remise\n  Alors je vois <prix>\n  Exemples:\n    | prix |\n    | {value} |\n"
            )
        };
        assert_eq!(
            changes(&outline("4"), &outline("5")),
            [(Modified, "PANIER-2".to_owned())]
        );
    }

    #[test]
    fn without_identifiers_the_title_is_used() {
        let anonymous = |title: &str, value: &str| format!("Scénario: {title}\n  Alors {value}\n");
        assert_eq!(
            changes(&anonymous("Total", "1"), &anonymous("Total", "2")),
            [(Modified, "Total".to_owned())]
        );
        assert_eq!(
            changes(&anonymous("Total", "1"), &anonymous("Somme", "1")),
            [(Added, "Somme".to_owned()), (Deleted, "Total".to_owned())]
        );
    }

    #[test]
    fn scenarios_sharing_an_identifier_are_all_kept() {
        let shared = |titles: &[&str]| -> String {
            let one = |t: &&str| format!("@PANIER-3\nScénario: {t}\n  Alors oui\n");
            titles.iter().map(one).collect()
        };
        let changed = compare(
            &[file("a.feature", &shared(&["Un", "Deux"]))],
            &[file("a.feature", &shared(&["Zéro", "Un", "Deux"]))],
        );
        assert_eq!(listed(&changed), [(Added, "PANIER-3".to_owned())]);
        assert_eq!(changed.scenarios[0].scenario.title, "Zéro");
    }

    #[test]
    fn an_unreadable_file_hides_nothing_and_invents_nothing() {
        let broken = file(
            "panier.feature",
            "n'importe quoi\n  Scénario sans deux points",
        );
        let readable = file("panier.feature", TOTAL);

        // Ses scénarios ne sont ni supprimés, ni ajoutés : on ne sait pas.
        for (before, after) in [(&readable, &broken), (&broken, &readable)] {
            let found = compare(std::slice::from_ref(before), std::slice::from_ref(after));
            assert_eq!(found.scenarios, []);
            assert_eq!(found.unreadable.len(), 1);
            assert_eq!(found.unreadable[0].file, "panier.feature");
        }
    }

    #[test]
    fn an_empty_file_has_no_scenario() {
        let empty = FeatureFile {
            path: "vide.feature".into(),
            content: " \n".into(),
        };
        assert_eq!(compare(&[], &[empty]), ScenarioChanges::default());
    }
}
