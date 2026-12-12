//! Les données de la page : contrat entre le moteur et la page web.
//!
//! Le format est décrit par `schemas/page.schema.json`. Tout changement incompatible
//! augmente `VERSION`.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::comparison::{ComponentDelta, Delta, FileChanges, Status};
use crate::extraction::map::Classification;

pub const VERSION: u32 = 1;

#[derive(Debug, Default, Serialize)]
pub struct PageData {
    pub version: u32,
    /// Noms des commits comparés, tels que demandés.
    pub before: String,
    pub after: String,
    pub domains: Vec<PageDomain>,
    /// Changements dans des fichiers qu'aucun composant ne couvre.
    pub unmapped: PageFiles,
}

#[derive(Debug, Serialize)]
pub struct PageDomain {
    pub id: String,
    pub name: String,
    pub status: PageStatus,
    pub components: Vec<PageComponent>,
}

#[derive(Debug, Serialize)]
pub struct PageComponent {
    pub id: String,
    pub name: String,
    pub status: PageStatus,
    /// Nombre de fichiers au commit d'arrivée.
    pub file_count: usize,
    pub files: PageFiles,
}

/// Fichiers qui ont changé.
#[derive(Debug, Default, Serialize)]
pub struct PageFiles {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PageStatus {
    Added,
    Modified,
    Deleted,
    Unchanged,
}

impl PageData {
    /// Réunit le constat et les composants inchangés du commit d'arrivée.
    pub fn new(before: &str, after: &str, delta: &Delta, arrival: &Classification) -> Self {
        // Les clés gardent l'ordre de la carte : par identifiant.
        let mut domains: BTreeMap<&str, PageDomain> = BTreeMap::new();
        for domain in &arrival.domains {
            let components: Vec<_> = domain
                .components
                .iter()
                .filter(|component| !component.files.is_empty())
                .map(|component| PageComponent {
                    id: component.id.clone(),
                    name: component.name.clone(),
                    status: PageStatus::Unchanged,
                    file_count: component.files.len(),
                    files: PageFiles::default(),
                })
                .collect();
            if !components.is_empty() {
                let page = PageDomain {
                    id: domain.id.clone(),
                    name: domain.name.clone(),
                    status: PageStatus::Unchanged,
                    components,
                };
                domains.insert(&domain.id, page);
            }
        }
        for domain in &delta.domains {
            let page = domains.entry(&domain.id).or_insert_with(|| PageDomain {
                id: domain.id.clone(),
                name: domain.name.clone(),
                status: PageStatus::Unchanged,
                components: Vec::new(),
            });
            page.status = domain.status.into();
            for component in &domain.components {
                page.apply(component);
            }
        }
        Self {
            version: VERSION,
            before: before.to_owned(),
            after: after.to_owned(),
            domains: domains.into_values().collect(),
            unmapped: (&delta.unmapped).into(),
        }
    }
}

impl PageDomain {
    /// Reporte un changement sur le composant, en l'ajoutant s'il a disparu à l'arrivée.
    fn apply(&mut self, delta: &ComponentDelta) {
        let status = delta.status.into();
        let files = (&delta.changes).into();
        let position = self.components.binary_search_by(|c| c.id.cmp(&delta.id));
        match position {
            Ok(i) => {
                self.components[i].status = status;
                self.components[i].files = files;
            }
            Err(i) => self.components.insert(
                i,
                PageComponent {
                    id: delta.id.clone(),
                    name: delta.name.clone(),
                    status,
                    file_count: 0,
                    files,
                },
            ),
        }
    }
}

impl From<Status> for PageStatus {
    fn from(status: Status) -> Self {
        match status {
            Status::Added => Self::Added,
            Status::Modified => Self::Modified,
            Status::Deleted => Self::Deleted,
        }
    }
}

impl From<&FileChanges> for PageFiles {
    fn from(changes: &FileChanges) -> Self {
        Self {
            added: changes.added.clone(),
            modified: changes.modified.clone(),
            deleted: changes.deleted.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comparison::compare;
    use crate::extraction::Snapshot;
    use crate::extraction::map::ProjectMap;

    const MAP: &str = "\
domains:
  billing:
    name: Facturation
    components:
      invoice: { name: Facture, paths: [src/invoice] }
      refund: { name: Remboursement, paths: [src/refund] }
      tax: { name: Taxe, paths: [src/tax] }
  mail: { name: Courrier, components: { send: { name: Envoi, paths: [src/mail] } } }
";
    const FORMER_MAP: &str = "\
domains:
  fax: { name: Fax, components: { send: { name: Envoi, paths: [src/fax] } } }
";

    fn snapshot(map: &str, files: &[(&str, &str)]) -> Snapshot {
        let names: Vec<_> = files.iter().map(|(file, _)| file.to_string()).collect();
        Snapshot {
            classification: ProjectMap::parse(map).unwrap().classify(&names),
            hashes: files
                .iter()
                .map(|(file, hash)| (file.to_string(), hash.to_string()))
                .collect(),
        }
    }

    fn page(before: &Snapshot, after: &Snapshot) -> PageData {
        PageData::new("v1", "v2", &compare(before, after), &after.classification)
    }

    /// Nom, statut et nombre de fichiers de chaque composant, précédé de son domaine.
    fn outline(page: &PageData) -> Vec<(&str, PageStatus, &str, PageStatus, usize)> {
        let mut found = Vec::new();
        for d in &page.domains {
            for c in &d.components {
                found.push((
                    d.name.as_str(),
                    d.status,
                    c.name.as_str(),
                    c.status,
                    c.file_count,
                ));
            }
        }
        found
    }

    #[test]
    fn changed_and_unchanged_components_are_side_by_side() {
        use PageStatus::{Added, Modified, Unchanged};
        let before = snapshot(MAP, &[("src/invoice/a.rs", "1"), ("src/mail/a.rs", "1")]);
        let after = snapshot(
            MAP,
            &[
                ("src/invoice/a.rs", "1"),
                ("src/mail/a.rs", "1"),
                ("src/refund/a.rs", "1"),
                ("src/refund/b.rs", "1"),
            ],
        );

        // « Taxe » est dans la carte mais n'a aucun fichier : il n'apparaît pas.
        assert_eq!(
            outline(&page(&before, &after)),
            [
                ("Facturation", Modified, "Facture", Unchanged, 1),
                ("Facturation", Modified, "Remboursement", Added, 2),
                ("Courrier", Unchanged, "Envoi", Unchanged, 1),
            ]
        );
    }

    #[test]
    fn a_deleted_domain_unknown_to_the_current_map_is_present() {
        use PageStatus::Deleted;
        let before = snapshot(FORMER_MAP, &[("src/fax/a.rs", "1")]);
        let after = snapshot(MAP, &[("src/mail/a.rs", "1")]);
        let mut page = page(&before, &after);
        page.domains.retain(|d| d.name == "Fax");

        assert_eq!(outline(&page), [("Fax", Deleted, "Envoi", Deleted, 0)]);
        assert_eq!(
            page.domains[0].components[0].files.deleted,
            ["src/fax/a.rs"]
        );
    }

    #[test]
    fn the_json_follows_the_published_schema() {
        let before = snapshot(
            FORMER_MAP,
            &[
                ("src/fax/a.rs", "1"),
                ("notes.txt", "1"),
                ("src/mail/a.rs", "1"),
            ],
        );
        let after = snapshot(MAP, &[("src/mail/a.rs", "1"), ("src/invoice/a.rs", "1")]);
        let schema = include_str!("../../schemas/page.schema.json");
        let schema: serde_json::Value = serde_json::from_str(schema).unwrap();
        let validator = jsonschema::validator_for(&schema).unwrap();

        for page in [page(&before, &after), page(&after, &after)] {
            let json = serde_json::to_value(&page).unwrap();
            let errors: Vec<_> = validator
                .iter_errors(&json)
                .map(|e| e.to_string())
                .collect();
            assert!(errors.is_empty(), "{errors:?}\n{json:#}");
        }
    }
}
