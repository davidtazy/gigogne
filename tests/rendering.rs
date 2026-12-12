//! Scénarios d'acceptation du domaine Restitution (`features/rendering`).

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use cucumber::{World, given, then, when};
use gigogne::comparison::compare;
use gigogne::extraction::Snapshot;
use gigogne::extraction::map::ProjectMap;
use gigogne::rendering::page_data::{PageComponent, PageData, PageStatus};

#[derive(Debug, Default, World)]
struct Project {
    /// Composant, dossier couvert.
    covered: Vec<(String, String)>,
    /// Fichier, empreinte de son contenu.
    v1: BTreeMap<String, String>,
    v2: BTreeMap<String, String>,
    page: PageData,
}

impl Project {
    fn snapshot(&self, hashes: &BTreeMap<String, String>) -> Snapshot {
        let mut yaml = String::from("domains:\n  projet:\n    name: Projet\n    components:\n");
        for (component, path) in &self.covered {
            yaml += &format!("      {component}: {{ name: {component}, paths: [{path}] }}\n");
        }
        let files: Vec<_> = hashes.keys().cloned().collect();
        Snapshot {
            classification: ProjectMap::parse(&yaml).unwrap().classify(&files),
            hashes: hashes.clone(),
        }
    }

    fn component(&self, name: &str) -> &PageComponent {
        let mut components = self.page.domains.iter().flat_map(|d| &d.components);
        let found = components.find(|c| c.name == name);
        found.unwrap_or_else(|| panic!("« {name} » absent de {:?}", self.page))
    }
}
#[given(regex = r"^(?:une carte )?où « ([^»]+) » couvre « ([^»]+) »$")]
fn component_covers(p: &mut Project, component: String, path: String) {
    p.covered.push((component, path));
}

#[given(regex = r"^« ([^»]+) » (ajouté|supprimé|modifié) entre « v1 » et « v2 »$")]
fn file_changed(p: &mut Project, file: String, change: String) {
    if change != "ajouté" {
        p.v1.insert(file.clone(), "avant".into());
    }
    if change != "supprimé" {
        p.v2.insert(file, "après".into());
    }
}

#[given(regex = r"^« ([^»]+) » identique dans « v1 » et « v2 »$")]
fn file_unchanged(p: &mut Project, file: String) {
    p.v1.insert(file.clone(), "identique".into());
    p.v2.insert(file, "identique".into());
}

#[when("je demande les données de la page entre « v1 » et « v2 »")]
fn ask_for_page_data(p: &mut Project) {
    let (before, after) = (p.snapshot(&p.v1), p.snapshot(&p.v2));
    let delta = compare(&before, &after);
    p.page = PageData::new("v1", "v2", &delta, &after.classification);
}

#[then(regex = r"^« ([^»]+) » y est modifié, avec le fichier modifié « ([^»]+) »$")]
fn component_lists_file(p: &mut Project, name: String, file: String) {
    let component = p.component(&name);
    assert_eq!(component.status, PageStatus::Modified);
    assert_eq!(component.files.modified, [file]);
}

#[then(regex = r"^« ([^»]+) » y est inchangé, avec (\d+) fichiers?$")]
fn component_unchanged(p: &mut Project, name: String, count: usize) {
    let component = p.component(&name);
    assert_eq!(component.status, PageStatus::Unchanged);
    assert_eq!(component.file_count, count);
}

#[then(regex = r"^« ([^»]+) » y est non rangé et supprimé$")]
fn file_unmapped_and_deleted(p: &mut Project, file: String) {
    assert_eq!(p.page.unmapped.deleted, [file]);
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/rendering")
        .await;
}
