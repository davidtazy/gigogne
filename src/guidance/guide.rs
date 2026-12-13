//! Le guide qui dit à l'agent d'un projet comment travailler avec Gigogne.

use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::extraction::inventory;

/// Emplacement du guide, depuis la racine du projet.
pub const GUIDE_FILE: &str = ".gigogne/guide.md";

const GUIDE: &str = include_str!("guide.md");

/// Le contenu d'un fichier de `.agents`, là où Gigogne range les skills qu'il utilise lui-même.
macro_rules! agents_file {
    ($path:literal) => {
        include_str!(concat!("../../.agents/", $path))
    };
}

/// Les skills, avec leur origine et leurs licences. Le guide dit quand ouvrir chacun.
const SKILLS: [(&str, &str); 6] = [
    (".gigogne/skills/README.md", include_str!("skills.md")),
    (
        ".gigogne/skills/domain-analysis/SKILL.md",
        agents_file!("skills/domain-analysis/SKILL.md"),
    ),
    (
        ".gigogne/skills/coupling-analysis/SKILL.md",
        agents_file!("skills/coupling-analysis/SKILL.md"),
    ),
    (
        ".gigogne/skills/review-fidelity/SKILL.md",
        agents_file!("skills/review-fidelity/SKILL.md"),
    ),
    (
        ".gigogne/skills/licenses/tech-leads-club-LICENSE.txt",
        agents_file!("licenses/tech-leads-club-LICENSE.txt"),
    ),
    (
        ".gigogne/skills/licenses/agentic-atdd-MIT.txt",
        agents_file!("licenses/agentic-atdd-MIT.txt"),
    ),
];

/// Lu par la plupart des agents au début de chaque session.
const AGENTS_FILE: &str = "AGENTS.md";
const AGENTS_TEXT: &str = "\
## Gigogne

Before coding, read `.gigogne/guide.md`: it explains how to make your work readable for the
developer.
";

/// Lu par Claude Code, qui suit les renvois « @fichier ».
const CLAUDE_FILE: &str = "CLAUDE.md";
const CLAUDE_TEXT: &str = "@AGENTS.md\n";

const IGNORE_FILE: &str = ".gitignore";
const IGNORE_TEXT: &str = "/.gigogne/page.html\n";

/// Un fichier que l'installation a changé.
#[derive(Debug, PartialEq, Eq)]
pub struct Written {
    pub file: &'static str,
    pub change: Change,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Created,
    /// Le fichier vient de Gigogne : son texte est remplacé.
    Updated,
    /// Le fichier est celui du projet : son texte est gardé.
    Completed,
}

/// Installe le guide et les skills dans le projet qui contient `path`, sans toucher au texte déjà présent.
pub fn install(path: &Path) -> Result<Vec<Written>, Box<dyn Error>> {
    let root = inventory::project_root(path)?;
    let agents = read(&root, AGENTS_FILE)?;
    let claude = read(&root, CLAUDE_FILE)?;
    let ignore = read(&root, IGNORE_FILE)?;

    let mut files = Vec::new();
    for (file, text) in [(GUIDE_FILE, GUIDE)].into_iter().chain(SKILLS) {
        files.push((file, read(&root, file)?, text.to_owned()));
    }
    let from_gigogne = files.len();
    if !mentions(&agents, GUIDE_FILE) {
        let text = append(agents.as_deref(), AGENTS_TEXT, true);
        files.push((AGENTS_FILE, agents, text));
    }
    // Les deux noms peuvent désigner un seul fichier, qui ne doit pas renvoyer à lui-même.
    if claude.is_some() && !mentions(&claude, AGENTS_FILE) && !same_file(&root) {
        let text = append(claude.as_deref(), CLAUDE_TEXT, true);
        files.push((CLAUDE_FILE, claude, text));
    }
    if !ignores_page(ignore.as_deref()) {
        let text = append(ignore.as_deref(), IGNORE_TEXT, false);
        files.push((IGNORE_FILE, ignore, text));
    }

    // Tout est lu avant d'écrire : un fichier illisible n'interrompt pas l'installation au milieu.
    let mut written = Vec::new();
    for (position, (file, former, text)) in files.into_iter().enumerate() {
        if former.as_ref() == Some(&text) {
            continue;
        }
        let full = root.join(file);
        full.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&full, text))
            .map_err(|e| format!("{file} : {e}"))?;
        let change = match former {
            None => Change::Created,
            Some(_) if position < from_gigogne => Change::Updated,
            Some(_) => Change::Completed,
        };
        written.push(Written { file, change });
    }
    Ok(written)
}

