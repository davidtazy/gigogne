//! Scénarios d'acceptation du domaine Extraction (`features/extraction`).

#![allow(clippy::unwrap_used)]

mod support;

use std::fmt::Write as _;
use std::fs;
use std::process::Command;

use cucumber::{World, given, then, when};
use gigogne::extraction::map::{Classification, ComponentFiles, DomainFiles, Flow, ProjectMap};
use gigogne::extraction::{self, MAP_FILE};
use tempfile::TempDir;

#[derive(Debug, Default, World)]
struct Project {
    /// Nom du projet, quand il n'a pas de carte.
    without_map: Option<String>,
    /// Domaine, composant, dossier couvert.
    covered: Vec<(String, String, String)>,
    /// Carte écrite en entier, pour les scénarios qui décrivent des domaines.
    written_map: Option<String>,
    files: Vec<String>,
    result: Classification,
    /// Dépôt Git réel, pour les scénarios qui parlent de commits.
    repository: Option<TempDir>,
    error: Option<String>,
    /// Le même script dans plusieurs langages : son langage et les fichiers de « Facture ».
    translations: Vec<(String, Vec<String>)>,
}

impl Project {
    fn map(&self) -> ProjectMap {
        if let Some(name) = &self.without_map {
            return ProjectMap::single_domain(name);
        }
        ProjectMap::parse(&self.map_file()).expect("la carte du scénario est valide")
    }

