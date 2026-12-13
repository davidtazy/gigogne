//! Le contrôle de la dérive : ce qui, dans la carte et les scénarios, ne suit plus le code.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

use crate::extraction::{self, inventory, map::ProjectMap};
use crate::framing::scenarios::{self, FeatureFile, Unreadable, is_code};

/// Le Socle réunit du code partagé : il n'a pas de comportement à décrire.
pub const SHARED: &str = "shared";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Drift {
    /// Fichiers qu'aucun composant ne couvre, et fonctions que la carte devrait citer.
    pub unmapped: Vec<String>,
    /// Chemins de la carte où il n'y a aucun fichier ni fonction, avec le nom de leur composant.
    pub missing_paths: Vec<(String, String)>,
    /// Noms de valeurs introuvables dans le code, avec les scénarios qui les citent.
    pub unknown_names: BTreeMap<String, Vec<String>>,
    /// Composants absents de la carte, avec les scénarios qui disent les protéger.
    pub unknown_components: BTreeMap<String, Vec<String>>,
    /// Fichiers de scénarios que Gigogne n'a pas su lire : on ne sait pas s'ils ont dérivé.
    pub unreadable: Vec<Unreadable>,
    /// Domaines sans aucun scénario, ni rangé chez eux, ni relié à l'un de leurs composants. C'est un manque accepté, pas une erreur.
    pub without_scenario: Vec<String>,
}

impl Drift {
    /// Vrai s'il y a quelque chose à corriger.
    pub fn is_error(&self) -> bool {
        !(self.unmapped.is_empty()
            && self.missing_paths.is_empty()
            && self.unknown_names.is_empty()
            && self.unknown_components.is_empty()
            && self.unreadable.is_empty())
    }
}

/// Contrôle les fichiers actuels du projet qui contient `path`.
pub fn read(path: &Path) -> Result<Drift, Box<dyn Error>> {
    let inventory = inventory::read(path)?;
    let map = extraction::read_map(&inventory.root)?;
    let mut features = Vec::new();
    for file in inventory.files.iter().filter(|f| f.ends_with(".feature")) {
        let full = inventory.root.join(file);
        let content = fs::read_to_string(full).map_err(|e| format!("{file} : {e}"))?;
        let path = file.clone();
        features.push(FeatureFile { path, content });
    }
    // Un fichier qui n'est pas du texte ne contient pas de nom.
    let code = inventory.files.iter().filter(|file| is_code(file));
    let code = code.filter_map(|file| fs::read_to_string(inventory.root.join(file)).ok());
    let files = extraction::list(&inventory, &map)?;
    Ok(detect(&map, &files, &features, code))
}

fn detect(
    map: &ProjectMap,
    files: &[String],
    features: &[FeatureFile],
    code: impl Iterator<Item = String>,
) -> Drift {
    let classification = map.classify(files);
    let mut drift = Drift {
        unmapped: classification.unmapped,
        missing_paths: map.missing_paths(files),
        ..Drift::default()
    };

    let domains = classification.domains.iter();
    let components: BTreeSet<_> = domains
        .flat_map(|d| d.components.iter().map(|c| format!("{}.{}", d.id, c.id)))
        .collect();
    let mut described = BTreeSet::new();
    let mut linked = BTreeSet::new();
    let mut names: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for feature in features {
        // Par rapport à un projet vide, tous les scénarios sont présents.
        let found = scenarios::compare(&[], std::slice::from_ref(feature));
        if !found.scenarios.is_empty() || !found.unreadable.is_empty() {
            described.insert(&feature.path);
        }
        drift.unreadable.extend(found.unreadable);
        for scenario in found.scenarios.into_iter().map(|delta| delta.scenario) {
            let text = format!("{}\n{}", scenario.title, scenario.text.join("\n"));
            let label = scenario.id.unwrap_or(scenario.title);
            for component in scenario.components {
                if !map.is_automatic() && !components.contains(&component) {
                    let cited = drift.unknown_components.entry(component).or_default();
                    cited.push(label.clone());
                } else {
                    linked.insert(component);
                }
            }
            for name in value_names(&text) {
                let cited = names.entry(name.to_owned()).or_default();
                if !cited.contains(&label) {
                    cited.push(label.clone());
                }
            }
        }
    }
    for text in code {
        if names.is_empty() {
            break;
        }
        names.retain(|name, _| !mentions(&text, name));
    }
    drift.unknown_names = names;

    // Sans carte, le projet est un domaine unique : il n'y a rien à lui reprocher.
    if !map.is_automatic() {
        let domains = classification.domains.into_iter();
        let silent = domains.filter(|domain| {
            // Un scénario le décrit, qu'il soit rangé ici ou relié depuis un autre domaine.
            let mut components = domain.components.iter();
            let has_scenario = components.any(|component| {
                linked.contains(&format!("{}.{}", domain.id, component.id))
                    || component.files.iter().any(|file| described.contains(file))
            });
            domain.id != SHARED && !has_scenario
        });
        drift.without_scenario = silent.map(|domain| domain.name).collect();
    }
    drift
}

