//! Les écarts entre ce que l'agent a annoncé et ce qui a changé.

use std::collections::{BTreeMap, BTreeSet};

use super::paths::PathDelta;
use super::{ComponentDelta, Delta};
use crate::extraction::map::Classification;
use crate::framing::intent::{Intent, is_intent};
use crate::framing::scenarios::ScenarioChanges;
use crate::framing::summary::is_summary;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Gaps {
    /// Composants changés sans être annoncés.
    pub unannounced: Vec<Component>,
    /// Composants annoncés, mais inchangés.
    pub unchanged: Vec<Component>,
    /// Scénarios changés sans être annoncés : identifiant, s'il y en a un, et titre.
    pub unannounced_scenarios: Vec<(Option<String>, String)>,
    /// Scénarios annoncés, que la branche n'a pas changés.
    pub missing_scenarios: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Component {
    Known {
        domain: String,
        name: String,
    },
    /// Un identifiant annoncé qui n'est pas dans la carte.
    Unknown(String),
}

/// Compare l'intention au constat. `map` donne le nom des composants qui n'ont pas changé.
pub fn compare(
    intent: &Intent,
    delta: &Delta,
    paths: &[PathDelta],
    scenarios: &ScenarioChanges,
    map: &Classification,
) -> Gaps {
    let known = |domain: &str, name: &str| Component::Known {
        domain: domain.to_owned(),
        name: name.to_owned(),
    };
    let mut changed = BTreeMap::new();
    // Écrire une intention, ou décrire ce qui est fait, change le composant qui contient ces
    // fichiers : ce n'est pas un écart.
    let mut only_declarations = BTreeSet::new();
    for domain in &delta.domains {
        for component in &domain.components {
            let id = format!("{}.{}", domain.id, component.id);
            if holds_only_declarations(component) {
                only_declarations.insert(id.clone());
            }
            changed.insert(id, known(&domain.name, &component.name));
        }
    }
    for path in paths {
        let id = format!("{}.{}", path.id.0, path.id.1);
        only_declarations.remove(&id);
        changed.insert(id, known(&path.domain, &path.component));
    }

    let name_of = |id: &String| {
        let mut components = map.domains.iter().flat_map(|domain| {
            let components = domain.components.iter();
            components.map(move |c| (format!("{}.{}", domain.id, c.id), &domain.name, &c.name))
        });
        let found = components.find(|(known, ..)| known == id);
        found.map_or(Component::Unknown(id.clone()), |(_, domain, name)| {
            known(domain, name)
        })
    };
    let is_unannounced =
        |id: &String| !intent.expected.contains(id) && !only_declarations.contains(id);
    let unchanged = intent.expected.iter();
    let unchanged = unchanged.filter(|id| !changed.contains_key(*id));

    let changed_scenarios = || scenarios.scenarios.iter().map(|delta| &delta.scenario);
    let announced =
        |id: &Option<String>| id.as_ref().is_some_and(|id| intent.scenarios.contains(id));
    let missing = intent.scenarios.iter();
    let missing = missing.filter(|id| !changed_scenarios().any(|s| s.id.as_ref() == Some(id)));

    Gaps {
        unchanged: unchanged.map(name_of).collect(),
        unannounced_scenarios: changed_scenarios()
            .filter(|scenario| !announced(&scenario.id))
            .map(|scenario| (scenario.id.clone(), scenario.title.clone()))
            .collect(),
        missing_scenarios: missing.cloned().collect(),
        unannounced: changed
            .iter()
            .filter(|(id, _)| is_unannounced(id))
            .map(|(_, component)| component.clone())
            .collect(),
    }
}

fn holds_only_declarations(component: &ComponentDelta) -> bool {
    let changes = &component.changes;
    let mut files = [&changes.added, &changes.modified, &changes.deleted]
        .into_iter()
        .flatten();
    files.all(|file| is_intent(file) || is_summary(file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comparison::{DomainDelta, FileChanges, Status};
    use crate::extraction::map::ProjectMap;
    use crate::framing::scenarios::{self, FeatureFile};

    const MAP: &str = "domains: { d: { name: D, components: { a: { name: A, paths: [a] }, b: { name: B, paths: [b] } } } }";

    fn gaps(expected: &[&str], changed: &[&str], paths: &[PathDelta]) -> Gaps {
        let intent = Intent {
            expected: expected.iter().map(|id| id.to_string()).collect(),
            ..Intent::default()
        };
        let component = ComponentDelta {
            id: "a".into(),
            name: "A".into(),
            status: Status::Modified,
            changes: FileChanges {
                modified: changed.iter().map(|file| file.to_string()).collect(),
                ..FileChanges::default()
            },
        };
        let mut delta = Delta::default();
        if !changed.is_empty() {
            delta.domains.push(DomainDelta {
                id: "d".into(),
                name: "D".into(),
                status: Status::Modified,
                components: vec![component],
            });
        }
        let map = ProjectMap::parse(MAP).unwrap().classify(&[]);
        compare(&intent, &delta, paths, &ScenarioChanges::default(), &map)
    }

    fn known(name: &str) -> Component {
        Component::Known {
            domain: "D".into(),
            name: name.into(),
        }
    }

    #[test]
    fn describing_what_was_done_is_not_a_gap() {
        let summary = ".gigogne/summaries/a.json";
        assert_eq!(gaps(&[], &[summary], &[]), Gaps::default());
        assert_eq!(gaps(&[], &[summary, "a/x"], &[]).unannounced.len(), 1);
    }

    #[test]
    fn writing_the_intent_is_not_a_gap() {
        let intent = ".gigogne/changes/x.json";
        assert_eq!(gaps(&[], &[intent], &[]), Gaps::default());
        assert_eq!(gaps(&["d.a"], &[intent], &[]), Gaps::default());
        assert_eq!(gaps(&[], &[intent, "a/1"], &[]).unannounced, [known("A")]);
    }

    #[test]
    fn a_boundary_that_moves_must_be_announced() {
        let moved = PathDelta {
            id: ("d".into(), "a".into()),
            status: Status::Modified,
            domain: "D".into(),
            component: "A".into(),
            removed: vec!["x".into()],
            added: vec![],
        };
        assert_eq!(gaps(&[], &[], &[moved]).unannounced, [known("A")]);
    }

    #[test]
    fn an_announced_component_that_did_not_change_keeps_its_name() {
        let gaps = gaps(&["d.b", "d.typo"], &[], &[]);
        assert_eq!(
            gaps.unchanged,
            [known("B"), Component::Unknown("d.typo".into())]
        );
    }

    #[test]
    fn a_scenario_without_identifier_cannot_be_announced() {
        let feature = FeatureFile {
            path: "a.feature".into(),
            content: "Feature: F\nScenario: Pay\n  When I pay\n".into(),
        };
        let changes = scenarios::compare(&[], &[feature]);
        let gaps = compare(
            &Intent::default(),
            &Delta::default(),
            &[],
            &changes,
            &Classification::default(),
        );
        assert_eq!(gaps.unannounced_scenarios, [(None, "Pay".to_owned())]);
    }
}
