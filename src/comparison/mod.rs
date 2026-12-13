//! Domaine Comparaison : ce qui a changé entre deux instantanés.

pub mod check;
pub mod file_diffs;
pub mod flows;
pub mod gaps;
pub mod paths;

use std::collections::BTreeMap;
use std::path::Path;

use crate::extraction::inventory::{self, InventoryError};
use crate::extraction::map::{ComponentFiles, DomainFiles, ProjectMap};
use crate::extraction::{MAP_FILE, Snapshot};

/// Le constat : différence entre deux instantanés. Ne contient que ce qui a changé.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Delta {
    pub domains: Vec<DomainDelta>,
    /// Changements dans des fichiers qu'aucun composant ne couvre.
    pub unmapped: FileChanges,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DomainDelta {
    pub id: String,
    pub name: String,
    pub status: Status,
    pub components: Vec<ComponentDelta>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ComponentDelta {
    pub id: String,
    pub name: String,
    pub status: Status,
    pub changes: FileChanges,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Added,
    Modified,
    Deleted,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct FileChanges {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
}

impl FileChanges {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.modified.is_empty() && self.deleted.is_empty()
    }
}

/// Compare deux instantanés. Un fichier déplacé est supprimé d'un côté et ajouté de l'autre.
pub fn compare(before: &Snapshot, after: &Snapshot) -> Delta {
    let changes = |old: &[String], new: &[String]| FileChanges {
        added: without(new, old),
        modified: new
            .iter()
            .filter(|file| old.binary_search(file).is_ok())
            .filter(|file| before.hashes.get(*file) != after.hashes.get(*file))
            .cloned()
            .collect(),
        deleted: without(old, new),
    };

    let (old, new) = (&before.classification, &after.classification);
    let mut domains = Vec::new();
    for (old, new) in pairs(&old.domains, &new.domains, |d| &d.id) {
        let mut components = Vec::new();
        for (old, new) in pairs(components_of(old), components_of(new), |c| &c.id) {
            let (old_files, new_files) = (files_of(old), files_of(new));
            let changes = changes(old_files, new_files);
            if let (false, Some(component)) = (changes.is_empty(), new.or(old)) {
                components.push(ComponentDelta {
                    id: component.id.clone(),
                    name: component.name.clone(),
                    status: status(old_files.is_empty(), new_files.is_empty()),
                    changes,
                });
            }
        }
        if let (false, Some(domain)) = (components.is_empty(), new.or(old)) {
            domains.push(DomainDelta {
                id: domain.id.clone(),
                name: domain.name.clone(),
                status: status(has_no_file(old), has_no_file(new)),
                components,
            });
        }
    }
    Delta {
        domains,
        unmapped: changes(&old.unmapped, &new.unmapped),
    }
}

/// Les cartes de deux commits, si elles existent ; ou le commit dont la carte est illisible.
type Maps = Result<[Option<ProjectMap>; 2], String>;

fn read_maps(path: &Path, before: &str, after: &str) -> Result<Maps, InventoryError> {
    let root = inventory::project_root(path)?;
    let mut maps = [None, None];
    for (map, revision) in maps.iter_mut().zip([before, after]) {
        if let Some(hash) = inventory::read_commit(&root, revision)?.remove(MAP_FILE) {
            match ProjectMap::parse(&inventory::read_blob(&root, &hash)?) {
                Ok(found) => *map = Some(found),
                Err(_) => return Ok(Err(revision.to_owned())),
            }
        }
    }
    Ok(Ok(maps))
}

/// Statut d'un élément qui a changé, selon qu'il était vide avant et après.
fn status(empty_before: bool, empty_after: bool) -> Status {
    match (empty_before, empty_after) {
        (true, _) => Status::Added,
        (_, true) => Status::Deleted,
        _ => Status::Modified,
    }
}

/// Fichiers de `files` absents de `others`, une liste triée.
fn without(files: &[String], others: &[String]) -> Vec<String> {
    let absent = |file: &&String| others.binary_search(file).is_err();
    files.iter().filter(absent).cloned().collect()
}

/// Associe les éléments de même identifiant, y compris ceux présents d'un seul côté.
fn pairs<'a, T>(
    old: &'a [T],
    new: &'a [T],
    id: impl Fn(&T) -> &String,
) -> Vec<(Option<&'a T>, Option<&'a T>)> {
    let mut found: BTreeMap<&String, (Option<&T>, Option<&T>)> = BTreeMap::new();
    for item in old {
        found.entry(id(item)).or_default().0 = Some(item);
    }
    for item in new {
        found.entry(id(item)).or_default().1 = Some(item);
    }
    found.into_values().collect()
}

