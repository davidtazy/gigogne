//! La ligne de commande, seule interface entre Gigogne et un agent.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use gigogne::comparison::check::{self, Drift};
use gigogne::comparison::file_diffs::{self, FileDiff};
use gigogne::comparison::flows::{self, FlowChanges};
use gigogne::comparison::gaps::{self, Component, Gaps};
use gigogne::comparison::paths::{self, PathChanges};
use gigogne::comparison::{self, Delta, FileChanges, Status};
use gigogne::extraction;
use gigogne::extraction::inventory::{self, InventoryError};
use gigogne::extraction::map::Classification;
use gigogne::framing::changed_tests;
use gigogne::framing::intent::{self, Declared, Intent};
use gigogne::framing::results::{self, Outcome, Results};
use gigogne::framing::scenarios::{self, LineStatus, ScenarioChanges};
use gigogne::framing::summary::{self, Summary};
use gigogne::guidance::guide::{self, Change};
use gigogne::rendering::page;
use gigogne::rendering::page_data::{PageData, PageSummary};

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
    /// Installe dans le projet le guide qui dit à son agent comment travailler avec Gigogne.
    Init,
    /// Affiche les domaines et composants du projet, et les fichiers non rangés.
    Map,
    /// Signale ce qui, dans la carte et les scénarios, ne suit plus le code. Échoue s'il faut corriger.
    Check,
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
        /// Rapport JUnit des tests, à joindre aux données de la page. Peut être répété.
        #[arg(long, value_name = "RAPPORT", requires = "json")]
        tests: Vec<PathBuf>,
    },
    /// Affiche les scénarios ajoutés, modifiés ou supprimés entre deux commits.
    Scenarios {
        /// Commit de départ.
        before: String,
        /// Commit d'arrivée.
        #[arg(default_value = "HEAD")]
        after: String,
        /// Rapport JUnit des tests, pour dire si les scénarios réussissent. Peut être répété.
        #[arg(long, value_name = "RAPPORT")]
        tests: Vec<PathBuf>,
    },
    /// Écrit la page d'une évolution dans .gigogne/page.html.
    Build {
        /// Commit de départ.
        before: String,
        /// Commit d'arrivée.
        #[arg(default_value = "HEAD")]
        after: String,
        /// Présente ce que l'agent compte faire, avant le code.
        #[arg(long, conflicts_with = "tests")]
        plan: bool,
        /// Rapport JUnit des tests, pour dire si les scénarios réussissent. Peut être répété.
        #[arg(long, value_name = "RAPPORT")]
        tests: Vec<PathBuf>,
    },
}

