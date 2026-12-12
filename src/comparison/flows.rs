//! Les flux entre domaines qui ont changé, d'après la carte de chaque commit.

use std::collections::BTreeMap;
use std::path::Path;

use super::Status;
use crate::extraction::MAP_FILE;
use crate::extraction::inventory::{self, InventoryError};
use crate::extraction::map::{Classification, ProjectMap};

/// Ne contient que les flux qui ont changé, dans l'ordre des domaines.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct FlowChanges {
    pub flows: Vec<FlowDelta>,
    /// Commit dont la carte est illisible : on ne sait pas ce qui a changé.
    pub unreadable: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FlowDelta {
    pub status: Status,
    pub from: End,
    pub to: End,
    /// Données envoyées ; celles d'avant si le flux a disparu.
    pub data: String,
    /// Données envoyées avant, si elles ont changé.
    pub former: Option<String>,
}

/// Un bout de flux : un domaine.
#[derive(Debug, PartialEq, Eq)]
pub struct End {
    pub id: String,
    pub name: String,
}

/// Les données d'un flux, avant et après.
type BeforeAfter<'a> = (Option<&'a str>, Option<&'a str>);

/// Compare les flux de deux cartes. Un flux est reconnu par ses deux domaines.
pub fn compare(before: &Classification, after: &Classification) -> Vec<FlowDelta> {
    let mut found: BTreeMap<(&str, &str), BeforeAfter> = BTreeMap::new();
    for flow in &before.flows {
        found.entry((&flow.from, &flow.to)).or_default().0 = Some(&flow.data);
    }
    for flow in &after.flows {
        found.entry((&flow.from, &flow.to)).or_default().1 = Some(&flow.data);
    }

    // Le nom actuel du domaine, ou l'ancien s'il a disparu de la carte.
    let end = |id: &str| {
        let mut domains = after.domains.iter().chain(&before.domains);
        let domain = domains.find(|domain| domain.id == id);
        End {
            id: id.to_owned(),
            name: domain.map_or(id, |domain| &domain.name).to_owned(),
        }
    };
    let changes = found.into_iter().filter_map(|((from, to), ends)| {
        let (status, data, former) = match ends {
            (None, Some(new)) => (Status::Added, new, None),
            (Some(old), None) => (Status::Deleted, old, None),
            (Some(old), Some(new)) if old != new => (Status::Modified, new, Some(old)),
            _ => return None,
        };
        Some(FlowDelta {
            status,
            from: end(from),
            to: end(to),
            data: data.to_owned(),
            former: former.map(str::to_owned),
        })
    });
    changes.collect()
}

/// Compare les flux que déclarent les cartes de deux commits du projet qui contient `path`.
pub fn read_changes(path: &Path, before: &str, after: &str) -> Result<FlowChanges, InventoryError> {
    let root = inventory::project_root(path)?;
    let mut maps = Vec::new();
    for revision in [before, after] {
        let Some(hash) = inventory::read_commit(&root, revision)?.remove(MAP_FILE) else {
            // Un projet sans carte ne déclare aucun flux.
            maps.push(Classification::default());
            continue;
        };
        match ProjectMap::parse(&inventory::read_blob(&root, &hash)?) {
            Ok(map) => maps.push(map.classify(&[])),
            Err(_) => {
                return Ok(FlowChanges {
                    flows: Vec::new(),
                    unreadable: Some(revision.to_owned()),
                });
            }
        }
    }
    Ok(FlowChanges {
        flows: compare(&maps[0], &maps[1]),
        unreadable: None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    fn map(yaml: &str) -> Classification {
        ProjectMap::parse(yaml).unwrap().classify(&[])
    }

    #[test]
    fn renaming_a_domain_does_not_change_its_flows() {
        let before = map(
            "domains: { a: { name: A, sends: { b: x }, components: {} }, b: { name: B, components: {} } }",
        );
        let after = map(
            "domains: { a: { name: Z, sends: { b: x }, components: {} }, b: { name: B, components: {} } }",
        );
        assert!(compare(&before, &after).is_empty());
    }

    #[test]
    fn a_flow_to_a_removed_domain_keeps_its_former_name() {
        let before = map(
            "domains: { a: { name: A, sends: { b: x }, components: {} }, b: { name: Vieux, components: {} } }",
        );
        let after = map("domains: { a: { name: Z, components: {} } }");
        let changes = compare(&before, &after);
        assert_eq!(changes[0].status, Status::Deleted);
        // Le nom actuel s'il existe encore, sinon l'ancien.
        assert_eq!(
            (changes[0].from.name.as_str(), changes[0].to.name.as_str()),
            ("Z", "Vieux")
        );
    }

    #[test]
    fn a_reversed_flow_is_another_flow() {
        let before = map(
            "domains: { a: { name: A, sends: { b: x }, components: {} }, b: { name: B, components: {} } }",
        );
        let after = map(
            "domains: { a: { name: A, components: {} }, b: { name: B, sends: { a: x }, components: {} } }",
        );
        let statuses: Vec<_> = compare(&before, &after).iter().map(|f| f.status).collect();
        assert_eq!(statuses, [Status::Deleted, Status::Added]);
    }
}
