//! La ligne de commande, seule interface entre Gigogne et un agent.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use gigogne::comparison::{self, Delta, FileChanges, Status};
use gigogne::extraction;
use gigogne::extraction::inventory;
use gigogne::extraction::map::Classification;
use gigogne::framing::scenarios::{self, LineStatus, ScenarioChanges};
use gigogne::rendering::page;
use gigogne::rendering::page_data::PageData;

/// Emplacement de la page, depuis la racine du projet.
const PAGE_FILE: &str = ".gigogne/page.html";

/// Au-delà, la liste des fichiers non rangés est abrégée.
const MAX_UNMAPPED: usize = 20;

/// Suivre ce que produit un agent de code, sans lire le code.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Affiche les domaines et composants du projet, et les fichiers non rangés.
    Map,
    /// Affiche les composants ajoutés, modifiés ou supprimés entre deux commits.
    Diff {
        /// Commit de départ.
        before: String,
        /// Commit d'arrivée.
        #[arg(default_value = "HEAD")]
        after: String,
        /// Écrit les données de la page en JSON (voir schemas/page.schema.json).
        #[arg(long)]
        json: bool,
    },
    /// Affiche les scénarios ajoutés, modifiés ou supprimés entre deux commits.
    Scenarios {
        /// Commit de départ.
        before: String,
        /// Commit d'arrivée.
        #[arg(default_value = "HEAD")]
        after: String,
    },
    /// Écrit la page d'une évolution dans .gigogne/page.html.
    Build {
        /// Commit de départ.
        before: String,
        /// Commit d'arrivée.
        #[arg(default_value = "HEAD")]
        after: String,
    },
}

pub fn run() -> ExitCode {
    let Cli { command } = Cli::parse();
    let result = match command {
        Command::Map => map(),
        Command::Diff {
            before,
            after,
            json,
        } => diff(&before, &after, json),
        Command::Scenarios { before, after } => scenarios(&before, &after),
        Command::Build { before, after } => build(&before, &after),
    };
    match result {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn map() -> Result<String, Box<dyn Error>> {
    Ok(render(&extraction::read_project(Path::new("."))?))
}

fn diff(before: &str, after: &str, json: bool) -> Result<String, Box<dyn Error>> {
    let path = Path::new(".");
    if json {
        return Ok(serde_json::to_string(&page_data(path, before, after)?)? + "\n");
    }
    let departure = extraction::snapshot(path, before)?;
    let arrival = extraction::snapshot(path, after)?;
    let delta = comparison::compare(&departure, &arrival);
    if delta == Delta::default() {
        return Ok(format!("Aucun changement entre {before} et {after}.\n"));
    }
    Ok(render_delta(&delta))
}

/// Tout ce que la page affiche : composants et scénarios.
fn page_data(path: &Path, before: &str, after: &str) -> Result<PageData, Box<dyn Error>> {
    let departure = extraction::snapshot(path, before)?;
    let arrival = extraction::snapshot(path, after)?;
    let delta = comparison::compare(&departure, &arrival);
    let scenarios = scenarios::read_changes(path, before, after)?;
    Ok(PageData::new(before, after, &delta, &arrival.classification).with_scenarios(&scenarios))
}

fn scenarios(before: &str, after: &str) -> Result<String, Box<dyn Error>> {
    let changes = scenarios::read_changes(Path::new("."), before, after)?;
    if changes == ScenarioChanges::default() {
        return Ok(format!(
            "Aucun scénario n'a changé entre {before} et {after}.\n"
        ));
    }
    Ok(render_scenarios(&changes))
}

/// Les fichiers illisibles, puis les scénarios changés, par fonctionnalité.
fn render_scenarios(changes: &ScenarioChanges) -> String {
    let mut blocks = Vec::new();
    if !changes.unreadable.is_empty() {
        let lines = changes.unreadable.iter();
        blocks.push(
            lines
                .map(|u| format!("Illisible : {} ({})\n", u.file, u.reason))
                .collect(),
        );
    }
    let mut features: Vec<&str> = Vec::new();
    for delta in &changes.scenarios {
        if !features.contains(&delta.scenario.feature.as_str()) {
            features.push(&delta.scenario.feature);
        }
    }
    let id = |s: &scenarios::Scenario| s.id.clone().unwrap_or_default();
    let ids = changes.scenarios.iter().map(|d| id(&d.scenario));
    // Sans aucun identifiant, pas de colonne vide.
    let width = ids.map(|id| id.chars().count()).max().unwrap_or(0);
    let width = if width == 0 { 0 } else { width + 2 };
    let labels = changes.scenarios.iter().map(|d| label(d.status));
    let status = labels.map(|l| l.chars().count()).max().unwrap_or(0);
    for feature in features {
        let mut block = format!("{feature}\n");
        for delta in &changes.scenarios {
            if delta.scenario.feature == feature {
                block += &format!(
                    "  {:width$}{:status$}  {}\n",
                    id(&delta.scenario),
                    label(delta.status),
                    delta.scenario.title
                );
                for line in &delta.lines {
                    let sign = match line.status {
                        LineStatus::Added => '+',
                        LineStatus::Removed => '-',
                        LineStatus::Unchanged => ' ',
                    };
                    block += &format!("      {sign} {}\n", line.text);
                }
            }
        }
        blocks.push(block);
    }
    blocks.join("\n")
}

fn build(before: &str, after: &str) -> Result<String, Box<dyn Error>> {
    let root = inventory::project_root(Path::new("."))?;
    let html = page::render(&page_data(&root, before, after)?)?;
    // L'écriture vient en dernier : une erreur laisse la page précédente intacte.
    let file = root.join(PAGE_FILE);
    file.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&file, html))
        .map_err(|e| format!("{PAGE_FILE} : {e}"))?;
    Ok(format!("Page écrite : {PAGE_FILE}\n"))
}

