//! Scénarios d'acceptation du domaine Extraction (`features/extraction`).

#![allow(clippy::unwrap_used)]

use std::fmt::Write as _;

use cucumber::{World, given, then, when};
use gigogne::extraction::map::{Classification, ComponentFiles, DomainFiles, ProjectMap};

#[derive(Debug, Default, World)]
struct Project {
    /// Nom du projet, quand il n'a pas de carte.
    without_map: Option<String>,
    /// Domaine, composant, dossier couvert.
    covered: Vec<(String, String, String)>,
    files: Vec<String>,
    result: Classification,
}

impl Project {
    fn map(&self) -> ProjectMap {
        if let Some(name) = &self.without_map {
            return ProjectMap::single_domain(name);
        }
        let mut yaml = String::from("domains:\n");
        let mut current = None;
        for (domain, component, path) in &self.covered {
            if current != Some(domain) {
                write!(yaml, "  {domain}:\n    name: {domain}\n    components:\n").unwrap();
                current = Some(domain);
            }
            write!(
                yaml,
                "      {component}:\n        name: {component}\n        paths: [{path}]\n"
            )
            .unwrap();
        }
        ProjectMap::parse(&yaml).expect("la carte du scénario est valide")
    }

    fn component(&self, name: &str) -> &ComponentFiles {
        self.result
            .domains
            .iter()
            .flat_map(|d| &d.components)
            .find(|c| c.name == name)
            .unwrap_or_else(|| panic!("composant « {name} » absent de {:?}", self.result))
    }
}

fn file_count(domain: &DomainFiles) -> usize {
    domain.components.iter().map(|c| c.files.len()).sum()
}

#[given(regex = r"^une carte où le composant « (.+) » du domaine « (.+) » couvre « (.+) »$")]
fn component_of_domain(p: &mut Project, component: String, domain: String, path: String) {
    p.covered.push((domain, component, path));
}

#[given(regex = r"^(?:une carte )?où « ([^»]+) » couvre « ([^»]+) »$")]
fn component_covers(p: &mut Project, component: String, path: String) {
    p.covered.push(("Projet".into(), component, path));
}

#[given(regex = r"^un projet « (.+) » sans carte$")]
fn project_without_map(p: &mut Project, name: String) {
    p.without_map = Some(name);
}

#[given(regex = r"^un projet contenant « (.+) »$")]
fn project_with_file(p: &mut Project, file: String) {
    p.files.push(file);
}

#[when("je demande la carte du projet")]
fn ask_for_map(p: &mut Project) {
    p.result = p.map().classify(&p.files);
}

#[then(regex = r"^« (.+) » contient le composant « (.+) » avec (\d+) fichiers?$")]
fn domain_contains_component(p: &mut Project, domain: String, component: String, count: usize) {
    let found = p
        .result
        .domains
        .iter()
        .find(|d| d.name == domain)
        .unwrap_or_else(|| panic!("domaine « {domain} » absent de {:?}", p.result));
    let component = found
        .components
        .iter()
        .find(|c| c.name == component)
        .unwrap_or_else(|| panic!("composant « {component} » absent de {found:?}"));
    assert_eq!(component.files.len(), count);
}

#[then(regex = r"^« ([^»]+) » contient (\d+) fichiers?$")]
fn component_contains(p: &mut Project, component: String, count: usize) {
    assert_eq!(p.component(&component).files.len(), count);
}

#[then(regex = r"^« (.+) » apparaît comme non rangé$")]
fn file_is_unmapped(p: &mut Project, file: String) {
    assert_eq!(p.result.unmapped, [file]);
}

#[then(regex = r"^le seul domaine est « (.+) », avec (\d+) fichiers?$")]
fn only_domain(p: &mut Project, name: String, count: usize) {
    let names: Vec<_> = p.result.domains.iter().map(|d| &d.name).collect();
    assert_eq!(names, [&name]);
    assert_eq!(file_count(&p.result.domains[0]), count);
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/extraction")
        .await;
}
