//! Les chemins que chaque composant couvre, d'après la carte de chaque commit.

use std::collections::BTreeMap;
use std::path::Path;

use super::{Status, read_maps, status};
use crate::extraction::inventory::InventoryError;
use crate::extraction::map::{ComponentPaths, ProjectMap};

/// Ne contient que les composants dont les chemins ont changé, dans l'ordre de la carte.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PathChanges {
    pub components: Vec<PathDelta>,
    /// Commit dont la carte est illisible : on ne sait pas ce qui a changé.
    pub unreadable: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PathDelta {
    /// Identifiants du domaine et du composant.
    pub id: (String, String),
    /// Ajouté ou supprimé si le composant n'est que dans une des deux cartes.
    pub status: Status,
    pub domain: String,
    pub component: String,
    pub removed: Vec<String>,
    pub added: Vec<String>,
}

/// Compare les chemins de deux cartes. Un composant est reconnu par ses identifiants.
pub fn compare(before: &ProjectMap, after: &ProjectMap) -> Vec<PathDelta> {
    let mut found: BTreeMap<_, (Option<ComponentPaths>, Option<ComponentPaths>)> = BTreeMap::new();
    for component in before.components() {
        let ends = found.entry(component.id).or_default();
        ends.0 = Some(component);
    }
    for component in after.components() {
        let ends = found.entry(component.id).or_default();
        ends.1 = Some(component);
    }
    let changes = found.into_values().filter_map(|(old, new)| {
        // Le nom actuel du composant, ou l'ancien s'il a disparu de la carte.
        let named = new.as_ref().or(old.as_ref())?;
        let paths = |c: &Option<ComponentPaths>| c.as_ref().map(|c| c.paths.clone());
        let (before, after) = (
            paths(&old).unwrap_or_default(),
            paths(&new).unwrap_or_default(),
        );
        (before != after).then(|| PathDelta {
            id: (named.id.0.to_owned(), named.id.1.to_owned()),
            status: status(old.is_none(), new.is_none()),
            domain: named.domain.to_owned(),
            component: named.name.to_owned(),
            removed: before.difference(&after).cloned().collect(),
            added: after.difference(&before).cloned().collect(),
        })
    });
    changes.collect()
}

/// Compare les chemins des cartes de deux commits du projet qui contient `path`.
pub fn read_changes(path: &Path, before: &str, after: &str) -> Result<PathChanges, InventoryError> {
    let mut changes = PathChanges::default();
    match read_maps(path, before, after)? {
        Ok([Some(before), Some(after)]) => changes.components = compare(&before, &after),
        // Une carte créée ou supprimée en entier n'a déplacé aucune frontière.
        Ok(_) => {}
        Err(revision) => changes.unreadable = Some(revision),
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changes(before: &str, after: &str) -> Vec<(String, Vec<String>, Vec<String>)> {
        let map = |components: &str| {
            let yaml = format!("domains: {{ d: {{ name: D, components: {{ {components} }} }} }}");
            ProjectMap::parse(&yaml).unwrap()
        };
        let changes = compare(&map(before), &map(after)).into_iter();
        changes.map(|c| (c.component, c.removed, c.added)).collect()
    }

    #[test]
    fn neither_a_name_nor_the_order_is_a_change_of_paths() {
        let before = "a: { name: A, paths: [x, y] }";
        assert!(changes(before, "a: { name: Z, paths: [y, ./x/] }").is_empty());
    }

    #[test]
    fn a_component_removed_from_the_map_keeps_its_name() {
        let found = changes(
            "a: { name: A, paths: [x] }, b: { name: Vieux, paths: [y] }",
            "a: { name: A, paths: [x, y] }",
        );
        let y = || vec!["y".to_owned()];
        let expected = [
            ("A".to_owned(), vec![], y()),
            ("Vieux".to_owned(), y(), vec![]),
        ];
        assert_eq!(found, expected);
    }
}