/// Les noms des valeurs écrites `[nom = valeur]`. La page reconnaît la même notation
/// (`web/src/step-text.ts`).
fn value_names(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    for inside in text.split('[').skip(1) {
        let Some((inside, _)) = inside.split_once(']') else {
            continue;
        };
        let Some((name, value)) = inside.split_once(" = ") else {
            continue;
        };
        let spaced = name.ends_with(char::is_whitespace) || value.starts_with(char::is_whitespace);
        if !name.trim().is_empty() && !name.contains('=') && !value.is_empty() && !spaced {
            names.push(name.trim_start());
        }
    }
    names
}

/// `name` figure dans `text` sans être un morceau d'un nom plus long.
fn mentions(text: &str, name: &str) -> bool {
    let in_name = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(name).any(|(start, _)| {
        let before = text[..start].chars().next_back();
        let after = text[start + name.len()..].chars().next();
        ![before, after].into_iter().flatten().any(in_name)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: &str = "domains: { a: { name: A, components: { c: { name: C, paths: [src] } } } }";

    fn names(steps: &str, code: &[&str]) -> Vec<String> {
        let feature = FeatureFile {
            path: "src/a.feature".into(),
            content: format!(
                "# language: fr\nFonctionnalité: F\n@A-1\nScénario: S\n  Quand {steps}\n"
            ),
        };
        let map = ProjectMap::parse(MAP).unwrap();
        let code = code.iter().map(|text| (*text).to_owned());
        let drift = detect(&map, &[], &[feature], code);
        drift.unknown_names.into_keys().collect()
    }

    #[test]
    fn a_name_must_be_found_whole() {
        for code in [
            "max_watts_per_day = 1",
            "my_max_watts = 1",
            "MAX_WATTS = 1",
            "",
        ] {
            assert_eq!(names("[max_watts = 1 W]", &[code]), ["max_watts"], "{code}");
        }
        for code in ["self.max_watts=1", "max_watts: int", "{\"max_watts\": 1}"] {
            assert!(names("[max_watts = 1 W]", &["", code]).is_empty(), "{code}");
        }
    }

    #[test]
    fn only_the_exact_notation_names_a_value() {
        // Les mêmes cas que la page, dans web/tests/named-values.test.ts.
        for text in [
            "[a=b]",
            "[ = b]",
            "[a = ]",
            "a = b",
            "[a = b",
            "//div[@id=\"x\"]",
            "[a, b]",
        ] {
            assert!(value_names(text).is_empty(), "{text}");
        }
        assert_eq!(value_names("[formule = a = b]"), ["formule"]);
        assert_eq!(value_names("[a = 1] et [b = 2] puis"), ["a", "b"]);
    }

    #[test]
    fn an_unreadable_feature_is_an_error_but_not_a_silent_domain() {
        let feature = FeatureFile {
            path: "src/a.feature".into(),
            content: "n'importe quoi".into(),
        };
        let map = ProjectMap::parse(MAP).unwrap();
        let files = ["src/a.feature".to_owned()];
        let drift = detect(&map, &files, &[feature], std::iter::empty());

        assert!(drift.is_error() && drift.unreadable.len() == 1);
        assert!(drift.without_scenario.is_empty());
    }

    #[test]
    fn a_project_without_map_has_nothing_to_fix() {
        let map = ProjectMap::single_domain("script");
        let drift = detect(&map, &["backup.sh".to_owned()], &[], std::iter::empty());
        assert_eq!(drift, Drift::default());
    }

    #[test]
    fn scenarios_and_documentation_are_not_code() {
        for file in [
            "features/a.feature",
            "docs/plan.md",
            ".gigogne/changes/a.json",
        ] {
            assert!(!is_code(file), "{file}");
        }
        assert!(is_code("src/settings.py"));
    }
}