    fn map_file(&self) -> String {
        if let Some(map) = &self.written_map {
            return map.clone();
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
        yaml
    }

    fn write(&mut self, file: &str, content: &str) {
        let root = self.repository.get_or_insert_with(new_repository).path();
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn commit(&mut self, tag: &str) {
        let root = self.repository.get_or_insert_with(new_repository);
        git(root, &["add", "."]);
        git(root, &["commit", "-q", "-m", tag]);
        git(root, &["tag", tag]);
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

/// Un domaine sans fichier, dont l'identifiant est le nom en minuscules.
fn written_domain(name: &str, extra: &str) -> String {
    let id = name.to_lowercase();
    format!("  {id}: {{ name: {name}, {extra} components: {{}} }}\n")
}
fn new_repository() -> TempDir {
    let root = TempDir::new().unwrap();
    git(&root, &["init", "-q"]);
    root
}

/// Lance Git sans dépendre de la configuration de la machine.
fn git(root: &TempDir, args: &[&str]) {
    let status = Command::new("git")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .arg("-C")
        .arg(root.path())
        .args(args)
        .status();
    assert!(status.unwrap().success(), "git {args:?}");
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

#[given(regex = r"^un commit « ([^»]+) » (?:sans carte, )?contenant « ([^»]+) »$")]
fn commit_with_file(p: &mut Project, tag: String, file: String) {
    p.write(&file, "v1");
    p.commit(&tag);
}

#[given(regex = r"^une carte, ajoutée depuis, où « ([^»]+) » couvre « ([^»]+) »$")]
fn map_added_since(p: &mut Project, component: String, path: String) {
    component_covers(p, component, path);
}

#[given(regex = r"^un fichier « ([^»]+) » ajouté depuis$")]
fn file_added_since(p: &mut Project, file: String) {
    p.write(&file, "ajouté depuis");
}

#[given(regex = r"^un projet sans commit « [^»]+ »$")]
fn project_without_commit(p: &mut Project) {
    p.write("main.rs", "contenu");
    p.commit("v1");
}

#[when(regex = r"^je demande l'instantané de « ([^»]+) »$")]
fn ask_for_snapshot(p: &mut Project, revision: String) {
    if !p.covered.is_empty() {
        let map = p.map_file();
        p.write(MAP_FILE, &map);
    }
    let root = p.repository.as_ref().unwrap().path();
    match extraction::snapshot(root, &revision) {
        Ok(snapshot) => p.result = snapshot.classification,
        Err(error) => p.error = Some(error.to_string()),
    }
}

#[then(regex = r"^l'erreur indique que « ([^»]+) » est introuvable$")]
fn error_says_not_found(p: &mut Project, revision: String) {
    let error = p.error.as_deref().expect("une erreur est attendue");
    assert!(
        error.contains(&format!("« {revision} » est introuvable")),
        "{error}"
    );
}

#[given(regex = r"^un commit « ([^»]+) » dont la carte place « ([^»]+) » dans « ([^»]+) »$")]
fn commit_with_map(p: &mut Project, tag: String, file: String, component: String) {
    let folder = file.rsplit_once('/').unwrap().0.to_owned();
    component_covers(p, component, folder);
    p.write(MAP_FILE, &p.map_file());
    p.write(&file, "v1");
    p.commit(&tag);
}

#[given(
    regex = r"^« ([^»]+) » retiré depuis (du code et de la carte|de la carte, mais pas du code)$"
)]
fn component_removed_since(p: &mut Project, component: String, from: String) {
    let (_, name, folder) = p.covered.pop().unwrap();
    assert_eq!(name, component);
    if from == "du code et de la carte" {
        fs::remove_dir_all(p.repository.as_ref().unwrap().path().join(folder)).unwrap();
    }
    // Une carte a toujours au moins un composant.
    component_covers(p, "Noyau".into(), "src/core".into());
}

#[given(regex = r"^« ([^»]+) » déplacé depuis vers « ([^»]+) »$")]
fn component_moved_since(p: &mut Project, component: String, folder: String) {
    let (_, name, old_folder) = p.covered.pop().unwrap();
    assert_eq!(name, component);
    let root = p.repository.as_ref().unwrap().path();
    fs::rename(root.join(old_folder), root.join(&folder)).unwrap();
    component_covers(p, component, folder);
}

#[then(regex = r"^le seul composant est « ([^»]+) », avec (\d+) fichiers?$")]
fn only_component(p: &mut Project, name: String, count: usize) {
    let components = p.result.domains.iter().flat_map(|d| &d.components);
    let found: Vec<_> = components.map(|c| (&c.name, c.files.len())).collect();
    assert_eq!(found, [(&name, count)]);
}

/// Un script Python, avec une ligne hors des fonctions.
const SCRIPT: &str = "facture.py";

#[given(regex = r"^un script « facture.py » avec les fonctions « ([^»]+) » et « ([^»]+) »$")]
fn script_with_functions(p: &mut Project, first: String, second: String) {
    let function = |name| format!("def {name}():\n    return 1\n\n");
    let script = format!("import os\n\n{}{}", function(first), function(second));
    p.write(SCRIPT, &script);
}

#[given(
    regex = r"^un script « facture.py » avec une classe « ([^»]+) » qui contient « ([^»]+) » et « ([^»]+) »$"
)]
fn script_with_class(p: &mut Project, class: String, first: String, second: String) {
    let method = |name| format!("    def {name}(self):\n        return 1\n\n");
    let script = format!("class {class}:\n{}{}", method(first), method(second));
    p.write(SCRIPT, &script);
}

#[given(regex = r"^une carte où « ([^»]+) » couvre « ([^»]+) » et « ([^»]+) » couvre « ([^»]+) »$")]
fn two_components_cover(p: &mut Project, first: String, a: String, second: String, b: String) {
    component_covers(p, first, a);
    component_covers(p, second, b);
}

/// Deux fonctions, « total » et « send », dans chaque langage : le fichier, le nom de « total » et
/// le code.
fn translation(language: &str) -> (&'static str, &'static str, &'static str) {
    match language {
        "Java" => (
            "Invoice.java",
            "Invoice/total",
            "class Invoice {\n  int total() { return 1; }\n  void send() {}\n}\n",
        ),
        "PHP" => (
            "invoice.php",
            "total",
            "<?php\nfunction total() { return 1; }\nfunction send() {}\n",
        ),
        "Ruby" => (
            "invoice.rb",
            "total",
            "def total\n  1\nend\n\ndef send_it\nend\n",
        ),
        "C" => (
            "invoice.c",
            "total",
            "static int *total(void) { return 0; }\nvoid send(int a) {}\n",
        ),
        "C++" => (
            "invoice.cpp",
            "total",
            "template<typename T> T total(T a) { return a; }\nvoid send() {}\n",
        ),
        "Lua" => (
            "invoice.lua",
            "total",
            "local function total() return 1 end\nfunction send() end\n",
        ),
        "Dart" => (
            "invoice.dart",
            "total",
            "int total() => 1;\nvoid send() {}\n",
        ),
        "Zig" => (
            "invoice.zig",
            "total",
            "pub fn total() u32 { return 1; }\nfn send() void {}\n",
        ),
        "Solidity" => (
            "invoice.sol",
            "total",
            "function total() pure returns (uint) { return 1; }\nfunction send() pure {}\n",
        ),
        _ => panic!("pas d'exemple en {language}"),
    }
}

#[given(regex = r"^le même script écrit en (.+)$")]
fn same_script_in(p: &mut Project, languages: String) {
    let languages = languages.replace(" et ", ", ");
    let languages = languages.split(", ");
    p.translations = languages.map(|l| (l.to_owned(), vec![])).collect();
}

#[given("pour chacun, une carte où « Facture » couvre sa fonction « total »")]
fn each_map_covers_total(p: &mut Project) {
    assert!(p.translations.len() > 1);
}

#[when("je demande la carte de chaque projet")]
fn ask_for_each_map(p: &mut Project) {
    for (language, files) in &mut p.translations {
        let (file, total, code) = translation(language);
        let mut project = Project::default();
        component_covers(&mut project, "Facture".into(), format!("{file}#{total}"));
        project.write(file, code);
        ask_for_map(&mut project);
        assert_eq!(project.error, None, "{language}");
        *files = project.component("Facture").files.clone();
    }
}

#[then("« Facture » contient chaque fois la fonction « total »")]
fn each_contains_total(p: &mut Project) {
    for (language, files) in &p.translations {
        let (file, total, _) = translation(language);
        assert_eq!(*files, [format!("{file}#{total}")], "{language}");
    }
}

#[given("un script « facture.hs » écrit en Haskell")]
fn haskell_script(p: &mut Project) {
    p.write("facture.hs", "total = 1\n");
}

#[then("elle est refusée, en citant « facture.hs » et les langages connus")]
fn refused_with_the_languages(p: &mut Project) {
    let error = p.error.as_deref().expect("une erreur est attendue");
    for text in ["« facture.hs »", "Python", "Java", "Solidity"] {
        assert!(error.contains(text), "{error}");
    }
}

#[then("le message conseille de ranger le fichier entier")]
fn error_gives_the_way_out(p: &mut Project) {
    let error = p.error.as_deref().unwrap();
    assert!(error.contains("le fichier entier"), "{error}");
}

#[then(regex = r"^« ([^»]+) » contient seulement la fonction « ([^»]+) »$")]
fn contains_only_the_function(p: &mut Project, component: String, function: String) {
    assert_eq!(
        p.component(&component).files,
        [format!("{SCRIPT}#{function}")]
    );
}

#[then(regex = r"^« ([^»]+) » contient « ([^»]+/[^»]+) » et « ([^»]+) »$")]
fn contains_functions(p: &mut Project, component: String, first: String, second: String) {
    let files = &p.component(&component).files;
    for function in [first, second] {
        assert!(files.contains(&format!("{SCRIPT}#{function}")), "{files:?}");
    }
}

#[when("je demande la carte du projet")]
fn ask_for_map(p: &mut Project) {
    if let Some(repository) = &p.repository {
        // Les fonctions se lisent dans de vrais fichiers.
        let root = repository.path();
        fs::create_dir(root.join(".gigogne")).unwrap();
        fs::write(root.join(MAP_FILE), p.map_file()).unwrap();
        match extraction::read_project(root) {
            Ok(result) => p.result = result,
            Err(error) => p.error = Some(error.to_string()),
        }
        return;
    }
    if let Some(map) = &p.written_map {
        match ProjectMap::parse(map) {
            Ok(map) => p.result = map.classify(&p.files),
            Err(error) => p.error = Some(error.to_string()),
        }
        return;
    }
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
    // Le fichier de la carte n'est lui-même rangé nulle part dans ces projets.
    let unmapped: Vec<_> = p
        .result
        .unmapped
        .iter()
        .filter(|f| *f != MAP_FILE)
        .collect();
    assert_eq!(unmapped, [&file]);
}

#[then(regex = r"^le seul domaine est « (.+) », avec (\d+) fichiers?$")]
fn only_domain(p: &mut Project, name: String, count: usize) {
    let names: Vec<_> = p.result.domains.iter().map(|d| &d.name).collect();
    assert_eq!(names, [&name]);
    assert_eq!(file_count(&p.result.domains[0]), count);
}

#[given(regex = r"^une carte où « ([^»]+) » a pour responsabilité « ([^»]+) »$")]
fn described_domain(p: &mut Project, name: String, responsibility: String) {
    let domain = written_domain(&name, &format!("responsibility: {responsibility},"));
    p.written_map = Some(format!("domains:\n{domain}"));
}

#[given(regex = r"^une carte où « ([^»]+) » n'a pas de responsabilité$")]
fn undescribed_domain(p: &mut Project, name: String) {
    p.written_map = Some(format!("domains:\n{}", written_domain(&name, "")));
}

#[given(
    regex = r"^une carte où « ([^»]+) » envoie « ([^»]+) » à « ([^»]+) »(, absent de la carte)?$"
)]
fn domain_sends(p: &mut Project, from: String, data: String, to: String, absent: String) {
    let sends = format!("sends: {{ {}: {data} }},", to.to_lowercase());
    let mut map = format!("domains:\n{}", written_domain(&from, &sends));
    if absent.is_empty() {
        map += &written_domain(&to, "");
    }
    p.written_map = Some(map);
}

#[then(regex = r"^la responsabilité de « ([^»]+) » est « ([^»]+) »$")]
fn domain_responsibility(p: &mut Project, name: String, responsibility: String) {
    let domain = p.result.domains.iter().find(|d| d.name == name).unwrap();
    assert_eq!(domain.responsibility, Some(responsibility));
}

#[then(regex = r"^« ([^»]+) » est signalé comme non décrit$")]
fn domain_is_undescribed(p: &mut Project, name: String) {
    assert_eq!(p.result.undescribed, [name]);
}

#[then(regex = r"^un flux « ([^»]+) » va de « ([^»]+) » à « ([^»]+) »$")]
fn flow_between(p: &mut Project, data: String, from: String, to: String) {
    let (from, to) = (from.to_lowercase(), to.to_lowercase());
    assert_eq!(p.result.flows, [Flow { from, to, data }]);
}

#[then(regex = r"^la carte est refusée, en citant « ([^»]+) »$")]
fn map_is_refused(p: &mut Project, domain: String) {
    let error = p.error.as_deref().expect("une erreur est attendue");
    assert!(error.contains(&format!("« {domain} »")), "{error}");
}
#[tokio::main]
async fn main() {
    support::run::<Project>("features/extraction").await;
}