pub fn run() -> ExitCode {
    let Cli { command } = Cli::parse();
    let mut status = ExitCode::SUCCESS;
    let result = match command {
        Command::Check => check::read(Path::new(".")).map(|drift| {
            if drift.is_error() {
                status = ExitCode::FAILURE;
            }
            render_drift(&drift)
        }),
        Command::Init => init(),
        Command::Map => map(),
        Command::Diff {
            before,
            after,
            json,
            tests,
        } => diff(&before, &after, json, &tests),
        Command::Scenarios {
            before,
            after,
            tests,
        } => scenarios(&before, &after, &tests),
        Command::Build {
            before,
            after,
            plan,
            tests,
        } => build(&before, &after, plan, &tests),
    };
    match result {
        Ok(text) => {
            print!("{text}");
            status
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn init() -> Result<String, Box<dyn Error>> {
    let written = guide::install(Path::new("."))?;
    if written.is_empty() {
        return Ok(
            "Gigogne est déjà installé, et son guide et ses skills sont à jour.\n".to_owned(),
        );
    }
    let rows = written.iter().map(|w| {
        let action = match w.change {
            Change::Created => "créé",
            Change::Updated => "mis à jour",
            Change::Completed => "complété",
        };
        vec![w.file.to_owned(), action.to_owned()]
    });
    let rows = align(&rows.collect::<Vec<_>>()).concat();
    let mut updated = written.iter().filter(|w| w.change == Change::Updated);
    let title = if updated.clone().any(|w| w.file == guide::GUIDE_FILE) {
        "Le guide de Gigogne est mis à jour."
    } else if updated.next().is_some() {
        "Les skills de Gigogne sont mis à jour."
    } else {
        "Gigogne est installé."
    };
    let root = inventory::project_root(Path::new("."))?;
    // Sans carte, l'agent la proposera de lui-même à la première évolution.
    let next = if root.join(extraction::MAP_FILE).exists() {
        "Relis ces fichiers et commite-les, puis demande à ton agent :\n  \
         « Relis .gigogne/guide.md. »"
    } else {
        "Relis ces fichiers et commite-les.\n\
         AGENTS.md dit à ton agent de lire le guide : demande-lui directement une évolution, avec tes mots."
    };
    Ok(format!("{title}\n{rows}\n{next}\n"))
}
fn render_drift(drift: &Drift) -> String {
    let mut blocks = Vec::new();
    if !drift.unmapped.is_empty() {
        let count = files(drift.unmapped.len());
        blocks.push(format!("NON RANGÉ  {count}\n{}", list(&drift.unmapped)));
    }
    if !drift.missing_paths.is_empty() {
        let rows = drift.missing_paths.iter();
        let rows = rows.map(|(path, component)| vec![path.clone(), component.clone()]);
        let rows = align(&rows.collect::<Vec<_>>()).concat();
        blocks.push(format!("CHEMIN INTROUVABLE, cité par la carte\n{rows}"));
    }
    if !drift.unknown_names.is_empty() {
        let rows = drift.unknown_names.iter();
        let rows = rows.map(|(name, scenarios)| vec![name.clone(), scenarios.join(", ")]);
        let rows = align(&rows.collect::<Vec<_>>()).concat();
        blocks.push(format!("NOM INTROUVABLE dans le code\n{rows}"));
    }
    if !drift.unknown_components.is_empty() {
        let rows = drift.unknown_components.iter();
        let rows = rows.map(|(id, scenarios)| vec![id.clone(), scenarios.join(", ")]);
        let rows = align(&rows.collect::<Vec<_>>()).concat();
        blocks.push(format!(
            "COMPOSANT INTROUVABLE dans la carte, cité par un scénario\n{rows}"
        ));
    }
    if !drift.unreadable.is_empty() {
        let rows = drift.unreadable.iter();
        let rows = rows.map(|u| format!("  {} ({})\n", u.file, u.reason));
        blocks.push(format!("ILLISIBLE\n{}", rows.collect::<String>()));
    }
    if !drift.without_scenario.is_empty() {
        let domains = drift.without_scenario.join(", ");
        blocks.push(format!(
            "SANS SCÉNARIO, à écrire au fil des évolutions\n  {domains}\n"
        ));
    }
    if !drift.is_error() {
        blocks.push("La carte et les scénarios suivent le code.\n".to_owned());
    }
    blocks.join("\n")
}

fn map() -> Result<String, Box<dyn Error>> {
    Ok(render(&extraction::read_project(Path::new("."))?))
}

fn diff(
    before: &str,
    after: &str,
    json: bool,
    tests: &[PathBuf],
) -> Result<String, Box<dyn Error>> {
    let path = Path::new(".");
    if json {
        return Ok(serde_json::to_string(&page_data(path, before, after, tests)?)? + "\n");
    }
    let departure = extraction::snapshot(path, before)?;
    let arrival = extraction::snapshot(path, after)?;
    let delta = comparison::compare(&departure, &arrival);
    let flows = flows::read_changes(path, before, after)?;
    let paths = paths::read_changes(path, before, after)?;
    let mut blocks = vec![
        render_delta(&delta),
        render_paths(&paths),
        render_flows(&flows),
    ];
    blocks.retain(|block| !block.is_empty());
    if blocks.is_empty() {
        return Ok(format!("Aucun changement entre {before} et {after}.\n"));
    }
    let scenarios = scenarios::read_changes(path, before, after)?;
    let map = &arrival.classification;
    let intent = read_intent(path, before, after)?;
    let gaps = match &intent {
        Ok(intent) => render_gaps(&gaps::compare(
            intent,
            &delta,
            &paths.components,
            &scenarios,
            map,
        )),
        Err(reason) => format!("{GAPS_TITLE}  non calculés : {reason}\n"),
    };
    let planned = intent.map_or_else(|_| Vec::new(), |intent| intent.work);
    let mut first = vec![gaps];
    first.extend(render_work(&planned, &summary::read(path, before, after)?));
    blocks.splice(0..0, first);
    Ok(blocks.join("\n"))
}

/// Ce que l'agent dit de ses travaux, avant puis après le code.
fn render_work(planned: &[String], summary: &Summary) -> Vec<String> {
    let list = |title: &str, work: &[String]| {
        let lines: String = work.iter().map(|line| format!("  - {line}\n")).collect();
        (!work.is_empty()).then(|| format!("{title}\n{lines}"))
    };
    let unreadable = summary.unreadable.iter();
    let unreadable: Vec<_> = unreadable
        .map(|u| format!("{} ({})", u.file, u.reason))
        .collect();
    let blocks = [
        list("TRAVAUX PRÉVUS, d'après l'agent", planned),
        list(
            "TRAVAUX FAITS, d'après l'agent, non vérifiés",
            &summary.done,
        ),
        list("PAS FAIT, d'après l'agent", &summary.not_done),
        list("ILLISIBLE, description des travaux faits", &unreadable),
    ];
    blocks.into_iter().flatten().collect()
}

/// Les lignes changées ne servent qu'à la page : elles coûteraient trop de tokens à un agent.
fn read_file_diffs(
    path: &Path,
    before: &str,
    after: &str,
) -> Result<BTreeMap<String, FileDiff>, Box<dyn Error>> {
    let departure = extraction::snapshot(path, before)?;
    let arrival = extraction::snapshot(path, after)?;
    let delta = comparison::compare(&departure, &arrival);
    let commits = [(before, &departure), (after, &arrival)];
    Ok(file_diffs::read(path, commits, &delta)?)
}

/// Tout ce que la page affiche, sauf les lignes changées : composants, scénarios et résultats de
/// tests.
fn page_data(
    path: &Path,
    before: &str,
    after: &str,
    tests: &[PathBuf],
) -> Result<PageData, Box<dyn Error>> {
    let departure = extraction::snapshot(path, before)?;
    let arrival = extraction::snapshot(path, after)?;
    let delta = comparison::compare(&departure, &arrival);
    let flows = flows::read_changes(path, before, after)?;
    let paths = paths::read_changes(path, before, after)?;
    let scenarios = scenarios::read_changes(path, before, after)?;
    let all = scenarios::read_all(path, after)?;
    let mut results = read_results(path, after, tests)?;
    if let Some(results) = &mut results {
        let current = results.outcomes.iter().map(|(scenario, _)| &scenario.id);
        let ids = changed_tests::known_ids(current, &scenarios);
        results.changed_tests = changed_tests::read(path, before, after, &ids)?;
    }
    let map = &arrival.classification;
    let intent = read_intent(path, before, after)?;
    let goals = intent.as_ref().map_or(&[][..], |intent| &intent.goals);
    let summary = PageSummary::new(goals, &summary::read(path, before, after)?);
    let gaps =
        intent.map(|intent| gaps::compare(&intent, &delta, &paths.components, &scenarios, map));
    Ok(
        PageData::new(before, after, &delta, &arrival.classification)
            .with_name(inventory::name(path, after)?)
            .with_paths(&paths)
            .with_flows(&flows)
            .with_gaps(&gaps)
            .with_summary(summary)
            .with_scenarios(&scenarios, results.as_ref())
            .with_protection(&all, &scenarios, results.as_ref()),
    )
}

fn scenarios(before: &str, after: &str, tests: &[PathBuf]) -> Result<String, Box<dyn Error>> {
    let path = Path::new(".");
    let changes = scenarios::read_changes(path, before, after)?;
    let results = read_results(path, after, tests)?;

    let mut blocks = Vec::new();
    if let Some(results) = &results {
        blocks.push(render_outdated(results));
    }
    if changes == ScenarioChanges::default() {
        blocks.push(format!(
            "Aucun scénario n'a changé entre {before} et {after}.\n"
        ));
    } else {
        blocks.push(render_scenarios(&changes, results.as_ref()));
    }
    if let Some(results) = &results {
        blocks.push(render_regressions(results, &changes));
    }
    blocks.retain(|block| !block.is_empty());
    Ok(blocks.join("\n"))
}

/// Les résultats des tests, si un rapport est donné.
fn read_results(
    path: &Path,
    after: &str,
    tests: &[PathBuf],
) -> Result<Option<Results>, Box<dyn Error>> {
    if tests.is_empty() {
        return Ok(None);
    }
    results::read(path, after, tests).map(Some)
}

fn render_outdated(results: &Results) -> String {
    let outdated = results.reports.iter().filter_map(|report| {
        let file = report.outdated_by.as_ref()?;
        Some(format!(
            "Rapport périmé : {} ({file} a changé depuis). Relance les tests.\n",
            report.name
        ))
    });
    outdated.collect()
}

fn render_regressions(results: &Results, changes: &ScenarioChanges) -> String {
    let regressions = results.regressions(changes);
    if regressions.is_empty() {
        return String::new();
    }
    let rows = regressions.iter().map(|scenario| {
        let id = scenario.id.clone().unwrap_or_default();
        vec![id, scenario.title.clone()]
    });
    format!(
        "Inchangés, mais en échec\n{}",
        align(&rows.collect::<Vec<_>>()).concat()
    )
}

/// Les fichiers illisibles, puis les scénarios changés, par fonctionnalité.
fn render_scenarios(changes: &ScenarioChanges, results: Option<&Results>) -> String {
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
    let rows = changes.scenarios.iter().map(|delta| {
        let outcome = results.and_then(|results| results.outcome(&delta.scenario));
        vec![
            delta.scenario.id.clone().unwrap_or_default(),
            label(delta.status).to_owned(),
            outcome.map_or(String::new(), |o| outcome_label(o).to_owned()),
            delta.scenario.title.clone(),
        ]
    });
    let rows = align(&rows.collect::<Vec<_>>());
    for feature in features {
        let mut block = format!("{feature}\n");
        for (delta, row) in changes.scenarios.iter().zip(&rows) {
            if delta.scenario.feature == feature {
                block += row;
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

/// Des lignes en colonnes alignées. Une colonne vide partout n'apparaît pas.
fn align(rows: &[Vec<String>]) -> Vec<String> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<_> = (0..columns)
        .map(|i| rows.iter().map(|row| row[i].chars().count()).max())
        .map(Option::unwrap_or_default)
        .collect();
    let line = |row: &Vec<String>| {
        let cells = row.iter().zip(&widths).filter(|(_, width)| **width > 0);
        let cells = cells.map(|(cell, &width)| format!("  {cell:width$}"));
        format!("{}\n", cells.collect::<String>().trim_end())
    };
    rows.iter().map(line).collect()
}

fn outcome_label(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Passed => "réussi",
        Outcome::Failed => "échoué",
        Outcome::Untested => "non testé",
        Outcome::Outdated => "à relancer",
    }
}

fn build(
    before: &str,
    after: &str,
    plan: bool,
    tests: &[PathBuf],
) -> Result<String, Box<dyn Error>> {
    let root = inventory::project_root(Path::new("."))?;
    let mut data = page_data(&root, before, after, tests)?;
    if plan {
        let intent = read_intent(&root, before, after)?.map_err(|reason| {
            format!(
                "Rien à présenter : {reason}. Écris-la dans .gigogne/changes/, puis commite-la."
            )
        })?;
        let map = extraction::snapshot(&root, after)?.classification;
        data = data.with_plan(&intent, &map);
    } else {
        data = data.with_diffs(read_file_diffs(&root, before, after)?);
    }
    let html = page::render(&data)?;
    // L'écriture vient en dernier : une erreur laisse la page précédente intacte.
    let file = root.join(PAGE_FILE);
    file.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&file, html))
        .map_err(|e| format!("{PAGE_FILE} : {e}"))?;
    Ok(format!("Page écrite : {PAGE_FILE}\n"))
}

/// L'intention de la branche, ou la raison pour laquelle on ne la connaît pas.
fn read_intent(
    path: &Path,
    before: &str,
    after: &str,
) -> Result<Result<Intent, String>, InventoryError> {
    Ok(match intent::read(path, before, after)? {
        Declared::Intent(intent) => Ok(intent),
        Declared::Nothing => Err("la branche n'a pas d'intention".to_owned()),
        Declared::Unreadable(u) => Err(format!("{} est illisible ({})", u.file, u.reason)),
    })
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

const GAPS_TITLE: &str = "ÉCARTS AVEC L'INTENTION";

/// Ce qui a changé sans être annoncé, et ce qui est annoncé mais absent.
fn render_gaps(gaps: &Gaps) -> String {
    if *gaps == Gaps::default() {
        return format!("{GAPS_TITLE}  aucun\n");
    }
    let component = |label: &str, component: &Component| {
        let name = match component {
            Component::Known { domain, name } => format!("{domain} / {name}"),
            Component::Unknown(id) => format!("{id}, absent de la carte"),
        };
        vec![label.to_owned(), name]
    };
    let mut rows = Vec::new();
    rows.extend(gaps.unannounced.iter().map(|c| component("Non annoncé", c)));
    rows.extend(
        gaps.unchanged
            .iter()
            .map(|c| component("Annoncé, inchangé", c)),
    );
    for (id, title) in &gaps.unannounced_scenarios {
        let id = id.as_ref().map_or(String::new(), |id| format!("{id}  "));
        rows.push(vec![
            "Scénario non annoncé".to_owned(),
            format!("{id}{title}"),
        ]);
    }
    for id in &gaps.missing_scenarios {
        rows.push(vec!["Scénario annoncé, absent".to_owned(), id.clone()]);
    }
    format!("{GAPS_TITLE}\n{}", align(&rows).concat())
}

/// Les chemins que la branche retire ou ajoute à chaque composant de la carte.
fn render_paths(changes: &PathChanges) -> String {
    const TITLE: &str = "CHEMINS DE LA CARTE";
    if let Some(revision) = &changes.unreadable {
        return format!("{TITLE}  non comparés : la carte de {revision} est illisible\n");
    }
    if changes.components.is_empty() {
        return String::new();
    }
    let mut text = format!("{TITLE}\n");
    for delta in &changes.components {
        text += &format!("  {} / {}\n", delta.domain, delta.component);
        for (sign, paths) in [('-', &delta.removed), ('+', &delta.added)] {
            for path in paths {
                text += &format!("      {sign} {path}\n");
            }
        }
    }
    text
}

/// Les flux changés, avec les données d'avant et d'après.
fn render_flows(changes: &FlowChanges) -> String {
    if let Some(revision) = &changes.unreadable {
        return format!("FLUX  non comparés : la carte de {revision} est illisible\n");
    }
    if changes.flows.is_empty() {
        return String::new();
    }
    let rows = changes.flows.iter().map(|flow| {
        let ends = format!("{} → {}", flow.from.name, flow.to.name);
        vec![ends, label(flow.status).to_owned()]
    });
    let mut text = String::from("FLUX\n");
    for (flow, row) in changes.flows.iter().zip(align(&rows.collect::<Vec<_>>())) {
        text += &row;
        if let Some(former) = &flow.former {
            text += &format!("      - {former}\n");
        }
        let sign = if flow.status == Status::Deleted {
            '-'
        } else {
            '+'
        };
        text += &format!("      {sign} {}\n", flow.data);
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
        let responsibility = domain.responsibility.clone().unwrap_or_default();
        rows.push((domain.name.clone(), files(total), responsibility));
        // Un niveau qui ne contient qu'un élément n'apprend rien.
        if domain.components.len() > 1 {
            for component in &domain.components {
                let name = format!("  {}", component.name);
                rows.push((name, files(component.files.len()), String::new()));
            }
        }
    }
    let width = rows.iter().map(|(name, ..)| name.chars().count()).max();
    let width = width.unwrap_or_default();
    let counts = rows.iter().map(|(_, count, _)| count.chars().count()).max();
    let counts = counts.unwrap_or_default();
    let mut text = String::new();
    for (name, count, responsibility) in &rows {
        let row = format!("{name:width$}  {count:counts$}  {responsibility}");
        text += row.trim_end();
        text.push('\n');
    }

    let unmapped = &result.unmapped;
    if !unmapped.is_empty() {
        text += &format!("\nNON RANGÉ  {}\n{}", files(unmapped.len()), list(unmapped));
    }
    if !result.flows.is_empty() {
        let name = |id: &String| {
            let domain = result.domains.iter().find(|domain| domain.id == *id);
            domain.map_or(id.clone(), |domain| domain.name.clone())
        };
        text += "\nFLUX DÉCLARÉS\n";
        for flow in &result.flows {
            let (from, to) = (name(&flow.from), name(&flow.to));
            text += &format!("  {from} → {to} : {}\n", flow.data);
        }
    }
    if !result.undescribed.is_empty() {
        text += &format!("\nNON DÉCRIT  {}\n", result.undescribed.join(", "));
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
            ..Classification::default()
        };

        let text = render(&result);

        assert!(text.contains("NON RANGÉ  25 fichiers"), "{text}");
        assert!(text.contains("  f20\n  … et 5 autres\n"), "{text}");
        assert!(!text.contains("f21"), "{text}");
    }
}
