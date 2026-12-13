//! L'intention : ce que l'agent annonce vouloir changer, avant de coder.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Deserializer};

use super::scenarios::Unreadable;
use crate::extraction::inventory::{self, InventoryError};

/// Dossier des intentions, depuis la racine du projet.
const FOLDER: &str = ".gigogne/changes/";

/// Les autres champs du fichier s'adressent au développeur.
#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Intent {
    /// Ce que l'évolution apporte. Plusieurs si la branche a plusieurs intentions.
    #[serde(default, rename = "goal", deserialize_with = "one_goal")]
    pub goals: Vec<String>,
    /// Les travaux prévus, en phrases simples.
    #[serde(default)]
    pub work: Vec<String>,
    /// Composants annoncés, comme `billing.invoice`.
    #[serde(default)]
    pub expected: BTreeSet<String>,
    /// Identifiants des scénarios annoncés.
    #[serde(default)]
    pub scenarios: BTreeSet<String>,
}

fn one_goal<'de, D: Deserializer<'de>>(source: D) -> Result<Vec<String>, D::Error> {
    Ok(vec![String::deserialize(source)?])
}

/// Le budget mental d'une évolution : ce qu'elle annonce, et la limite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub domains: Share,
    pub components: Share,
    pub scenarios: Share,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share {
    pub used: usize,
    pub limit: usize,
}

impl Intent {
    pub fn budget(&self) -> Budget {
        // Le Socle sert à tous les domaines : il ne compte pas comme un domaine de plus.
        let domains = self.expected.iter().filter_map(|id| id.split('.').next());
        let domains: BTreeSet<_> = domains.filter(|domain| *domain != "shared").collect();
        let share = |used, limit| Share { used, limit };
        Budget {
            domains: share(domains.len(), 1),
            components: share(self.expected.len(), 3),
            scenarios: share(self.scenarios.len(), 5),
        }
    }
}

/// Ce qu'on sait de l'intention d'une branche.
#[derive(Debug, PartialEq, Eq)]
pub enum Declared {
    Intent(Intent),
    Nothing,
    Unreadable(Unreadable),
}

/// Vrai si ce fichier est une intention.
pub fn is_intent(file: &str) -> bool {
    is_json_of(FOLDER, file)
}

/// Vrai si ce fichier JSON est directement dans ce dossier.
pub(super) fn is_json_of(folder: &str, file: &str) -> bool {
    let name = file.strip_prefix(folder);
    name.is_some_and(|name| name.ends_with(".json") && !name.contains('/'))
}

/// Les intentions que la branche ajoute ou modifie, réunies en une seule.
pub fn read(path: &Path, before: &str, after: &str) -> Result<Declared, InventoryError> {
    Ok(merge(changed_files(path, before, after, is_intent)?))
}

/// Le contenu et le nom des fichiers de cette sorte, ajoutés ou modifiés entre deux commits.
pub(super) fn changed_files(
    path: &Path,
    before: &str,
    after: &str,
    is_kept: fn(&str) -> bool,
) -> Result<Vec<(String, String)>, InventoryError> {
    let root = inventory::project_root(path)?;
    let former = inventory::read_commit(&root, before)?;
    let mut files = Vec::new();
    for (file, hash) in inventory::read_commit(&root, after)? {
        if is_kept(&file) && former.get(&file) != Some(&hash) {
            files.push((inventory::read_blob(&root, &hash)?, file));
        }
    }
    Ok(files)
}

/// Réunit des intentions, données par leur contenu et leur fichier.
fn merge(files: Vec<(String, String)>) -> Declared {
    if files.is_empty() {
        return Declared::Nothing;
    }
    let mut all = Intent::default();
    for (content, file) in files {
        match serde_json::from_str::<Intent>(&content) {
            Ok(intent) => {
                all.goals.extend(intent.goals);
                all.work.extend(intent.work);
                all.expected.extend(intent.expected);
                all.scenarios.extend(intent.scenarios);
            }
            Err(e) => {
                let reason = e.to_string();
                return Declared::Unreadable(Unreadable { file, reason });
            }
        }
    }
    Declared::Intent(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(content: &str) -> (String, String) {
        (content.to_owned(), "a.json".to_owned())
    }

    #[test]
    fn several_intents_count_as_one() {
        let first = r#"{ "goal": "x", "work": ["w"], "notes": [], "expected": ["a.b"], "scenarios": ["A-1"] }"#;
        let found = merge(vec![file(first), file(r#"{ "expected": ["c.d"] }"#)]);
        let Declared::Intent(intent) = found else {
            panic!("{found:?}");
        };
        assert!(intent.expected.iter().eq(["a.b", "c.d"]));
        assert!(intent.scenarios.iter().eq(["A-1"]));
        assert_eq!(intent.goals, ["x"]);
        assert_eq!(intent.work, ["w"]);
    }

    #[test]
    fn the_budget_counts_what_is_announced() {
        let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect();
        let intent = Intent {
            expected: ids(&["a.x", "a.y", "b.z", "shared.project"]),
            scenarios: ids(&["A-1"]),
            ..Intent::default()
        };
        let Budget {
            domains,
            components,
            scenarios,
        } = intent.budget();
        // Le Socle ne compte pas comme domaine, mais son composant compte.
        assert_eq!((domains.used, domains.limit), (2, 1));
        assert_eq!((components.used, components.limit), (4, 3));
        assert_eq!((scenarios.used, scenarios.limit), (1, 5));
    }

    #[test]
    fn an_unreadable_intent_is_not_an_empty_one() {
        for content in ["", "{", r#"{ "expected": "a.b" }"#] {
            let found = merge(vec![file("{}"), file(content)]);
            assert!(matches!(found, Declared::Unreadable(_)), "{content}");
        }
        assert_eq!(merge(Vec::new()), Declared::Nothing);
    }

    #[test]
    fn only_json_files_of_the_folder_are_intents() {
        assert!(is_intent(".gigogne/changes/a.json"));
        for file in [
            ".gigogne/changes/a.html",
            "a.json",
            ".gigogne/changes/b/a.json",
        ] {
            assert!(!is_intent(file), "{file}");
        }
    }
}