fn render_delta(delta: &Delta) -> String {
    let mut rows = Vec::new();
    for domain in &delta.domains {
        match domain.components.as_slice() {
            // Projet sans carte : le domaine et le composant sont une même chose.
            [only] if only.name == domain.name => {
                rows.push((only.name.clone(), only.status, summary(&only.changes)));
            }
            components => {
                rows.push((domain.name.clone(), domain.status, String::new()));
                for c in components {
                    rows.push((format!("  {}", c.name), c.status, summary(&c.changes)));
                }
            }
        }
    }
    let width = |lengths: Vec<usize>| lengths.into_iter().max().unwrap_or_default();
    let names = width(rows.iter().map(|r| r.0.chars().count()).collect());
    let labels = width(rows.iter().map(|r| label(r.1).chars().count()).collect());
    let mut text = String::new();
    for (name, status, summary) in &rows {
        let line = format!("{name:names$}  {:labels$}  {summary}", label(*status));
        text += line.trim_end();
        text.push('\n');
    }

    let FileChanges {
        added,
        modified,
        deleted,
    } = &delta.unmapped;
    let mut unmapped: Vec<_> = [
        (added, Status::Added),
        (modified, Status::Modified),
        (deleted, Status::Deleted),
    ]
    .into_iter()
    .flat_map(|(files, status)| files.iter().map(move |f| format!("{f}  {}", label(status))))
    .collect();
    unmapped.sort_unstable();
    if !unmapped.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text += &format!(
            "NON RANGÉ  {}\n{}",
            summary(&delta.unmapped),
            list(&unmapped)
        );
    }
    text
}

fn label(status: Status) -> &'static str {
    match status {
        Status::Added => "ajouté",
        Status::Modified => "modifié",
        Status::Deleted => "supprimé",
    }
}

/// Par exemple « 2 ajoutés, 1 modifié ».
fn summary(changes: &FileChanges) -> String {
    let counts = [
        (changes.added.len(), Status::Added),
        (changes.modified.len(), Status::Modified),
        (changes.deleted.len(), Status::Deleted),
    ];
    let parts: Vec<_> = counts
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, status)| format!("{count} {}{}", label(status), plural(count)))
        .collect();
    parts.join(", ")
}

fn render(result: &Classification) -> String {
    let mut rows = Vec::new();
    for domain in &result.domains {
        let total = domain.components.iter().map(|c| c.files.len()).sum();
        rows.push((domain.name.clone(), total));
        // Un niveau qui ne contient qu'un élément n'apprend rien.
        if domain.components.len() > 1 {
            for component in &domain.components {
                rows.push((format!("  {}", component.name), component.files.len()));
            }
        }
    }
    let width = rows.iter().map(|(name, _)| name.chars().count()).max();
    let width = width.unwrap_or_default();
    let mut text: String = rows
        .iter()
        .map(|(name, count)| format!("{name:width$}  {}\n", files(*count)))
        .collect();

    let unmapped = &result.unmapped;
    if !unmapped.is_empty() {
        text += &format!("\nNON RANGÉ  {}\n{}", files(unmapped.len()), list(unmapped));
    }
    text
}

/// Liste en retrait, abrégée si elle est longue.
fn list(files: &[String]) -> String {
    let shown = files.iter().take(MAX_UNMAPPED);
    let mut text: String = shown.map(|file| format!("  {file}\n")).collect();
    if files.len() > MAX_UNMAPPED {
        let hidden = files.len() - MAX_UNMAPPED;
        text += &format!("  … et {hidden} autre{}\n", plural(hidden));
    }
    text
}

fn files(count: usize) -> String {
    format!("{count} fichier{}", plural(count))
}

fn plural(count: usize) -> &'static str {
    if count > 1 { "s" } else { "" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_of_unmapped_files_is_shortened() {
        let result = Classification {
            domains: Vec::new(),
            unmapped: (1..=25).map(|i| format!("f{i}")).collect(),
        };

        let text = render(&result);

        assert!(text.contains("NON RANGÉ  25 fichiers"), "{text}");
        assert!(text.contains("  f20\n  … et 5 autres\n"), "{text}");
        assert!(!text.contains("f21"), "{text}");
    }
}
