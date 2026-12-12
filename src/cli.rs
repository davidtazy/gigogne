//! La ligne de commande, seule interface entre Gigogne et un agent.

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use gigogne::extraction;
use gigogne::extraction::map::Classification;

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
}

pub fn run() -> ExitCode {
    let Cli { command } = Cli::parse();
    let result = match command {
        Command::Map => map(),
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
        text += &format!("\nNON RANGÉ  {}\n", files(unmapped.len()));
        for file in unmapped.iter().take(MAX_UNMAPPED) {
            text += &format!("  {file}\n");
        }
        if unmapped.len() > MAX_UNMAPPED {
            text += &format!("  … et {} autres\n", unmapped.len() - MAX_UNMAPPED);
        }
    }
    text
}

fn files(count: usize) -> String {
    let plural = if count > 1 { "s" } else { "" };
    format!("{count} fichier{plural}")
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
