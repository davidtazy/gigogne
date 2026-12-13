//! Ce que l'agent dit avoir fait, une fois le code écrit. Une affirmation, jamais une preuve.

use std::path::Path;

use serde::Deserialize;

use super::intent::{changed_files, is_json_of};
use super::scenarios::Unreadable;
use crate::extraction::inventory::InventoryError;

/// Dossier des descriptions, depuis la racine du projet. L'intention n'y est pas : elle est figée.
const FOLDER: &str = ".gigogne/summaries/";

#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Summary {
    pub done: Vec<String>,
    /// Ce qui était prévu, et que l'agent n'a pas fait.
    pub not_done: Vec<String>,
    /// Les fichiers qui n'ont pas pu être lus.
    #[serde(skip)]
    pub unreadable: Vec<Unreadable>,
}

/// Vrai si ce fichier décrit des travaux faits.
pub fn is_summary(file: &str) -> bool {
    is_json_of(FOLDER, file)
}

/// Les descriptions que la branche ajoute ou modifie, réunies en une seule.
pub fn read(path: &Path, before: &str, after: &str) -> Result<Summary, InventoryError> {
    Ok(merge(changed_files(path, before, after, is_summary)?))
}

/// Réunit des descriptions, données par leur contenu et leur fichier.
fn merge(files: Vec<(String, String)>) -> Summary {
    let mut all = Summary::default();
    for (content, file) in files {
        match serde_json::from_str::<Summary>(&content) {
            Ok(summary) => {
                all.done.extend(summary.done);
                all.not_done.extend(summary.not_done);
            }
            Err(e) => all.unreadable.push(Unreadable {
                file,
                reason: e.to_string(),
            }),
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(content: &str) -> (String, String) {
        (content.to_owned(), "a.json".to_owned())
    }

    #[test]
    fn an_unreadable_summary_does_not_hide_the_others() {
        let found = merge(vec![
            file(r#"{ "done": ["x"] }"#),
            // Une faute de frappe dans un champ ne doit pas faire disparaître un aveu.
            file(r#"{ "notdone": ["y"] }"#),
            file(r#"{ "done": ["z"], "not_done": ["t"] }"#),
        ]);
        assert_eq!(found.done, ["x", "z"]);
        assert_eq!(found.not_done, ["t"]);
        assert_eq!(found.unreadable.len(), 1);
    }

    #[test]
    fn a_summary_is_not_an_intent() {
        assert!(is_summary(".gigogne/summaries/a.json"));
        assert!(!is_summary(".gigogne/changes/a.json"));
        assert!(!is_summary(".gigogne/summaries/a.html"));
    }
}