/// Le contenu d'un fichier du projet, s'il existe.
fn read(root: &Path, file: &str) -> Result<Option<String>, String> {
    match fs::read_to_string(root.join(file)) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{file} : {e}")),
    }
}

fn mentions(text: &Option<String>, words: &str) -> bool {
    text.as_ref().is_some_and(|text| text.contains(words))
}

fn same_file(root: &Path) -> bool {
    let full = |file| root.join(file).canonicalize().ok();
    let agents = full(AGENTS_FILE);
    agents.is_some() && agents == full(CLAUDE_FILE)
}

fn ignores_page(ignore: Option<&str>) -> bool {
    let page = IGNORE_TEXT.trim().trim_start_matches('/');
    let mut lines = ignore.unwrap_or_default().lines();
    lines.any(|line| line.trim().trim_start_matches('/') == page)
}

/// Ajoute `addition` à la fin d'un texte, avec ses fins de ligne.
fn append(text: Option<&str>, addition: &str, apart: bool) -> String {
    let text = text.unwrap_or_default();
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut result = text.to_owned();
    if !text.is_empty() {
        if !text.ends_with('\n') {
            result += newline;
        }
        if apart {
            result += newline;
        }
    }
    result + &addition.replace('\n', newline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extraction::functions;
    use crate::extraction::map::ProjectMap;
    use crate::framing::scenarios::{self, FeatureFile};

    /// Le premier exemple du guide écrit dans ce langage, sans la marge de la liste qui le contient.
    fn example(language: &str) -> String {
        let (_, rest) = GUIDE.split_once(&format!("```{language}\n")).unwrap();
        let example = rest.split_once("```").unwrap().0.trim_end();
        let margin = example.len() - example.trim_start().len();
        let lines = example.lines();
        let lines: Vec<_> = lines.map(|l| l.get(margin..).unwrap_or_default()).collect();
        lines.join("\n")
    }

    #[test]
    fn the_map_of_the_guide_is_valid_and_complete() {
        let files = ["src/billing/total.rs", "src/mail/send.rs", "README.md"];
        let map = ProjectMap::parse(&example("yaml")).unwrap();
        let result = map.classify(&files.map(str::to_owned));

        assert!(result.unmapped.is_empty() && result.undescribed.is_empty());
        let components = result.domains.iter().flat_map(|d| &d.components);
        assert!(components.into_iter().all(|c| c.files.len() == 1));
        assert_eq!(result.flows.len(), 1);
    }

    #[test]
    fn the_functions_of_the_guide_are_all_mapped() {
        let (_, rest) = GUIDE.split_once("### Files or functions").unwrap();
        let example = rest.split("```yaml\n").nth(1).unwrap();
        let components = example
            .split("```")
            .next()
            .unwrap()
            .replace('\n', "\n      ");
        let map = format!("domains:\n  d:\n    name: D\n    components:\n      {components}");
        let map = ProjectMap::parse(map.trim_end()).unwrap();
        let script = "import os\ndef total(): pass\nclass Discount:\n  def rate(self): pass\n\
                      def send(): pass\n";
        let functions = functions::split("invoice.py", script).unwrap().functions;
        let functions = functions.keys().map(|name| format!("invoice.py#{name}"));
        let files: Vec<_> = ["invoice.py".to_owned()]
            .into_iter()
            .chain(functions)
            .collect();

        let result = map.classify(&files);

        assert_eq!(files.len(), 5);
        assert!(result.unmapped.is_empty(), "{result:?}");
        assert!(map.missing_paths(&files).is_empty());
    }

    #[test]
    fn the_scenario_of_the_guide_is_readable() {
        let feature = FeatureFile {
            path: "invoice.feature".into(),
            content: example("gherkin"),
        };
        let found = scenarios::compare(&[], &[feature]);

        assert_eq!(found.unreadable, []);
        assert_eq!(found.scenarios.len(), 1);
        assert_eq!(found.scenarios[0].scenario.id.as_deref(), Some("INVOICE-1"));
        assert_eq!(found.scenarios[0].scenario.components, ["billing.invoice"]);
    }

    #[test]
    fn the_texts_name_the_guide() {
        assert!(AGENTS_TEXT.contains(GUIDE_FILE));
    }

    #[test]
    fn added_text_respects_the_line_endings() {
        assert_eq!(append(None, "b\n", true), "b\n");
        assert_eq!(append(Some("a"), "b\n", false), "a\nb\n");
        assert_eq!(append(Some("a\n"), "b\n", true), "a\n\nb\n");
        assert_eq!(append(Some("a\r\n"), "b\n", true), "a\r\n\r\nb\r\n");
    }
}
