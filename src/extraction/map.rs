//! La carte : relie les dossiers d'un projet à ses domaines et composants.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectMap {
    domains: BTreeMap<String, Domain>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Domain {
    name: String,
    components: BTreeMap<String, Component>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Component {
    name: String,
    paths: Vec<String>,
}

/// Les fichiers d'un projet, rangés selon sa carte.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Classification {
    pub domains: Vec<DomainFiles>,
    /// Fichiers qu'aucun composant ne couvre.
    pub unmapped: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DomainFiles {
    pub id: String,
    pub name: String,
    pub components: Vec<ComponentFiles>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ComponentFiles {
    pub id: String,
    pub name: String,
    pub files: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MapError(String);

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MapError {}

impl ProjectMap {
    pub fn parse(yaml: &str) -> Result<Self, MapError> {
        let mut map: Self = serde_saphyr::from_str(yaml).map_err(|e| MapError(e.to_string()))?;
        if map.domains.is_empty() {
            return Err(MapError(
                "aucun domaine. Ajoutes-en un sous « domains », ou supprime la carte.".to_owned(),
            ));
        }
        map.normalize_paths()?;
        Ok(map)
    }

    /// Met les chemins sous une forme unique et refuse ceux qui se contredisent.
    fn normalize_paths(&mut self) -> Result<(), MapError> {
        let mut owners: BTreeMap<String, String> = BTreeMap::new();
        for (domain_id, domain) in &mut self.domains {
            for (component_id, component) in &mut domain.components {
                let owner = format!("{domain_id}.{component_id}");
                for path in &mut component.paths {
                    *path = normalize(path)?;
                    if let Some(other) = owners.insert(path.clone(), owner.clone())
                        && other != owner
                    {
                        return Err(MapError(format!(
                            "« {path} » est couvert par {other} et par {owner}. \
                             Laisse-le dans un seul composant."
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    /// Carte d'un projet qui n'en a pas : un seul domaine, au nom du projet.
    pub fn single_domain(project: &str) -> Self {
        let component = Component {
            name: project.to_owned(),
            paths: vec![PROJECT_ROOT.to_owned()],
        };
        let domain = Domain {
            name: project.to_owned(),
            components: BTreeMap::from([(project.to_owned(), component)]),
        };
        Self {
            domains: BTreeMap::from([(project.to_owned(), domain)]),
        }
    }

    /// Range chaque fichier dans le composant qui le couvre de plus près.
    pub fn classify(&self, files: &[String]) -> Classification {
        let mut result = Classification {
            domains: self.domains.iter().map(empty_domain).collect(),
            unmapped: Vec::new(),
        };
        for file in files {
            match self.owner(file) {
                Some((d, c)) => result.domains[d].components[c].files.push(file.clone()),
                None => result.unmapped.push(file.clone()),
            }
        }
        result
    }

    /// Positions du domaine et du composant qui couvrent ce fichier.
    fn owner(&self, file: &str) -> Option<(usize, usize)> {
        let mut best = None;
        for (d, domain) in self.domains.values().enumerate() {
            for (c, component) in domain.components.values().enumerate() {
                for path in component.paths.iter().filter(|p| covers(p, file)) {
                    if best.is_none_or(|(length, _)| path.len() > length) {
                        best = Some((path.len(), (d, c)));
                    }
                }
            }
        }
        best.map(|(_, owner)| owner)
    }
}

/// Forme normalisée du chemin « . ».
const PROJECT_ROOT: &str = "";

fn normalize(path: &str) -> Result<String, MapError> {
    let parts: Vec<_> = path
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if path.is_empty() || path.starts_with('/') || parts.contains(&"..") {
        return Err(MapError(format!(
            "chemin « {path} » refusé. Écris un chemin relatif à la racine du projet, \
             par exemple « src/billing »."
        )));
    }
    Ok(parts.join("/"))
}

/// Vrai si `path` est ce fichier, ou l'un de ses dossiers.
fn covers(path: &str, file: &str) -> bool {
    path == PROJECT_ROOT
        || file
            .strip_prefix(path)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
fn empty_domain((id, domain): (&String, &Domain)) -> DomainFiles {
    DomainFiles {
        id: id.clone(),
        name: domain.name.clone(),
        components: domain
            .components
            .iter()
            .map(|(id, component)| ComponentFiles {
                id: id.clone(),
                name: component.name.clone(),
                files: Vec::new(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Carte d'un seul domaine, à partir de couples composant / dossiers.
    fn map(components: &[(&str, &str)]) -> Result<ProjectMap, MapError> {
        let mut yaml = String::from("domains:\n  d:\n    name: D\n    components:\n");
        for (id, paths) in components {
            yaml += &format!("      {id}: {{ name: {id}, paths: [{paths}] }}\n");
        }
        ProjectMap::parse(&yaml)
    }

    fn owner_of(components: &[(&str, &str)], file: &str) -> Option<String> {
        let result = map(components).unwrap().classify(&[file.to_owned()]);
        let owner = result.domains[0]
            .components
            .iter()
            .find(|c| !c.files.is_empty());
        owner.map(|c| c.id.clone())
    }

    fn error_of(yaml: &str) -> String {
        ProjectMap::parse(yaml).unwrap_err().to_string()
    }

    #[test]
    fn the_most_precise_path_wins_whatever_the_order() {
        let general_first = [("a", "src"), ("b", "src/billing")];
        let precise_first = [("a", "src/billing"), ("b", "src")];
        assert_eq!(owner_of(&general_first, "src/billing/x.rs").unwrap(), "b");
        assert_eq!(owner_of(&precise_first, "src/billing/x.rs").unwrap(), "a");
    }

    #[test]
    fn a_path_covers_whole_folder_names_only() {
        assert_eq!(owner_of(&[("a", "src/bill")], "src/billing/x.rs"), None);
    }

    #[test]
    fn a_path_can_name_a_single_file() {
        assert_eq!(owner_of(&[("a", "Cargo.toml")], "Cargo.toml").unwrap(), "a");
    }

    #[test]
    fn decorated_paths_are_equivalent() {
        assert_eq!(
            owner_of(&[("a", "./src/billing/")], "src/billing/x.rs").unwrap(),
            "a"
        );
    }

    #[test]
    fn the_whole_project_is_covered_by_a_dot() {
        assert_eq!(owner_of(&[("a", ".")], "backup.sh").unwrap(), "a");
    }

    #[test]
    fn two_components_cannot_claim_the_same_path() {
        let error = map(&[("a", "src"), ("b", "src/")]).unwrap_err().to_string();
        assert_eq!(
            error,
            "« src » est couvert par d.a et par d.b. Laisse-le dans un seul composant."
        );
    }

    #[test]
    fn a_path_outside_the_project_is_refused() {
        for path in ["../autre", "/etc", "src/../.."] {
            let error = map(&[("a", path)]).unwrap_err().to_string();
            assert!(
                error.contains("relatif à la racine du projet"),
                "{path} : {error}"
            );
        }
    }

    #[test]
    fn a_map_without_domain_is_refused() {
        assert!(error_of("domains: {}").contains("aucun domaine"));
    }

    #[test]
    fn an_unknown_field_is_refused_and_located() {
        let yaml = "domains:\n  d:\n    nom: D\n    components: {}\n";
        let error = error_of(yaml);
        assert!(error.contains("nom"), "{error}");
        assert!(error.contains('3'), "{error}");
    }
}
