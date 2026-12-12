//! Scénarios d'acceptation de la page générée (`features/page`).

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use cucumber::{World, given, then, when};
use gigogne::comparison::compare;
use gigogne::extraction::Snapshot;
use gigogne::extraction::map::ProjectMap;
use gigogne::rendering::page;
use gigogne::rendering::page_data::PageData;

#[derive(Debug, Default, World)]
struct Project {
    map: String,
    /// Fichier modifié entre les deux commits.
    file: String,
    html: String,
}

impl Project {
    fn snapshot(&self, content: &str) -> Snapshot {
        Snapshot {
            classification: ProjectMap::parse(&self.map)
                .unwrap()
                .classify(std::slice::from_ref(&self.file)),
            hashes: BTreeMap::from([(self.file.clone(), content.to_owned())]),
        }
    }
}

#[given(regex = r"^une carte où « ([^»]+) » couvre « ([^»]+) »$")]
fn component_covers(p: &mut Project, name: String, path: String) {
    p.map = format!(
        "domains: {{ d: {{ name: Domaine, components: {{ c: {{ name: {name}, paths: [{path}] }} }} }} }}"
    );
}

#[given(regex = r"^« ([^»]+) » modifié entre « v1 » et « v2 »$")]
fn file_modified(p: &mut Project, file: String) {
    p.file = file;
}

#[given("une évolution entre « v1 » et « v2 »")]
fn any_change(p: &mut Project) {
    component_covers(p, "Facture".into(), "src/billing".into());
    file_modified(p, "src/billing/total.rs".into());
}

#[when("je génère la page entre « v1 » et « v2 »")]
fn render_page(p: &mut Project) {
    let (before, after) = (p.snapshot("avant"), p.snapshot("après"));
    let delta = compare(&before, &after);
    let data = PageData::new("v1", "v2", &delta, &after.classification);
    p.html = page::render(&data).unwrap();
}

#[then(regex = r"^la page contient « ([^»]+) », modifié$")]
fn page_contains(p: &mut Project, name: String) {
    let (_, rest) = p
        .html
        .split_once(r#"id="gigogne-data">"#)
        .expect("données absentes");
    let (json, _) = rest.split_once("</script>").unwrap();
    let data: serde_json::Value = serde_json::from_str(json).unwrap();
    let component = &data["domains"][0]["components"][0];
    assert_eq!(component["name"], name.as_str());
    assert_eq!(component["status"], "modified");
}

#[then("elle ne dépend d'aucun autre fichier ni d'Internet")]
fn page_is_alone(p: &mut Project) {
    assert!(p.html.contains("<style") && p.html.contains("<script type=\"module\""));
    for tag in p.html.split('<').filter(|t| {
        ["script", "link", "img", "iframe"]
            .iter()
            .any(|name| t.starts_with(name))
    }) {
        let tag = tag.split('>').next().unwrap();
        assert!(!tag.contains("src="), "{tag}");
        assert!(
            !tag.contains("href=") || tag.contains("href=\"data:"),
            "{tag}"
        );
    }
    for loading in ["@import", "url(", "import(", "fetch("] {
        assert!(!p.html.contains(loading), "{loading}");
    }
}

#[tokio::main]
async fn main() {
    Project::cucumber()
        .fail_on_skipped()
        .run_and_exit("features/page")
        .await;
}