fn components_of(domain: Option<&DomainFiles>) -> &[ComponentFiles] {
    domain.map_or(&[], |d| &d.components)
}

fn files_of(component: Option<&ComponentFiles>) -> &[String] {
    component.map_or(&[], |c| &c.files)
}

fn has_no_file(domain: Option<&DomainFiles>) -> bool {
    components_of(domain).iter().all(|c| c.files.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extraction::map::ProjectMap;

    const MAP: &str = "\
domains:
  billing:
    name: Facturation
    components:
      invoice: { name: Facture, paths: [src/invoice] }
      refund: { name: Remboursement, paths: [src/refund] }
  mail:
    name: Courrier
    components:
      send: { name: Envoi, paths: [src/mail] }
";

    /// Instantané, à partir de couples fichier / empreinte.
    fn snapshot_with(map: &str, files: &[(&str, &str)]) -> Snapshot {
        let names: Vec<_> = files.iter().map(|(file, _)| file.to_string()).collect();
        Snapshot {
            classification: ProjectMap::parse(map).unwrap().classify(&names),
            hashes: files
                .iter()
                .map(|(file, hash)| (file.to_string(), hash.to_string()))
                .collect(),
        }
    }

    fn snapshot(files: &[(&str, &str)]) -> Snapshot {
        snapshot_with(MAP, files)
    }

    /// Statuts de tout ce qui a changé, dans l'ordre.
    fn statuses(delta: &Delta) -> Vec<(&str, Status)> {
        let mut found = Vec::new();
        for domain in &delta.domains {
            found.push((domain.name.as_str(), domain.status));
            for component in &domain.components {
                found.push((component.name.as_str(), component.status));
            }
        }
        found
    }

    #[test]
    fn identical_snapshots_give_an_empty_delta() {
        let files = [("src/mail/a.rs", "1"), ("autre.rs", "1")];
        assert_eq!(
            compare(&snapshot(&files), &snapshot(&files)),
            Delta::default()
        );
    }

    #[test]
    fn a_new_component_modifies_an_existing_domain() {
        let delta = compare(
            &snapshot(&[("src/invoice/a.rs", "1")]),
            &snapshot(&[("src/invoice/a.rs", "1"), ("src/refund/b.rs", "1")]),
        );
        assert_eq!(
            statuses(&delta),
            [
                ("Facturation", Status::Modified),
                ("Remboursement", Status::Added)
            ]
        );
    }

    #[test]
    fn a_domain_is_added_or_deleted_with_all_its_files() {
        let delta = compare(
            &snapshot(&[("src/mail/a.rs", "1")]),
            &snapshot(&[("src/invoice/a.rs", "1")]),
        );
        assert_eq!(
            statuses(&delta),
            [
                ("Facturation", Status::Added),
                ("Facture", Status::Added),
                ("Courrier", Status::Deleted),
                ("Envoi", Status::Deleted),
            ]
        );
    }

    #[test]
    fn a_component_whose_files_are_all_replaced_is_modified() {
        let delta = compare(
            &snapshot(&[("src/mail/old.rs", "1")]),
            &snapshot(&[("src/mail/new.rs", "2")]),
        );
        let envoi = &delta.domains[0].components[0];
        assert_eq!(envoi.status, Status::Modified);
        assert_eq!(envoi.changes.added, ["src/mail/new.rs"]);
        assert_eq!(envoi.changes.deleted, ["src/mail/old.rs"]);
    }

    #[test]
    fn changes_outside_the_map_are_kept_apart() {
        let delta = compare(
            &snapshot(&[("a.rs", "1"), ("b.rs", "1")]),
            &snapshot(&[("b.rs", "2"), ("c.rs", "1")]),
        );
        assert!(delta.domains.is_empty());
        assert_eq!(delta.unmapped.added, ["c.rs"]);
        assert_eq!(delta.unmapped.modified, ["b.rs"]);
        assert_eq!(delta.unmapped.deleted, ["a.rs"]);
    }

    #[test]
    fn a_component_known_only_before_is_deleted() {
        let old_map = "\
domains:
  fax: { name: Fax, components: { send: { name: Envoi, paths: [src/fax] } } }
";
        let delta = compare(
            &snapshot_with(old_map, &[("src/fax/a.rs", "1")]),
            &snapshot(&[]),
        );
        assert_eq!(
            statuses(&delta),
            [("Fax", Status::Deleted), ("Envoi", Status::Deleted)]
        );
    }
}
